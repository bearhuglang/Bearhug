#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Span {
    pub file: u32,
    pub lo: u32,
    pub hi: u32,
}

impl Span {
    pub fn to(self, o: Span) -> Span {
        Span { file: self.file, lo: self.lo, hi: o.hi.max(self.hi) }
    }
}

#[derive(Clone, Debug)]
pub struct Diag {
    pub code: &'static str,
    pub msg: String,
    pub span: Span,
    pub hint: Option<String>,
    pub notes: Vec<String>,
    pub edit: Option<Edit>,
}

/// The change that puts a mistake right, where there is only one.
#[derive(Clone, Debug)]
pub struct Edit {
    pub says: String,
    pub parts: Vec<Change>,
}

/// What is there now, without the spaces around it, and what goes in its place.
#[derive(Clone, Debug)]
pub struct Change {
    pub span: Span,
    pub old: String,
    pub new: String,
}

impl Edit {
    /// `old` becomes `new`.
    pub fn swap(span: Span, old: &str, new: &str) -> Edit {
        Edit::at(format!("Change `{old}` to `{new}`"), span, old, new)
    }

    pub fn at(says: impl Into<String>, span: Span, old: &str, new: &str) -> Edit {
        Edit { says: says.into(), parts: vec![Change { span, old: old.into(), new: new.into() }] }
    }

    /// Something goes in front of a piece of the program, something behind it, or both.
    pub fn wrap(says: impl Into<String>, span: Span, before: &str, after: &str) -> Edit {
        let put = |at: u32, new: &str| Change { span: Span { lo: at, hi: at, ..span }, old: String::new(), new: new.into() };
        let both = [put(span.lo, before), put(span.hi, after)];
        Edit { says: says.into(), parts: both.into_iter().filter(|p| !p.new.is_empty()).collect() }
    }

    pub fn copy(span: Span) -> Edit {
        Edit::wrap("Take a copy with `.copy()`", span, "", ".copy()")
    }
}

/// Puts an edit on a mistake that is on its way out.
pub trait Fixed {
    fn fixed(self, edit: Edit) -> Self;
}

impl Fixed for Box<Diag> {
    fn fixed(mut self, edit: Edit) -> Self {
        self.edit = Some(edit);
        self
    }
}

impl<T> Fixed for Res<T> {
    fn fixed(self, edit: Edit) -> Self {
        self.map_err(|d| d.fixed(edit))
    }
}

pub type Res<T> = Result<T, Box<Diag>>;

pub fn diag(code: &'static str, span: Span, msg: impl Into<String>) -> Box<Diag> {
    Box::new(Diag { code, msg: msg.into(), span, hint: None, notes: vec![], edit: None })
}

pub fn err<T>(code: &'static str, span: Span, msg: impl Into<String>) -> Res<T> {
    Err(diag(code, span, msg))
}

pub fn diag_hint(code: &'static str, span: Span, msg: impl Into<String>, hint: impl Into<String>) -> Box<Diag> {
    let mut d = diag(code, span, msg);
    d.hint = Some(hint.into());
    d
}

pub fn err_hint<T>(code: &'static str, span: Span, msg: impl Into<String>, hint: impl Into<String>) -> Res<T> {
    let mut d = diag(code, span, msg);
    d.hint = Some(hint.into());
    Err(d)
}

#[derive(Default)]
pub struct Sources {
    pub files: Vec<(String, String)>,
}

impl Sources {
    pub fn line_col(&self, s: Span) -> (usize, usize) {
        let text = &self.files[s.file as usize].1;
        let lo = (s.lo as usize).min(text.len());
        let before = &text.as_bytes()[..lo];
        let line = before.iter().filter(|b| **b == b'\n').count() + 1;
        let start = before.iter().rposition(|b| *b == b'\n').map_or(0, |p| p + 1);
        (line, String::from_utf8_lossy(&before[start..]).chars().count() + 1)
    }

