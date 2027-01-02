//! Pictures of test runs and of recordings for `bearhug draw`: in letters for a
//! terminal, and as SVG.

use crate::tape::Recording;
use std::collections::HashMap;
use std::fmt::Write;

#[derive(Clone, PartialEq, Debug)]
pub enum P {
    /// No reading.
    No,
    N(f64),
    W(String),
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Level,
    Flag,
    Word,
}

pub struct Row {
    name: String,
    motor: bool,
    kind: Kind,
    lo: f64,
    hi: f64,
    range: String,
    /// Each change with its time.
    points: Vec<(f64, P)>,
}

pub struct Event {
    at: f64,
    text: String,
    /// A rule stopped a motor. The others are what the program printed.
    rule: bool,
    /// How often it came. Only the first one is drawn.
    times: usize,
}

pub struct Picture {
    pub name: String,
    /// How it ended: `passed`.
    pub end: String,
    pub good: bool,
    pub wrong: Option<(f64, String)>,
    pub took: f64,
    pub rows: Vec<Row>,
    pub events: Vec<Event>,
}

impl Row {
    pub fn new(name: String, motor: bool, kind: Kind, unit: &str, points: Vec<(f64, P)>) -> Row {
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for p in &points {
            if let P::N(x) = p.1 {
                (lo, hi) = (lo.min(x), hi.max(x));
            }
        }
        let range = match kind {
            _ if lo > hi => String::new(),
            Kind::Flag if points.iter().all(|p| p.1 == P::N(1.0)) => "always true".into(),
            Kind::Flag if hi == 0.0 => "never true".into(),
            Kind::Flag | Kind::Word => String::new(),
            Kind::Level => match (number(lo), number(hi)) {
                (a, b) if a == b => format!("{a}{unit}"),
                (a, b) => format!("{a} to {b}{unit}"),
            },
        };
        if motor {
            // how much a motor gets is how far it is from nothing
            (lo, hi) = (lo.min(0.0), hi.max(0.0));
        }
        Row { name, motor, kind, lo, hi, range, points }
    }

    /// How high a value is in its line, from 0 to 1.
    fn part(&self, v: f64) -> f64 {
        if self.hi > self.lo {
            (v - self.lo) / (self.hi - self.lo)
        } else if v == 0.0 {
            0.0
        } else {
            0.5
        }
    }
}

impl Event {
    pub fn new(at: f64, text: String, rule: bool) -> Event {
        Event { at, text, rule, times: 1 }
    }

    /// A rule as it is, and what was printed in quotes.
    fn shown(&self, [a, b]: [char; 2], most: usize) -> String {
        let text = if self.rule { self.text.clone() } else { format!("{a}{}{b}", self.text) };
        match self.times {
            1 => cut(&text, most),
            n => format!("{} ({n} times)", cut(&text, most - 14)),
        }
    }
}

impl Picture {
    /// What the robot feels above what it does.
    fn sorted(&self) -> impl Iterator<Item = &Row> {
        self.rows.iter().filter(|r| !r.motor).chain(self.rows.iter().filter(|r| r.motor))
    }

    pub fn empty(&self) -> bool {
        self.rows.is_empty() && self.events.is_empty() && self.wrong.is_none()
    }
}

/// In the order of time, and what comes again and again only once. A program that
/// goes on asking a motor that is stopped hears no each time. That is one stop.
pub fn once(mut all: Vec<Event>) -> Vec<Event> {
    all.sort_by(|a, b| a.at.total_cmp(&b.at));
    let mut out: Vec<Event> = vec![];
    let mut seen: HashMap<String, (usize, f64)> = HashMap::new();
    for e in all {
        match seen.get_mut(&e.text) {
            Some((i, last)) => {
                out[*i].times += (!e.rule || e.at - *last > 0.1) as usize;
                *last = e.at;
            }
            None => {
                seen.insert(e.text.clone(), (out.len(), e.at));
                out.push(e);
            }
        }
    }
    out
}

