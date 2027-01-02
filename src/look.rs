//! What builds and still looks odd: a reading that nobody uses, a test that checks
//! nothing, the same question twice. None of it stops a build, because each one can
//! be meant. It goes by the text of the program, and says nothing when in doubt.

use crate::ast::*;
use crate::diag::{Diag, Edit, Sources, Span};
use std::collections::HashSet;

/// The end of "no mistakes", when there is something to look at.
pub fn count(n: usize) -> String {
    if n == 0 { String::new() } else { format!(", {n} to look at") }
}

pub fn over(p: &Program, src: &Sources) -> Vec<Diag> {
    let texts: Vec<String> = src.files.iter().map(|f| bare(&f.1)).collect();
    let number = |t: &TyEx| matches!(t, TyEx::Qty(_)) || matches!(t, TyEx::Name(n, ..) if n == "float");
    let sensors = p.funcs.iter().filter(|f| matches!(f.role, Role::Sensor(_)) && (number(&f.ret) || matches!(&f.ret, TyEx::Opt(t) if number(t)))).map(|f| f.name.clone()).collect();
    let mut o = Over { texts, src, odd: vec![], sensors, measured: HashSet::new() };
    // what a library offers and nobody takes is no news, so it's only the file with `main`
    let asked = p.funcs.iter().find(|f| f.name == "main").map(|f| f.span.file);
    for f in p.funcs.iter().filter(|f| matches!(f.role, Role::Plain | Role::Export) && !f.ext && f.machine.is_none()) {
        o.measured.clear();
        o.block(&f.body);
    }
    for a in p.machines.iter().flat_map(|m| &m.actions) {
        o.block(&a.body);
    }
    // a test says itself what is measured, so there it can be exact
    o.sensors.clear();
    o.measured.clear();
    for t in &p.tests {
        o.block(&t.body);
        o.test(t, p);
    }
    if let Some(file) = asked {
        // a motor is also the function around it that knows its rules
        let hardware = |n: &str| p.funcs.iter().any(|f| f.name == n && matches!(f.role, Role::Motor(..) | Role::Sensor(_)));
        for f in p.funcs.iter().filter(|f| f.span.file == file) {
            let what = match f.role {
                Role::Plain if hardware(&f.name) => continue,
                Role::Plain if !f.ext && f.machine.is_none() && f.name != "main" => "nobody calls",
                Role::Sensor(_) => "nobody reads",
                Role::Motor(..) => "nobody uses",
                _ => continue,
            };
            let name = f.name.split('\'').next().unwrap();
            if plain(name) && o.at(f.span).contains(name) && o.times(name) == 1 {
                o.say(f.span, format!("{what} `{name}`"), "take it out, or use it".into());
            }
        }
    }
    let mut odd = o.odd;
    odd.sort_by_key(|d| (d.span.file, d.span.lo));
    odd.dedup_by_key(|d| (d.span, d.msg.clone()));
    odd
}

/// The text with spaces where its comments are, so that every place stays.
fn bare(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut it = text.chars().peekable();
    let (mut quoted, mut comment) = (false, false);
    while let Some(c) = it.next() {
        match c {
            '\n' => (quoted, comment) = (false, false),
            '\\' if quoted => {
                out.push(c);
                out.extend(it.next());
                continue;
            }
            '"' if !comment => quoted = !quoted,
            '/' if !quoted && it.peek() == Some(&'/') => comment = true,
            _ => {}
        }
        if comment {
            out.extend(std::iter::repeat_n(' ', c.len_utf8()));
        } else {
            out.push(c);
        }
    }
    out
}

fn letter(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// A name that somebody wrote, and not with the `_` that says it isn't used.
fn plain(name: &str) -> bool {
    !name.starts_with('_') && !name.is_empty() && name.chars().all(letter)
}

/// How often a name is in a text, as a word of its own.
fn words(text: &str, name: &str) -> usize {
    text.match_indices(name).filter(|(i, _)| !text[..*i].ends_with(letter) && !text[i + name.len()..].starts_with(letter)).count()
}

struct Over<'a> {
    texts: Vec<String>,
    src: &'a Sources,
    odd: Vec<Diag>,
    /// The sensors that measure something, and the variables that hold what one gave.
    sensors: HashSet<String>,
    measured: HashSet<String>,
}

