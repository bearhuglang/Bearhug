//! `bearhug draw`: what happened in each test, written down with its time. What
//! the program read from its sensors, what its motors got, which rule stopped
//! one, what it printed, and where it went wrong. src/draw.rs makes the picture.

use super::{Run, V};
use crate::draw::{once, Event, Kind, Picture, Row, P};
use crate::hir::Ty;

/// More changes than this in one line can't be told apart in a picture.
const MOST: usize = 200_000;

struct Line {
    motor: bool,
    /// Which motor or sensor, and the values that it was asked with.
    of: (usize, String),
    name: String,
    ty: Ty,
    points: Vec<(f64, P)>,
}

#[derive(Default)]
pub struct Trace {
    lines: Vec<Line>,
    events: Vec<Event>,
    wrong: Option<(f64, String)>,
}

impl Run<'_> {
    fn point(&mut self, t: &Ty, v: &V) -> P {
        match v {
            V::I(n) => P::N(*n as f64),
            V::F(x) if x.is_finite() => P::N(*x),
            V::F(_) => P::No,
            V::B(b) => P::N(*b as u8 as f64),
            v => {
                let mut b = vec![];
                let _ = self.show(&mut b, t, v, false);
                P::W(String::from_utf8_lossy(&b).into_owned())
            }
        }
    }

    /// One of a group by its group: `arm_right` is `arm(Right)`.
    fn one(&self, name: &str) -> String {
        let found = self.ck.families.iter().find_map(|g| g.members.iter().find(|m| m.0 == name).map(|m| (g, &m.1)));
        found.map_or(name.to_string(), |(g, which)| format!("{}({})", g.name, which.iter().zip(&g.cases).map(|(k, all)| all[*k].as_str()).collect::<Vec<_>>().join(", ")))
    }

    fn mark(&mut self, motor: bool, of: (usize, String), name: String, ty: Ty, p: P) {
        let now = self.now;
        let Some(t) = &mut self.world.drawn else { return };
        let i = t.lines.iter().position(|l| l.motor == motor && l.of == of).unwrap_or_else(|| {
            t.lines.push(Line { motor, of, name, ty, points: vec![] });
            t.lines.len() - 1
        });
        let points = &mut t.lines[i].points;
        if points.last().is_none_or(|l| l.1 != p) && points.len() < MOST {
            points.push((now, p));
        }
    }

    /// A motor got this, from the program or because it was turned off.
    pub(super) fn drew_motor(&mut self, m: usize, v: &V) {
        if self.world.drawn.is_some() {
            let (name, ty) = self.world.motor(m);
            let p = self.point(&ty, v);
            self.mark(true, (m, String::new()), self.one(&name), ty, p);
        }
    }

    /// The program got this from a sensor, and `None` is no reading.
    pub(super) fn drew_sensor(&mut self, s: usize, with: &[(Ty, V)], got: Option<&V>) {
        if self.world.drawn.is_none() || self.world.moving {
            return;
        }
        let (name, ty) = self.world.sensor(s);
        let mut b = vec![];
        for (i, (t, v)) in with.iter().enumerate() {
            b.extend_from_slice(if i > 0 { b", " } else { b"" });
            let _ = self.show(&mut b, t, v, false);
        }
        let with = String::from_utf8_lossy(&b).into_owned();
        let p = got.map_or(P::No, |v| self.point(&ty, v));
        let name = self.one(&name);
        let name = if with.is_empty() { name } else { format!("{name}({with})") };
        self.mark(false, (s, with), name, ty, p);
    }

    /// A rule said no, when the program asked or while the motor was on.
    pub(super) fn drew_no(&mut self, m: usize, rule: usize) {
        if self.world.drawn.is_some() {
            let (name, now) = (self.world.motor(m).0, self.now);
            let rule = self.ck.rule_text(self.src, &name, rule).unwrap_or_default();
            self.note(Event::new(now, format!("{} stopped by: when {rule}", self.one(&name)), true));
        }
    }

    fn note(&mut self, e: Event) {
        if let Some(t) = self.world.drawn.as_mut().filter(|t| t.events.len() < MOST) {
            t.events.push(e);
        }
    }

    pub(super) fn drew_line(&mut self, s: &[u8]) -> bool {
        if self.world.drawn.is_some() {
            self.note(Event::new(self.now, String::from_utf8_lossy(s).into_owned(), false));
        }
        self.world.drawn.is_some()
    }

    pub(super) fn drew_panic(&mut self, loc: &str, msg: &[u8]) -> bool {
        let now = self.now;
        let Some(t) = &mut self.world.drawn else { return false };
        if t.wrong.is_none() {
            let line = loc.rsplit(['/', '\\']).next().unwrap_or(loc);
            let all: Vec<String> = String::from_utf8_lossy(msg).lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).collect();
            t.wrong = Some((now, format!("{line}: {}", all.join(", "))));
        }
        true
    }

    /// Runs every test, and gives a picture of each.
    pub fn draw_tests(&mut self) -> Vec<Picture> {
        let tests: Vec<usize> = (0..self.fns.len()).filter(|i| self.fns[*i].test).collect();
        tests.into_iter().map(|i| self.draw_test(i)).collect()
    }

    fn draw_test(&mut self, i: usize) -> Picture {
        self.fresh_test();
        self.world.drawn = Some(Trace::default());
        let good = self.invoke(i, vec![]).is_ok();
        let took = self.now;
        let mut t = self.world.drawn.take().unwrap();
        if good {
            // the motors get their `off` values after the test, which is no part of the picture
            self.world.drawn = Some(Trace::default());
            let _ = self.shut_down(false);
            t.wrong = self.world.drawn.take().unwrap().wrong;
        }
        let mut rows = vec![];
        for l in t.lines {
            let (kind, unit) = match self.base(&l.ty) {
                Ty::Bool => (Kind::Flag, String::new()),
                Ty::Qty(d) => (Kind::Level, format!(" {}", d.name())),
                Ty::Int(_) | Ty::F64 | Ty::F32 => (Kind::Level, String::new()),
                _ => (Kind::Word, String::new()),
            };
            rows.push(Row::new(l.name, l.motor, kind, &unit, l.points));
        }
        let good = good && t.wrong.is_none();
        Picture { name: self.fns[i].name.clone(), end: if good { "passed" } else { "failed" }.into(), good, wrong: t.wrong, took, rows, events: once(t.events) }
    }
}