/// A run of a robot, from its recording.
pub fn recorded(r: &Recording) -> Picture {
    let mut lines: Vec<(bool, String, Vec<(f64, P)>)> = vec![];
    let mut at: HashMap<(bool, String), usize> = HashMap::new();
    for s in &r.steps {
        let name = if s.with.is_empty() { s.name.clone() } else { format!("{}({})", s.name, s.with.join(", ")) };
        let p = match s.got.as_deref() {
            None => P::No,
            Some([one]) => one.parse().ok().filter(|x: &f64| x.is_finite()).map_or(P::No, P::N),
            Some(all) => P::W(all.join(" ")),
        };
        let i = *at.entry((s.motor, name.clone())).or_insert_with(|| {
            lines.push((s.motor, name, vec![]));
            lines.len() - 1
        });
        if lines[i].2.last().is_none_or(|l| l.1 != p) {
            lines[i].2.push((s.at, p));
        }
    }
    let is_bool = |name: &str| r.head.iter().any(|l| l.strip_prefix("sensor ").is_some_and(|l| l.split('(').next() == Some(name) && l.trim_end_matches('?').ends_with("-> bool")));
    let rows = lines.into_iter().map(|(motor, name, points)| {
        let own = name.split('(').next().unwrap_or("");
        let kind = match points.iter().find(|p| p.1 != P::No) {
            Some((_, P::W(_))) => Kind::Word,
            _ if !motor && is_bool(own) => Kind::Flag,
            _ => Kind::Level,
        };
        let unit = r.units.get(own).map_or(String::new(), |u| format!(" {u}"));
        Row::new(name, motor, kind, &unit, points)
    });
    let mut events: Vec<Event> = r.said.iter().map(|s| Event::new(s.0, s.1.clone(), false)).collect();
    for (at, name, k) in &r.no {
        let rule = r.rules.get(&(name.clone(), k.clone())).map_or("a rule".into(), |t| format!("when {t}"));
        events.push(Event::new(*at, format!("{name} stopped by: {rule}"), true));
    }
    let words: Vec<&str> = r.end.as_deref().unwrap_or("").split_whitespace().collect();
    let (good, end) = match words[..] {
        ["end"] => (true, "came to its end"),
        ["end", ..] => (false, "ended with a panic"),
        ["stop", "stuck", ..] => (false, "was stuck, so it was stopped"),
        ["stop", "crash", ..] => (false, "crashed"),
        ["stop", ..] => (true, "stopped from outside"),
        _ => (false, "the recording was cut off"),
    };
    let name = r.head.iter().find_map(|l| l.strip_prefix("program ")).unwrap_or("a run").to_string();
    Picture { name, end: end.into(), good, wrong: None, took: r.took, rows: rows.collect(), events: once(events) }
}

/// No more digits than a picture can show.
fn number(x: f64) -> String {
    if x == 0.0 {
        return "0".into();
    }
    let size = x.abs().log10().floor() as i32;
    if !(-4..9).contains(&size) {
        return format!("{x:.2e}");
    }
    let s = format!("{x:.*}", (2 - size).max(0) as usize);
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').into()
    } else {
        s
    }
}

/// The clock of a test moves by a microsecond when the program looks at it. In
/// a test that is over this soon, nothing else has moved it.
const SOON: f64 = 1e-4;

/// A time with as many digits as say something.
fn time(s: f64) -> String {
    let short = |x: f64, unit: &str| {
        let t = format!("{x:.2}");
        format!("{} {unit}", t.trim_end_matches('0').trim_end_matches('.'))
    };
    match s {
        s if s < SOON => "0 s".into(),
        s if s < 0.0995 => short((s * 1e4).round() / 10.0, "ms"),
        s if s < 0.9995 => short((s * 1e3).round(), "ms"),
        s if s < 600.0 => short(s, "s"),
        s => short(s / 60.0, "min"),
    }
}

fn cut(s: &str, most: usize) -> String {
    if s.chars().count() <= most {
        s.into()
    } else {
        s.chars().take(most - 1).chain(['…']).collect()
    }
}

// ---- in a terminal ----

const WIDE: usize = 48;

pub fn text(all: &[Picture]) -> String {
    let mut o = String::new();
    for p in all {
        let _ = writeln!(o, "{}: {}{}", p.name, p.end, if p.took < SOON { ", no time went by".into() } else { format!(", {}", time(p.took)) });
        let name = p.rows.iter().map(|r| r.name.chars().count()).max().unwrap_or(0).min(22);
        for r in p.sorted() {
            let _ = writeln!(o, "{}", format!("  {:name$}  {}  {}", cut(&r.name, 22), letters(r, p.took), r.range).trim_end());
        }
        if p.empty() {
            o += "  nothing to draw\n";
        }
        let told: Vec<(f64, String)> = p.events.iter().map(|e| (e.at, e.shown(['"', '"'], 86))).collect();
        let name = name.max(7);
        for (at, text) in told.iter().take(12) {
            let _ = writeln!(o, "  {:>name$}  {text}", time(*at));
        }
        if told.len() > 12 {
            let _ = writeln!(o, "  {:>name$}  and {} more", "", told.len() - 12);
        }
        if let Some((at, text)) = &p.wrong {
            let _ = writeln!(o, "  {:>name$}  {text}", time(*at));
        }
        o.push('\n');
    }
    o.pop();
    o
}