    /// A note with its places as line numbers: `@120@` is a place in the file
    /// of the mistake, `@2:120@` one in another file.
    pub fn places(&self, note: &str, by: Span) -> String {
        let mut parts = note.split('@');
        let mut out = parts.next().unwrap_or("").to_string();
        while let (Some(place), rest) = (parts.next(), parts.next()) {
            let (file, lo) = match place.split_once(':') {
                Some((f, lo)) => (f.parse().ok(), lo.parse().ok()),
                None => (Some(by.file), place.parse().ok()),
            };
            match (file, lo) {
                (Some(file), Some(lo)) => out += &self.loc(Span { file, lo, hi: lo }),
                _ => out += place,
            }
            out += rest.unwrap_or("");
        }
        out
    }

    /// The edit of a mistake, if the program has there what the edit thinks it has.
    pub fn edit<'a>(&self, d: &'a Diag) -> Option<&'a Edit> {
        let there = |p: &Change| self.files.get(p.span.file as usize).and_then(|f| f.1.get(p.span.lo as usize..p.span.hi as usize)).is_some_and(|t| t.trim() == p.old);
        d.edit.as_ref().filter(|e| e.parts.iter().all(there))
    }

    pub fn loc(&self, s: Span) -> String {
        format!("{}:{}", self.files[s.file as usize].0, self.line_col(s).0)
    }

    pub fn render(&self, d: &Diag) -> String {
        let (path, text) = &self.files[d.span.file as usize];
        let (line, col) = self.line_col(d.span);
        let src = text.lines().nth(line - 1).unwrap_or("");
        let width = text.get(d.span.lo as usize..d.span.hi as usize).map_or(1, |t| {
            t.lines().next().unwrap_or("").chars().count().max(1)
        });
        let gutter = line.to_string().len();
        let pad = " ".repeat(gutter);
        // keep tabs so the caret lines up with the source line
        let lead: String = src.chars().take(col - 1).map(|c| if c == '\t' { '\t' } else { ' ' }).collect();
        // without a number it is no mistake, only worth a look
        let mut out = if d.code.is_empty() { format!("look: {}\n", d.msg) } else { format!("error[{}]: {}\n", d.code, d.msg) };
        out += &format!("{pad}--> {path}:{line}:{col}\n");
        out += &format!("{pad} |\n{line} | {src}\n{pad} | {lead}{}\n", "^".repeat(width));
        for n in &d.notes {
            out += &format!("{pad} = {}\n", n.replace('\n', &format!("\n{pad}   ")));
        }
        if let Some(h) = &d.hint {
            out += &format!("{pad} = fix: {h}\n");
        }
        out
    }

    pub fn json(&self, d: &Diag) -> String {
        let (line, col) = self.line_col(d.span);
        // where it ends, for an editor that underlines it
        let (end_line, end_col) = self.line_col(Span { lo: d.span.hi.max(d.span.lo), ..d.span });
        let notes: Vec<String> = d.notes.iter().map(|n| quote(n)).collect();
        let edit = self.edit(d).map_or("null".to_string(), |e| {
            let parts = e.parts.iter().map(|p| {
                let ((line, col), (end_line, end_col)) = (self.line_col(p.span), self.line_col(Span { lo: p.span.hi, ..p.span }));
                format!("{{\"line\":{line},\"col\":{col},\"end_line\":{end_line},\"end_col\":{end_col},\"text\":{}}}", quote(&p.new))
            });
            format!("{{\"says\":{},\"parts\":[{}]}}", quote(&e.says), parts.collect::<Vec<_>>().join(","))
        });
        format!(
            "{{\"code\":{},\"message\":{},\"file\":{},\"line\":{line},\"col\":{col},\"end_line\":{end_line},\"end_col\":{end_col},\"fix\":{},\"notes\":[{}],\"edit\":{edit}}}",
            quote(d.code),
            quote(&d.msg),
            quote(&self.files[d.span.file as usize].0),
            d.hint.as_ref().map_or("null".into(), |h| quote(h)),
            notes.join(",")
        )
    }
}

pub fn quote(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o += "\\\"",
            '\\' => o += "\\\\",
            '\n' => o += "\\n",
            '\t' => o += "\\t",
            c if (c as u32) < 32 => o += &format!("\\u{:04x}", c as u32),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}