impl Over<'_> {
    fn say(&mut self, span: Span, msg: String, hint: String) {
        self.odd.push(Diag { code: "", msg, span, hint: Some(hint), notes: vec![], edit: None });
    }

    fn at(&self, s: Span) -> &str {
        self.texts[s.file as usize].get(s.lo as usize..s.hi as usize).unwrap_or("")
    }

    /// The text of a part, with one space wherever there are some.
    fn tight(&self, s: Span) -> String {
        self.at(s).split_whitespace().collect::<Vec<_>>().join(" ")
    }

    fn times(&self, name: &str) -> usize {
        self.texts.iter().map(|t| words(t, name)).sum()
    }

    fn test(&mut self, t: &Func, p: &Program) {
        let text = self.at(t.body.span).to_string();
        let asserts = |t: &str| words(t, "assert") > 0;
        // one that a function does for it counts, and so does what that one calls
        let mut seen: Vec<&str> = vec![];
        let mut todo = vec![text];
        while let Some(text) = todo.pop() {
            if asserts(&text) {
                return;
            }
            for f in p.funcs.iter().filter(|f| !f.ext) {
                let name = f.name.rsplit('.').next().unwrap();
                if !seen.contains(&&*f.name) && words(&text, name) > 0 {
                    seen.push(&f.name);
                    todo.push(self.at(f.body.span).to_string());
                }
            }
        }
        self.say(t.span, "this test has no `assert`, so it only fails when the program breaks off".into(), "say what has to be true at the end, such as `assert sent(drive) == 0m/s`".into());
    }

    fn block(&mut self, b: &Block) {
        for s in &b.stmts {
            match s {
                Stmt::Let { name, value, span, .. } => {
                    self.expr(value);
                    if self.measures(value) {
                        self.measured.insert(name.clone());
                    } else {
                        self.measured.remove(name);
                    }
                    let line = Span { hi: value.span.lo.max(span.hi), ..*span };
                    let rest = Span { lo: value.span.hi, hi: b.span.hi, ..b.span };
                    if plain(name) && value.span.file == b.span.file && words(self.at(line), name) == 1 && rest.lo < rest.hi && words(self.at(rest), name) == 0 {
                        let text = self.at(line);
                        let k = text.match_indices(&**name).map(|m| m.0).find(|k| !text[..*k].ends_with(letter)).unwrap_or(0) as u32;
                        let at = Span { lo: line.lo + k, hi: line.lo + k + name.len() as u32, ..line };
                        self.say(at, format!("nobody uses `{name}`"), format!("take it out, or call it `_{name}` if that's fine"));
                        self.odd.last_mut().unwrap().edit = Some(Edit::wrap(format!("Call it `_{name}`"), at, "_", ""));
                    }
                }
                Stmt::Assign { place, op, value, span } => {
                    self.expr(place);
                    self.expr(value);
                    if let EK::Ident(n) = &place.kind {
                        self.measured.remove(n);
                    }
                    let (a, b) = (self.tight(place.span), self.tight(value.span));
                    if op.is_none() && a == b && !a.is_empty() && place.span != value.span && !a.contains('(') {
                        self.say(*span, format!("`{a}` gets the value that it has already"), "one of the two was meant to be something else".into());
                    }
                }
                Stmt::While { cond, body, .. } => {
                    self.expr(cond);
                    self.block(body);
                }
                Stmt::For { iter, body, .. } => {
                    match iter {
                        Iter::Range(a, b, _) => {
                            self.expr(a);
                            self.expr(b);
                        }
                        Iter::Items(e) | Iter::Pairs(_, e) => self.expr(e),
                    }
                    self.block(body);
                }
                Stmt::Every { period, body, .. } => {
                    self.expr(period);
                    self.block(body);
                }
                Stmt::Together { arms, .. } => {
                    for (e, b) in arms {
                        self.expr(e);
                        self.block(b);
                    }
                }
                Stmt::Assert { cond, .. } => self.expr(cond),
                Stmt::Expr(e) => self.expr(e),
            }
        }
    }

    fn expr(&mut self, e: &Expr) {
        match &e.kind {
            EK::Int(_) | EK::Float(_) | EK::Qty(..) | EK::Bool(_) | EK::Ident(_) | EK::Break | EK::Continue | EK::Return(None) => {}
            EK::Str(parts) => {
                for p in parts {
                    if let Part::Code(e) = p {
                        self.expr(e);
                    }
                }
            }
            EK::Field(a, _) | EK::Un(_, a) | EK::Try(a) | EK::To(a, ..) | EK::Return(Some(a)) | EK::Fail(a) => self.expr(a),
            EK::Index(a, b) | EK::Repeat(a, b) => {
                self.expr(a);
                self.expr(b);
            }
            EK::Bin(op, a, b) => {
                self.expr(a);
                self.expr(b);
                let (x, y) = (self.tight(a.span), self.tight(b.span));
                // zero can be exact: a wheel that stands still
                let fixed = |e: &Expr| {
                    let e = if let EK::Un("-", e) = &e.kind { e } else { e };
                    matches!(e.kind, EK::Qty(v, _) | EK::Float(v) if v != 0.0)
                };
                if let ("==" | "!=", Some((m, n))) = (*op, [(a, b), (b, a)].into_iter().find(|(m, n)| self.measures(m) && fixed(n))) {
                    let (m, n) = (self.at(m.span).trim().to_string(), self.at(n.span).trim().to_string());
                    let what = if *op == "==" { format!("it is almost never exactly {n}") } else { format!("it is almost always something else than {n}") };
                    self.say(e.span, format!("`{m}` is measured, so {what}"), format!("ask if it is close: `abs(... - {n}) < ...`, or use `<` or `>`"));
                }
                // a call may give something else the second time, and `x != x` asks for NaN
                if x == y && !x.is_empty() && a.span != b.span && !x.contains('(') && !x.starts_with(|c: char| c.is_ascii_digit()) && matches!(*op, "==" | "<" | ">" | "<=" | ">=" | "&&" | "||" | "-" | "/") {
                    self.say(e.span, format!("both sides of `{op}` are `{x}`"), "one of the two was meant to be something else".into());
                }
            }
            EK::Call(f, args) => {
                self.expr(f);
                args.iter().for_each(|a| self.expr(&a.1));
            }
            EK::List(v) => v.iter().for_each(|e| self.expr(e)),
            EK::Map(v) => {
                for (k, x) in v {
                    self.expr(k);
                    self.expr(x);
                }
            }
            EK::New(_, v) => v.iter().for_each(|f| self.expr(&f.1)),
            EK::If(c, a, b) => {
                self.expr(c);
                self.block(a);
                if let Some(b) = b {
                    self.block(b);
                    let (x, y) = (self.tight(a.span), self.tight(b.span));
                    if x == y && !a.stmts.is_empty() && a.span != b.span {
                        self.say(c.span, "it does the same whether this is true or not".into(), "change one of the two ways, or take the question out".into());
                    }
                }
                self.again(c, b.as_ref());
            }
            EK::IfLet(n, c, a, b) => {
                self.expr(c);
                if self.measures(c) {
                    self.measured.insert(n.clone());
                }
                self.block(a);
                b.iter().for_each(|b| self.block(b));
            }
            EK::Match(x, arms) => {
                self.expr(x);
                arms.iter().for_each(|a| self.block(&a.1));
            }
            EK::Within(t, body, late) => {
                self.expr(t);
                self.block(body);
                self.block(late);
                for s in &body.stmts {
                    if let Stmt::Every { period, .. } = s {
                        if let (EK::Qty(all, _), EK::Qty(one, _)) = (&t.kind, &period.kind) {
                            if all < one {
                                self.say(period.span, format!("the {} around this loop are over before it comes round again", self.tight(t.span)), "give it more time, or make the loop faster".into());
                            }
                        }
                    }
                }
            }
            EK::Block(b) | EK::Arena(b) | EK::Steady(b) | EK::Lambda(_, _, b) => self.block(b),
            EK::Else(a, b) => {
                self.expr(a);
                self.block(b);
            }
        }
    }

    /// Is this what a sensor gave?
    fn measures(&self, e: &Expr) -> bool {
        match &e.kind {
            EK::Call(f, _) => matches!(&f.kind, EK::Ident(n) if self.sensors.contains(n)),
            EK::Ident(n) => self.measured.contains(n),
            EK::Else(a, _) | EK::To(a, ..) => self.measures(a),
            _ => false,
        }
    }

    /// `if x { } else if x { }`: nobody gets to the second one.
    fn again(&mut self, c: &Expr, mut or: Option<&Block>) {
        let first = self.tight(c.span);
        if first.is_empty() || first.contains('(') {
            return;
        }
        while let Some(Block { stmts, .. }) = or {
            let [Stmt::Expr(Expr { kind: EK::If(next, _, b), .. })] = &stmts[..] else { return };
            if next.span != c.span && self.tight(next.span) == first {
                let line = self.src.line_col(c.span).0;
                self.say(next.span, format!("line {line} asks the same, so nobody gets here"), "one of the two was meant to be something else".into());
                return;
            }
            or = b.as_ref();
        }
    }
}