fn letters(r: &Row, took: f64) -> String {
    let mut out = String::new();
    let mut word: Vec<char> = vec![];
    let (mut next, mut now) = (0, None);
    for c in 0..WIDE {
        let end = took * (c + 1) as f64 / WIDE as f64;
        let was = next;
        while r.points.get(next).is_some_and(|p| p.0 <= end || c + 1 == WIDE) {
            now = Some(&r.points[next].1);
            next += 1;
        }
        out.push(match now {
            None => ' ',
            Some(P::No) => '?',
            Some(P::N(x)) if r.kind == Kind::Flag => {
                if *x > 0.0 {
                    '█'
                } else {
                    '·'
                }
            }
            Some(P::N(x)) => ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'][(r.part(*x) * 7.0).round() as usize],
            Some(P::W(w)) => {
                if next > was {
                    word = w.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
                    word.reverse();
                    '|'
                } else {
                    word.pop().unwrap_or('·')
                }
            }
        });
    }
    out
}

// ---- as SVG ----

const INK: &str = "#15120f";
const PANE: &str = "#1c1814";
const RULE: &str = "#4a4034";
const DIM: &str = "#a09484";
const CREAM: &str = "#fff8ec";
const HONEY: &str = "#ff9f1c";
const WRONG: &str = "#ff7a5c";
/// How high a line of the chart is, and one with words above it.
const HIGH: f64 = 52.0;
const LANE: f64 = 25.0;
/// How wide a letter is, at most.
const LETTER: f64 = 9.1;

/// How wide the picture is, and where the lines start and end.
struct Page {
    wide: f64,
    left: f64,
    right: f64,
    /// For a phone or a column: the names stand above their lines, not next to them.
    narrow: bool,
}

impl Page {
    /// How many letters fit next to each other.
    fn letters(&self) -> usize {
        (((self.right - self.left) / LETTER) as usize - 3).min(86)
    }
}

fn esc(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '&' => o += "&amp;",
            '<' => o += "&lt;",
            '>' => o += "&gt;",
            '"' => o += "&quot;",
            // XML has no place for these, also not written as a number
            c if c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}') => o.push(' '),
            c => o.push(c),
        }
    }
    o
}

pub fn svg(all: &[Picture], narrow: bool) -> String {
    let page = if narrow { Page { wide: 600.0, left: 20.0, right: 580.0, narrow } } else { Page { wide: 1200.0, left: 250.0, right: 1160.0, narrow } };
    let wide = page.wide;
    let mut o = String::new();
    let mut y = 0.0;
    for p in all.iter().filter(|p| !p.empty()) {
        y = panel(&mut o, p, y, &page);
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{wide}\" height=\"{y}\" viewBox=\"0 0 {wide} {y}\" font-family=\"'DM Mono',ui-monospace,SFMono-Regular,Menlo,Consolas,monospace\" font-size=\"15\">\n<rect width=\"{wide}\" height=\"{y}\" fill=\"{INK}\"/>\n{o}</svg>\n")
}

/// Something that was said or that stopped a motor: its moment, and where its words go.
struct Flag {
    at: f64,
    lane: usize,
    /// The words are over the moment, and not next to it.
    over: bool,
    tx: f64,
    anchor: &'static str,
    text: String,
    color: &'static str,
}

fn panel(o: &mut String, p: &Picture, top: f64, page: &Page) -> f64 {
    let Page { left, right, narrow, .. } = *page;
    let each = if narrow { 96.0 } else { 78.0 };
    let x = |t: f64| left + (right - left) * if p.took > 0.0 { (t / p.took).clamp(0.0, 1.0) } else { 0.0 };
    // what was said goes above the lines, next to each other where there is room
    let mut lanes: Vec<Vec<(f64, f64)>> = vec![];
    let mut flags: Vec<Flag> = vec![];
    let told = p.events.iter().take(10).map(|e| (e.at, e.shown(['“', '”'], page.letters()), if e.rule { HONEY } else { CREAM }));
    for (at, text, color) in told.chain(p.wrong.iter().map(|w| (w.0, cut(&w.1, page.letters()), WRONG))) {
        let (at, wide) = (x(at), text.chars().count() as f64 * LETTER + 16.0);
        // to the right of its moment, to the left of it, or right over it
        let (from, to, tx, anchor) = if at + wide <= right + 20.0 {
            (at - 6.0, at + wide, at + 8.0, "start")
        } else if at - wide >= left - 30.0 {
            (at - wide, at + 6.0, at - 8.0, "end")
        } else {
            (right - wide, right, right, "end")
        };
        let free = |l: &Vec<(f64, f64)>| l.iter().all(|t| to < t.0 || from > t.1);
        let lane = lanes.iter().position(free).unwrap_or(lanes.len());
        if lane == lanes.len() {
            lanes.push(vec![]);
        }
        lanes[lane].push((from, to));
        flags.push(Flag { at, lane, over: to == right, tx, anchor, text, color });
    }
    // the name of the test, and how it ended next to it or under it
    let (size, most, edge) = if narrow { (23, 42, left) } else { (27, 56, 40.0) };
    let (ex, ey, anchor): (f64, f64, &str) = if narrow { (left, 74.0, "start") } else { (right, 51.0, "end") };
    let head = top + if narrow { 110.0 } else { 88.0 };
    let body = head + 4.0 + lanes.len() as f64 * LANE;
    let end = body + p.rows.len() as f64 * each;
    let _ = writeln!(o, "<g>\n<text x=\"{edge}\" y=\"{}\" font-family=\"'Instrument Sans',system-ui,-apple-system,'Segoe UI',sans-serif\" font-size=\"{size}\" font-weight=\"600\" letter-spacing=\"-.5\" fill=\"{CREAM}\">{}</text>", top + ey.min(51.0) - 1.0, esc(&cut(&p.name, most)));
    let _ = writeln!(o, "<text x=\"{ex}\" y=\"{}\" text-anchor=\"{anchor}\" fill=\"{}\">{}</text>", top + ey, if p.good { HONEY } else { WRONG }, p.end);
    let _ = writeln!(o, "<rect x=\"{left}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{PANE}\"/>", body - 8.0, right - left, end - body + 8.0);
    // the time, in steps of 1, 2 or 5
    let rough = (p.took / if narrow { 4.0 } else { 7.0 }).max(1e-7);
    let ten = 10f64.powf(rough.log10().floor());
    let step = [1.0, 2.0, 5.0].into_iter().map(|k| k * ten).find(|s| *s >= rough).unwrap_or(ten * 10.0);
    for k in 0..=(p.took / step + 1e-9) as usize {
        if p.took < SOON {
            let _ = writeln!(o, "<text x=\"{left}\" y=\"{}\" fill=\"{DIM}\">no time went by</text>", end + 24.0);
            break;
        }
        let at = k as f64 * step;
        let _ = writeln!(o, "<path d=\"M{0:.1} {1}V{end}\" stroke=\"{RULE}\" stroke-opacity=\".55\"/><text x=\"{0:.1}\" y=\"{2}\" text-anchor=\"{4}\" fill=\"{DIM}\">{3}</text>", x(at), body - 8.0, end + 24.0, time(at), if narrow && x(at) > right - 15.0 { "end" } else { "middle" });
    }
    for (i, r) in p.sorted().enumerate() {
        row(o, r, body + i as f64 * each + 6.0, &x, page);
    }
    let at_lane = |lane: usize| head + lane as f64 * LANE;
    for f in &flags {
        let y = at_lane(f.lane) + if f.over { 10.0 } else { -5.0 };
        let _ = writeln!(o, "<path d=\"M{0:.1} {y}V{end}\" stroke=\"{1}\" stroke-opacity=\".7\" stroke-dasharray=\"2 5\"/><circle cx=\"{0:.1}\" cy=\"{y}\" r=\"3.5\" fill=\"{1}\"/>", f.at, f.color);
    }
    for f in flags {
        // the dark edge keeps the lines of the others away from the letters
        let _ = writeln!(o, "<text x=\"{:.1}\" y=\"{}\" text-anchor=\"{}\" fill=\"{}\" stroke=\"{INK}\" stroke-width=\"6\" paint-order=\"stroke\">{}</text>", f.tx, at_lane(f.lane), f.anchor, f.color, esc(&f.text));
    }
    if p.events.len() > 10 {
        let _ = writeln!(o, "<text x=\"{edge}\" y=\"{}\" fill=\"{DIM}\">and {} more lines</text>", end + if narrow { 46.0 } else { 24.0 }, p.events.len() - 10);
    }
    *o += "</g>\n";
    end + if narrow && p.events.len() > 10 { 78.0 } else { 56.0 }
}

fn row(o: &mut String, r: &Row, top: f64, x: &dyn Fn(f64) -> f64, page: &Page) {
    let Page { left, right, narrow, .. } = *page;
    let color = if r.motor { HONEY } else { CREAM };
    let (nx, ny, rx, ry, anchor, most) = if narrow { (left + 10.0, 15.0, right - 10.0, 15.0, "end", 30) } else { (40.0, 24.0, 40.0, 46.0, "start", 19) };
    let _ = writeln!(o, "<text x=\"{nx}\" y=\"{}\" font-size=\"17\" fill=\"{color}\">{}</text><text x=\"{rx}\" y=\"{}\" text-anchor=\"{anchor}\" fill=\"{DIM}\">{}</text>", top + ny, esc(&cut(&r.name, most)), top + ry, esc(&cut(&r.range, 22)));
    let top = if narrow { top + 24.0 } else { top };
    let base = top + HIGH;
    let y = |v: f64| base - HIGH * r.part(v);
    let zero = if r.motor && r.kind == Kind::Level { y(0.0) } else { base };
    let _ = writeln!(o, "<path d=\"M{left} {zero:.1}H{right}\" stroke=\"{RULE}\" stroke-opacity=\".55\"/>");
    if r.kind != Kind::Level {
        for (i, (at, p)) in r.points.iter().enumerate() {
            let (a, b) = (x(*at), r.points.get(i + 1).map_or(right, |n| x(n.0)));
            let wide = (b - a).max(1.5);
            match p {
                P::N(v) if *v > 0.0 => {
                    let _ = writeln!(o, "<rect x=\"{a:.1}\" y=\"{}\" width=\"{wide:.1}\" height=\"22\" rx=\"3\" fill=\"{color}\"/>", top + 15.0);
                }
                P::W(w) => {
                    let _ = writeln!(o, "<rect x=\"{a:.1}\" y=\"{}\" width=\"{wide:.1}\" height=\"26\" rx=\"3\" fill=\"none\" stroke=\"{color}\" stroke-opacity=\".6\"/>", top + 13.0);
                    let room = ((wide - 14.0) / LETTER) as usize;
                    if room >= 2 {
                        let _ = writeln!(o, "<text x=\"{:.1}\" y=\"{}\" fill=\"{color}\">{}</text>", a + 8.0, top + 31.0, esc(&cut(w, room)));
                    }
                }
                P::No => gone(o, a, b, top),
                _ => {}
            }
        }
        return;
    }
    // Steps, because nothing is known between two readings. Of all the changes in
    // half a pixel only the lowest, the highest and the last can be seen.
    let pixel = |t: f64| (x(t) * 2.0).floor() / 2.0;
    let mut runs: Vec<(f64, String)> = vec![];
    let mut i = 0;
    let mut whole = false; // the line goes on from the last step
    let mut here = String::new(); // how high it is there
    while i < r.points.len() {
        let at = pixel(r.points[i].0);
        let (mut lo, mut hi, mut last) = (f64::INFINITY, f64::NEG_INFINITY, None);
        while let Some((_, p)) = r.points.get(i).filter(|p| pixel(p.0) == at) {
            last = None;
            if let P::N(v) = *p {
                (lo, hi, last) = (lo.min(v), hi.max(v), Some(v));
            }
            i += 1;
        }
        let to = r.points.get(i).map_or(right, |n| pixel(n.0));
        let Some(v) = last else {
            whole = false;
            gone(o, at, to, top);
            continue;
        };
        if !whole {
            here = format!("{:.1}", y(lo));
            runs.push((at, format!("M{at} {here}")));
            whole = true;
        }
        let line = &mut runs.last_mut().unwrap().1;
        for v in [lo, hi, v] {
            let next = format!("{:.1}", y(v));
            if next != here {
                let _ = write!(line, "V{next}");
                here = next;
            }
        }
        let _ = write!(line, "H{to}");
    }
    for (a, line) in runs {
        if r.motor {
            let _ = writeln!(o, "<path d=\"{line}V{zero:.1}H{a}Z\" fill=\"{color}\" fill-opacity=\".2\"/>");
        }
        let _ = writeln!(o, "<path d=\"{line}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"2.5\" stroke-linejoin=\"round\"/>");
    }
}

/// A stretch without a reading.
fn gone(o: &mut String, a: f64, b: f64, top: f64) {
    let y = top + HIGH / 2.0;
    let _ = writeln!(o, "<path d=\"M{a:.1} {y}H{:.1}\" stroke=\"{DIM}\" stroke-width=\"2\" stroke-dasharray=\"2 6\"/>", b.max(a + 2.0));
    if b - a > 110.0 {
        let _ = writeln!(o, "<text x=\"{:.1}\" y=\"{}\" fill=\"{DIM}\">no reading</text>", a + 8.0, y - 8.0);
    }
}
