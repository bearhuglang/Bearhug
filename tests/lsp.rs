//! Talks to `bearhug lsp` the way an editor does: opens files, changes them
//! without saving, and asks what is under the cursor.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

const LIMITS: &str = "\
// What the wheels may do.
type Speed = -2m/s..=2m/s

const TOP = 1.5m/s

setting cruise: Speed = 1m/s

frame Base
frame Camera

struct Wheel {
    turn: rad/s
    size: m
}

// How fast a wheel of this size goes over the ground.
fn Wheel.over_ground(self) -> m/s {
    self.turn * self.size
}

// The speed that is safe at this distance from a wall.
// Half of it is gone in a second.
fn safe(gap: m) -> m/s {
    min(min(TOP, cruise), gap / 2s)
}
";

const DRIVE: &str = "\
use limits

fn main() {
    let gap = 3m
    let v = safe(gap)
    let w = Wheel { turn: 2rad/s, size: 10cm }
    let p = Camera.point(1m, 0m, 0m)
    let push = Base.vec(v, 0m/s, 0m/s)
    let top = Speed.clamp(v)
    print(\"{v to m/s} {w.over_ground() to m/s} {p.x to m} {push.x to m/s} {top to m/s}\")
}
";

const SHAPES: &str = "\
use limits

enum Shape {
    Round(m)
    Box(m, m)
}

type Count = 0..=3

// A door that is pushed open, three times at most.
machine Door {
    open: bool = false
    pushes: Count = 0
    on push when !open && pushes < 3 {
        open = true
        pushes += 1
    }
    on pull { open = false }
}

fn first<T>(xs: [T]) -> T? {
    if xs.len == 0 { return none }
    let found = xs[0]
    found
}

fn width(s: Shape) -> m {
    match s {
        Shape.Round(r) => r * 2.0
        Shape.Box(w, h) => max(w, h)
    }
}

fn main() {
    var door = Door()
    door.push()
    let gaps = [1m, 2m]
    for g in gaps {
        let g = g * 2.0
        print(g)
    }
    if let near = first(gaps) { print(near) }
    var sizes = [\"door\": 1m]
    sizes[\"gate\"] = 3m
    for name, wide in sizes { print(\"{name} {wide}\") }
    let n = first([1, 2]) else 0
    print(\"{width(Shape.Box(float(n) * 1m, 2m))} {door.open}\")
}
";

const VALUES: &str = "\
use limits

struct Check { name: str, ok: fn(m) -> bool }

// Twice the gap.
fn double(gap: m) -> m { gap * 2.0 }

fn main() {
    let reach = 3m
    let grow = double
    let near = fn(d: m) -> bool { d < reach }
    let c = Check { name: \"near\", ok: near.copy() }
    let gaps = [1m, 5m]
    let far = gaps.filter(fn(g) { !near(g) })
    let slow = gaps.map(fn(w) { safe(w) })
    print(c.ok(grow(1m)))
    print(far)
    print(slow)
}
";

struct Editor {
    child: Child,
    to: ChildStdin,
    from: Receiver<String>,
    id: u32,
    /// the last list of mistakes for each file
    lists: HashMap<String, String>,
    dir: PathBuf,
}

/// A text the way it is written in JSON.
const JOINTS: &str = "\
type Speed = -0.3rad/s..=0.3rad/s

enum Joint { Pan, Shoulder }

sensor fn angle(j: Joint) -> rad? fresh 300ms

// Turns one joint.
motor fn speed(j: Joint, v: Speed)
    when v == 0rad/s || abs(angle(j)) < 1.5rad
    off 0rad/s

fn main() {
    let _ = speed(Joint.Pan, 0.1rad/s)
    for each in Joint.all {
        let _ = speed(each, 0.1rad/s)
        print(angle(each))
    }
}
";

fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n"))
}

/// A path the way an editor names a file.
fn uri(path: &Path) -> String {
    let p = path.to_string_lossy().replace('\\', "/");
    let mut u = String::from(if p.starts_with('/') { "file://" } else { "file:///" });
    for b in p.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) || (b == b':' && cfg!(windows)) {
            u.push(b as char);
        } else {
            u += &format!("%{b:02X}");
        }
    }
    u
}

/// Where `word` is in `text` the way an editor counts: lines from 0, and in
/// the line UTF-16 units. `skip` goes that many bytes into the word.
fn place(text: &str, word: &str, skip: usize) -> (usize, usize) {
    let i = text.find(word).unwrap_or_else(|| panic!("no `{word}` in the text")) + skip;
    let start = text[..i].rfind('\n').map_or(0, |p| p + 1);
    (text[..i].matches('\n').count(), text[start..i].encode_utf16().count())
}

fn position((line, character): (usize, usize)) -> String {
    format!("{{\"line\":{line},\"character\":{character}}}")
}

/// The range of `name`, found at `skip` into `word`.
fn range(text: &str, word: &str, skip: usize, name: &str) -> String {
    let (line, character) = place(text, word, skip);
    format!("\"range\":{{\"start\":{},\"end\":{}}}", position((line, character)), position((line, character + name.encode_utf16().count())))
}

impl Editor {
    fn start(name: &str) -> Editor {
        let dir = std::env::temp_dir().join(format!("bearhug-lsp-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_bearhug")).arg("lsp").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        let mut out = BufReader::new(child.stdout.take().unwrap());
        let (give, from) = channel();
        std::thread::spawn(move || loop {
            let mut length = 0;
            loop {
                let mut line = String::new();
                if out.read_line(&mut line).unwrap_or(0) == 0 {
                    return;
                }
                if let Some(n) = line.strip_prefix("Content-Length: ") {
                    length = n.trim().parse().unwrap();
                }
                if line == "\r\n" {
                    break;
                }
            }
            let mut body = vec![0; length];
            if out.read_exact(&mut body).is_err() || give.send(String::from_utf8(body).unwrap()).is_err() {
                return;
            }
        });
        let to = child.stdin.take().unwrap();
        let mut e = Editor { child, to, from, id: 0, lists: HashMap::new(), dir };
        let hello = e.ask("initialize", "{\"processId\":null,\"rootUri\":null,\"capabilities\":{}}");
        assert!(hello.contains("\"hoverProvider\":true") && hello.contains("\"definitionProvider\":true"), "{hello}");
        // the whole text comes with each change
        assert!(hello.contains("\"change\":1"), "{hello}");
        e.tell("initialized", "{}");
        e
    }

    fn bytes(&mut self, b: &[u8]) {
        self.to.write_all(b).unwrap();
        self.to.flush().unwrap();
    }

    fn send(&mut self, body: &str) {
        self.bytes(format!("Content-Length: {}\r\n\r\n{body}", body.len()).as_bytes());
    }

    fn tell(&mut self, method: &str, params: &str) {
        self.send(&format!("{{\"jsonrpc\":\"2.0\",\"method\":\"{method}\",\"params\":{params}}}"));
    }

    /// The next message. What it says about mistakes is kept.
    fn next(&mut self) -> String {
        let m = self.from.recv_timeout(Duration::from_secs(20)).expect("no answer from bearhug lsp");
        if m.contains("\"method\":\"textDocument/publishDiagnostics\"") {
            let file = m.split("\"uri\":\"").nth(1).unwrap().split('"').next().unwrap();
            let list = m.split("\"diagnostics\":").nth(1).unwrap().strip_suffix("}}").unwrap();
            self.lists.insert(file.to_string(), list.to_string());
        }
        m
    }

    /// Asks, and gives what comes after the id in the answer.
    fn ask(&mut self, method: &str, params: &str) -> String {
        self.id += 1;
        self.send(&format!("{{\"jsonrpc\":\"2.0\",\"id\":{},\"method\":\"{method}\",\"params\":{params}}}", self.id));
        let head = format!("{{\"jsonrpc\":\"2.0\",\"id\":{},", self.id);
        loop {
            if let Some(rest) = self.next().strip_prefix(&head) {
                return rest.strip_suffix('}').unwrap().to_string();
            }
        }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    fn uri(&self, name: &str) -> String {
        uri(&self.path(name))
    }

    fn save(&self, name: &str, text: &str) {
        std::fs::write(self.path(name), text).unwrap();
    }

    fn open(&mut self, name: &str, text: &str) {
        self.tell("textDocument/didOpen", &format!("{{\"textDocument\":{{\"uri\":\"{}\",\"languageId\":\"bearhug\",\"version\":1,\"text\":{}}}}}", self.uri(name), quote(text)));
    }

    fn change(&mut self, name: &str, text: &str) {
        self.tell("textDocument/didChange", &format!("{{\"textDocument\":{{\"uri\":\"{}\",\"version\":2}},\"contentChanges\":[{{\"text\":{}}}]}}", self.uri(name), quote(text)));
    }

    fn close(&mut self, name: &str) {
        self.tell("textDocument/didClose", &format!("{{\"textDocument\":{{\"uri\":\"{}\"}}}}", self.uri(name)));
    }

    /// What the editor shows as wrong in a file now, or nothing if the server
    /// never said anything about the file.
    fn mistakes(&mut self, name: &str) -> Option<String> {
        // the server answers in order, so after this everything before it is in
        self.ask("bearhug/nothing", "{}");
        let end = format!("/{name}");
        let mut all = self.lists.iter().filter(|l| l.0.ends_with(&end));
        let one = all.next().map(|l| l.1.clone());
        assert!(all.next().is_none(), "two names for {name}: {:?}", self.lists.keys());
        one
    }

    fn at(&mut self, method: &str, name: &str, text: &str, word: &str, skip: usize) -> String {
        let params = format!("{{\"textDocument\":{{\"uri\":\"{}\"}},\"position\":{}}}", self.uri(name), position(place(text, word, skip)));
        self.ask(method, &params)
    }

    fn hover(&mut self, name: &str, text: &str, word: &str, skip: usize) -> String {
        self.at("textDocument/hover", name, text, word, skip)
    }

    /// Asks where the name at `skip` into `word` is declared, and wants it to
    /// be `name` at `to_skip` into `to_word` of the file `to`.
    #[allow(clippy::too_many_arguments)]
    fn goes(&mut self, file: &str, text: &str, word: &str, skip: usize, to: &str, to_text: &str, to_word: &str, to_skip: usize, name: &str) {
        let got = self.at("textDocument/definition", file, text, word, skip);
        let end = format!("/{to}\",{}}}", range(to_text, to_word, to_skip, name));
        assert!(got.ends_with(&end), "`{word}` + {skip} goes to {got}\nand not to {end}");
    }

    /// Says goodbye, and gives the exit code.
    fn end(mut self) -> i32 {
        assert_eq!(self.ask("shutdown", "null"), "\"result\":null");
        self.tell("exit", "null");
        let code = self.child.wait().unwrap().code().unwrap();
        let _ = std::fs::remove_dir_all(&self.dir);
        code
    }
}

#[test]
fn mistakes() {
    let mut e = Editor::start("mistakes");
    let good = "fn main() {\n    let gap = 3m\n    let late = gap / 1s\n    print(\"{late to m/s}\")\n}\n";
    let bad = good.replace("gap / 1s", "gap + 1s");
    // the file on the disk is fine: it is the text in the editor that counts
    e.save("a.bear", good);
    e.open("a.bear", &bad);
    let list = e.mistakes("a.bear").unwrap();
    assert!(list.starts_with(&format!("[{{{},\"severity\":1,\"source\":\"bearhug\",", range(&bad, "gap + 1s", 0, "gap + 1s"))), "{list}");
    assert!(list.contains("\"code\":\"D011\"") && list.contains("needs the same unit on both sides"), "{list}");
    e.change("a.bear", good);
    assert_eq!(e.mistakes("a.bear").unwrap(), "[]");
    // the fix is in the message
    e.change("a.bear", &good.replace("gap / 1s", "gap / 1m\n    let late: m/s = late"));
    let list = e.mistakes("a.bear").unwrap();
    assert!(list.contains("\"message\":\"expected `m/s`, found `float`\\na plain number has no unit. Write one, for example `1m/s`\""), "{list}");
    // and so are the notes, with a place in them as a line number
    let moved = "fn main() {\n    let a = [1]\n    let b = a\n    print(a)\n    print(b)\n}\n";
    e.change("a.bear", moved);
    let list = e.mistakes("a.bear").unwrap();
    assert!(list.contains("\"code\":\"D040\"") && list.contains("a.bear:3"), "{list}");
    // a mistake in the grammar
    e.change("a.bear", "fn main( {\n}\n");
    let list = e.mistakes("a.bear").unwrap();
    assert!(list.contains("\"code\":\"D003\"") && list.contains("\"start\":{\"line\":0,\"character\":9}"), "{list}");
    // one that takes the whole program to find
    let lock = "machine Airlock {\n    inner: bool = false\n    outer: bool = false\n    on open_inner when !outer { inner = true }\n    on open_outer { outer = true }\n    never inner && outer\n}\nfn main() {}\n";
    e.change("a.bear", lock);
    let list = e.mistakes("a.bear").unwrap();
    assert!(list.contains("\"code\":\"D030\"") && list.contains("2. open_outer -> outer = true"), "{list}");
    e.change("a.bear", good);
    assert_eq!(e.mistakes("a.bear").unwrap(), "[]");
    assert_eq!(e.end(), 0);
}

#[test]
fn used_file() {
    let mut e = Editor::start("used");
    let bad = LIMITS.replace("gap / 2s", "gap / 2m");
    e.save("limits.bear", &bad);
    e.save("drive.bear", DRIVE);
    e.open("drive.bear", DRIVE);
    // the mistake is shown in the file it is in, which isn't open
    assert_eq!(e.mistakes("drive.bear").unwrap(), "[]");
    let list = e.mistakes("limits.bear").unwrap();
    assert!(list.contains("\"code\":\"D011\"") && list.contains(&range(&bad, "gap / 2m", 0, "gap / 2m")), "{list}");
    // mended in the editor and not saved
    e.open("limits.bear", LIMITS);
    assert_eq!(e.mistakes("limits.bear").unwrap(), "[]");
    assert!(e.hover("drive.bear", DRIVE, "let v", 4).contains("v: m/s"));
    // broken in another way, which shows in the file that uses it too
    e.change("limits.bear", &LIMITS.replace("fn safe(gap: m)", "fn safe(gap: s)"));
    assert!(e.mistakes("limits.bear").unwrap().contains("D011"));
    let list = e.mistakes("drive.bear").unwrap();
    assert!(list.contains("\"code\":\"D011\"") && list.contains(&range(DRIVE, "safe(gap)", 5, "gap")), "{list}");
    e.change("limits.bear", LIMITS);
    assert_eq!(e.mistakes("limits.bear").unwrap(), "[]");
    assert_eq!(e.mistakes("drive.bear").unwrap(), "[]");
    // closed: what is on the disk counts again
    e.close("limits.bear");
    assert!(e.mistakes("limits.bear").unwrap().contains("D011"));
    e.save("limits.bear", LIMITS);
    e.tell("textDocument/didSave", &format!("{{\"textDocument\":{{\"uri\":\"{}\"}}}}", e.uri("drive.bear")));
    assert_eq!(e.mistakes("limits.bear").unwrap(), "[]");
    // a file that isn't there is a mistake in the line that asks for it
    let lost = DRIVE.replace("use limits", "use nothing_here");
    e.change("drive.bear", &lost);
    let list = e.mistakes("drive.bear").unwrap();
    assert!(list.contains("can't read") && list.contains(&range(&lost, "use nothing_here", 0, "use nothing_here")), "{list}");
    assert_eq!(e.end(), 0);
}

#[test]
fn hover() {
    let mut e = Editor::start("hover");
    e.save("limits.bear", LIMITS);
    e.open("drive.bear", DRIVE);
    let mut says = |word: &str, skip: usize, want: &str| {
        let got = e.hover("drive.bear", DRIVE, word, skip);
        assert!(got.contains(want), "`{word}` + {skip} says {got}\nand not {want}");
        got
    };
    // a variable with a unit, where it is declared and where it is used
    says("let v", 4, "```bearhug\\nv: m/s\\n```");
    says("safe(gap)", 5, "gap: m\\n");
    says("{v to m/s}", 1, "v: m/s\\n");
    // the answer says which piece of text it is about
    let got = says("let gap", 4, "gap: m\\n");
    assert!(got.contains(&range(DRIVE, "let gap", 4, "gap")), "{got}");
    // a point and a vector with their frame, and a type with a range
    says("let p", 4, "p: point in Camera\\n");
    says("let push", 4, "push: m/s in Base\\n");
    says("let top", 4, "top: Speed\\n");
    says("let w", 4, "w: Wheel\\n");
    // a field, and a number with its unit
    says("{p.x to m}", 3, "x: m\\n");
    says("10cm", 1, "```bearhug\\nm\\n```");
    // a function: its first line and the comment above it
    says("safe(gap)", 0, "```bearhug\\nfn safe(gap: m) -> m/s\\n```\\n\\nThe speed that is safe at this distance from a wall.\\nHalf of it is gone in a second.");
    says("w.over_ground()", 3, "fn Wheel.over_ground(self) -> m/s\\n```\\n\\nHow fast a wheel");
    // a type, a constant and a frame
    says("Wheel {", 0, "struct Wheel {\\n    turn: rad/s\\n    size: m\\n}");
    says("Speed.clamp", 0, "type Speed = -2m/s..=2m/s\\n```\\n\\nWhat the wheels may do.");
    says("Camera.point", 0, "frame Camera\\n");
    says("turn: 2rad/s", 0, "turn: rad/s\\n");
    // a loop's variable, one that hides it, and what a pattern takes out
    e.open("shapes.bear", SHAPES);
    assert_eq!(e.mistakes("shapes.bear").unwrap(), "[]");
    let mut says = |word: &str, skip: usize, want: &str| {
        let got = e.hover("shapes.bear", SHAPES, word, skip);
        assert!(got.contains(want), "`{word}` + {skip} says {got}\nand not {want}");
    };
    says("for g in gaps", 4, "g: m\\n");
    says("for g in gaps", 9, "gaps: [m]\\n");
    says("let g = g * 2.0", 4, "g: m\\n");
    says("if let near", 7, "near: m\\n");
    says("Shape.Box(w, h) =>", 13, "h: m\\n");
    says("let n = first", 4, "n: int\\n");
    // a map, and the two names of a loop over it
    says("sizes[", 0, "sizes: [str: m]\\n");
    says("for name, wide in sizes", 4, "name: str\\n");
    says("for name, wide in sizes", 10, "wide: m\\n");
    says("for name, wide in sizes", 18, "sizes: [str: m]\\n");
    says("{name} {wide}", 9, "wide: m\\n");
    // in a generic function a variable has a type for each way the function is used
    says("let found", 4, "```bearhug\\nfound: m\\nfound: int\\n```");
    says("first(gaps)", 0, "fn first<T>(xs: [T]) -> T?\\n");
    // a variant, a machine, its fields and its actions
    says("Shape.Round(r) =>", 6, "```bearhug\\nRound(m)\\n```");
    says("Shape.Box(float", 6, "Box: Shape\\n");
    says("var door = Door()", 11, "machine Door {\\n    open: bool = false\\n");
    says("var door = Door()", 11, "```\\n\\nA door that is pushed open, three times at most.");
    says("door.push()", 5, "```bearhug\\non push when !open && pushes < 3\\n```");
    says("pushes += 1", 0, "pushes: Count\\n");
    says("{door.open}", 6, "open: bool\\n");
    says("on pull", 3, "```bearhug\\non pull\\n```");
    assert_eq!(e.hover("shapes.bear", SHAPES, "use limits", 4), "\"result\":null");
    // nothing in a comment, in the words of a text, or on a keyword
    for (word, skip) in [("let gap", 0), ("print(\"{v", 6)] {
        assert_eq!(e.hover("drive.bear", DRIVE, word, skip), "\"result\":null", "`{word}` + {skip}");
    }
    e.open("limits.bear", LIMITS);
    assert_eq!(e.hover("limits.bear", LIMITS, "What the wheels", 6), "\"result\":null");
    assert!(e.hover("limits.bear", LIMITS, "min(TOP", 4).contains("const TOP = 1.5m/s\\n```\\n\\n`m/s`"));
    assert!(e.hover("limits.bear", LIMITS, "cruise)", 0).contains("setting cruise: Speed = 1m/s\\n```\\n\\n`Speed`"));
    // one of a group, named by its case or picked by a value, is the group
    e.open("joints.bear", JOINTS);
    for word in ["speed(Joint.Pan", "speed(each", "angle(each"] {
        let got = e.hover("joints.bear", JOINTS, word, 0);
        let want = if word.starts_with("speed") { "motor fn speed(j: Joint, v: Speed)\\n    when v == 0rad/s || abs(angle(j)) < 1.5rad\\n    off 0rad/s\\n```\\n\\nTurns one joint." } else { "sensor fn angle(j: Joint) -> rad? fresh 300ms" };
        assert!(got.contains(want), "`{word}` says {got}");
    }
    assert!(e.hover("joints.bear", JOINTS, "angle(j)", 0).contains("sensor fn angle(j: Joint) -> rad? fresh 300ms"));
    assert!(e.hover("limits.bear", LIMITS, "self.turn * self.size", 5).contains("turn: rad/s\\n"));
    // on a sign, what the two sides make together
    let got = e.hover("limits.bear", LIMITS, "gap / 2s", 4);
    assert!(got.contains("```bearhug\\nm/s\\n```") && got.contains(&range(LIMITS, "gap / 2s", 4, "/")), "{got}");
    // a mistake in one function leaves the others alone, and the one it is in up to there
    let half = DRIVE.replace("let p = Camera.point(1m, 0m, 0m)", "let p = Camera.point(1m, 0m, 0s)") + "\nfn other(n: m) -> m {\n    n * 2.0\n}\n";
    e.change("drive.bear", &half);
    assert!(e.mistakes("drive.bear").unwrap().contains("\"code\""));
    assert!(e.hover("drive.bear", &half, "n * 2.0", 0).contains("n: m\\n"));
    assert!(e.hover("drive.bear", &half, "let v", 4).contains("v: m/s\\n"));
    assert_eq!(e.hover("drive.bear", &half, "let push", 4), "\"result\":null");
    assert_eq!(e.end(), 0);
}

#[test]
fn definition() {
    let mut e = Editor::start("definition");
    e.save("limits.bear", LIMITS);
    e.open("drive.bear", DRIVE);
    // in the file: a variable where it is used, and where it is declared
    e.goes("drive.bear", DRIVE, "safe(gap)", 5, "drive.bear", DRIVE, "let gap", 4, "gap");
    e.goes("drive.bear", DRIVE, "{v to m/s}", 1, "drive.bear", DRIVE, "let v", 4, "v");
    e.goes("drive.bear", DRIVE, "let w", 4, "drive.bear", DRIVE, "let w", 4, "w");
    // into the file that is used: a function, a method, a type, a constant, a frame, a field
    e.goes("drive.bear", DRIVE, "safe(gap)", 0, "limits.bear", LIMITS, "fn safe", 3, "safe");
    e.goes("drive.bear", DRIVE, "w.over_ground()", 2, "limits.bear", LIMITS, "fn Wheel.over_ground", 9, "over_ground");
    e.goes("drive.bear", DRIVE, "Wheel {", 0, "limits.bear", LIMITS, "struct Wheel", 7, "Wheel");
    e.goes("drive.bear", DRIVE, "Speed.clamp", 0, "limits.bear", LIMITS, "type Speed", 5, "Speed");
    e.goes("drive.bear", DRIVE, "Camera.point", 0, "limits.bear", LIMITS, "frame Camera", 6, "Camera");
    e.goes("drive.bear", DRIVE, "size: 10cm", 0, "limits.bear", LIMITS, "size: m", 0, "size");
    // and in that file, when it is the one that is open
    e.open("limits.bear", LIMITS);
    e.goes("limits.bear", LIMITS, "min(TOP", 4, "limits.bear", LIMITS, "const TOP", 6, "TOP");
    e.goes("limits.bear", LIMITS, "cruise), gap", 9, "limits.bear", LIMITS, "fn safe(gap", 8, "gap");
    e.goes("limits.bear", LIMITS, "cruise), gap", 0, "limits.bear", LIMITS, "setting cruise", 8, "cruise");
    e.goes("limits.bear", LIMITS, "self.turn", 0, "limits.bear", LIMITS, "over_ground(self", 12, "self");
    e.goes("limits.bear", LIMITS, "self.turn", 5, "limits.bear", LIMITS, "turn: rad/s", 0, "turn");
    e.goes("limits.bear", LIMITS, "self.turn * self.size", 17, "limits.bear", LIMITS, "size: m", 0, "size");
    // a loop's variable, one that hides it, and what a pattern takes out
    e.open("shapes.bear", SHAPES);
    e.goes("shapes.bear", SHAPES, "let g = g * 2.0", 8, "shapes.bear", SHAPES, "for g in gaps", 4, "g");
    e.goes("shapes.bear", SHAPES, "print(g)", 6, "shapes.bear", SHAPES, "let g = g * 2.0", 4, "g");
    e.goes("shapes.bear", SHAPES, "for g in gaps", 4, "shapes.bear", SHAPES, "for g in gaps", 4, "g");
    e.goes("shapes.bear", SHAPES, "print(near)", 6, "shapes.bear", SHAPES, "if let near", 7, "near");
    e.goes("shapes.bear", SHAPES, "max(w, h)", 7, "shapes.bear", SHAPES, "Shape.Box(w, h) =>", 13, "h");
    e.goes("shapes.bear", SHAPES, "found\n", 0, "shapes.bear", SHAPES, "let found", 4, "found");
    // a variant, a machine, its fields and its actions
    e.goes("shapes.bear", SHAPES, "Shape.Round(r) =>", 6, "shapes.bear", SHAPES, "Round(m)", 0, "Round");
    e.goes("shapes.bear", SHAPES, "Shape.Box(float", 0, "shapes.bear", SHAPES, "enum Shape", 5, "Shape");
    e.goes("shapes.bear", SHAPES, "var door = Door()", 11, "shapes.bear", SHAPES, "machine Door", 8, "Door");
    e.goes("shapes.bear", SHAPES, "door.push()", 5, "shapes.bear", SHAPES, "on push", 3, "push");
    e.goes("shapes.bear", SHAPES, "open = true", 0, "shapes.bear", SHAPES, "open: bool", 0, "open");
    e.goes("shapes.bear", SHAPES, "{door.open}", 6, "shapes.bear", SHAPES, "open: bool", 0, "open");
    e.goes("shapes.bear", SHAPES, "pushes < 3", 0, "shapes.bear", SHAPES, "pushes: Count", 0, "pushes");
    // the name of a file that is used is the start of that file
    let got = e.at("textDocument/definition", "shapes.bear", SHAPES, "use limits", 4);
    assert!(got.ends_with("/limits.bear\",\"range\":{\"start\":{\"line\":0,\"character\":0},\"end\":{\"line\":0,\"character\":0}}}"), "{got}");
    // a unit and a function that comes with the language are declared nowhere
    for (word, skip) in [("min(TOP", 0), ("gap: m)", 5), ("Speed.clamp(v)", 6)] {
        let (name, text) = if word.starts_with("Speed") { ("drive.bear", DRIVE) } else { ("limits.bear", LIMITS) };
        assert_eq!(e.at("textDocument/definition", name, text, word, skip), "\"result\":null", "`{word}` + {skip}");
    }
    assert_eq!(e.end(), 0);
}

#[test]
fn function_values() {
    let mut e = Editor::start("values");
    e.save("limits.bear", LIMITS);
    e.open("values.bear", VALUES);
    assert_eq!(e.mistakes("values.bear").unwrap(), "[]");
    let mut says = |word: &str, skip: usize, want: &str| {
        let got = e.hover("values.bear", VALUES, word, skip);
        assert!(got.contains(want), "`{word}` + {skip} says {got}\nand not {want}");
    };
    // a variable that holds a function, and the function it was made from
    says("let grow", 4, "```bearhug\\ngrow: fn(m) -> m\\n```");
    says("= double", 2, "```bearhug\\nfn double(gap: m) -> m\\n```\\n\\nTwice the gap.");
    says("grow(1m)", 0, "grow: fn(m) -> m\\n");
    // an anonymous function: itself, what it takes, and what it holds from outside
    says("let near", 4, "near: fn(m) -> bool\\n");
    says("fn(d: m)", 0, "```bearhug\\nfn(m) -> bool\\n```");
    says("fn(d: m)", 3, "d: m\\n");
    says("d < reach", 0, "d: m\\n");
    says("d < reach", 4, "reach: m\\n");
    // one whose types come from where it is used
    says("fn(g) {", 3, "g: m\\n");
    says("!near(g)", 1, "near: fn(m) -> bool\\n");
    says("fn(w) {", 0, "```bearhug\\nfn(m) -> m/s\\n```");
    says("safe(w)", 0, "fn safe(gap: m) -> m/s\\n");
    says("let far", 4, "far: [m]\\n");
    says("let slow", 4, "slow: [m/s]\\n");
    // a field that holds one, where it is called
    says("c.ok(", 2, "ok: fn(m) -> bool\\n");
    e.goes("values.bear", VALUES, "= double", 2, "values.bear", VALUES, "fn double", 3, "double");
    e.goes("values.bear", VALUES, "grow(1m)", 0, "values.bear", VALUES, "let grow", 4, "grow");
    e.goes("values.bear", VALUES, "d < reach", 0, "values.bear", VALUES, "fn(d: m)", 3, "d");
    e.goes("values.bear", VALUES, "d < reach", 4, "values.bear", VALUES, "let reach", 4, "reach");
    e.goes("values.bear", VALUES, "!near(g)", 1, "values.bear", VALUES, "let near", 4, "near");
    e.goes("values.bear", VALUES, "!near(g)", 6, "values.bear", VALUES, "fn(g) {", 3, "g");
    e.goes("values.bear", VALUES, "safe(w)", 0, "limits.bear", LIMITS, "fn safe", 3, "safe");
    e.goes("values.bear", VALUES, "safe(w)", 5, "values.bear", VALUES, "fn(w) {", 3, "w");
    e.goes("values.bear", VALUES, "c.ok(", 2, "values.bear", VALUES, "ok: fn(m)", 0, "ok");
    // a helper that comes with the language is declared nowhere
    assert_eq!(e.at("textDocument/definition", "values.bear", VALUES, "gaps.filter", 5), "\"result\":null");
    // a mistake with a function value is shown where it is
    let wrong = VALUES.replace("let grow = double", "let grow = double == double");
    e.change("values.bear", &wrong);
    let list = e.mistakes("values.bear").unwrap();
    assert!(list.contains("\"code\":\"D079\"") && list.contains("function values can't be compared"), "{list}");
    assert_eq!(e.end(), 0);
}

#[test]
fn not_ascii() {
    let mut e = Editor::start("not_ascii");
    // é is one unit for the editor and two bytes, 🙂 is two units and four bytes
    let good = "fn main() {\n    let gap = 3m\n    print(\"très vite 🙂 é {gap to m}\") // aé 🙂 gap\n}\n";
    e.open("a.bear", good);
    assert_eq!(e.mistakes("a.bear").unwrap(), "[]");
    // `gap` in the text is at 27: counted in bytes it would be at 33, in characters at 26
    assert_eq!(place(good, "{gap to m}", 1), (2, 27));
    let got = e.ask("textDocument/hover", &format!("{{\"textDocument\":{{\"uri\":\"{}\"}},\"position\":{{\"line\":2,\"character\":28}}}}", e.uri("a.bear")));
    assert!(got.contains("gap: m\\n") && got.contains("\"range\":{\"start\":{\"line\":2,\"character\":27},\"end\":{\"line\":2,\"character\":30}}"), "{got}");
    // the brace before it is nothing, and neither is the `gap` in the comment
    let got = e.ask("textDocument/hover", &format!("{{\"textDocument\":{{\"uri\":\"{}\"}},\"position\":{{\"line\":2,\"character\":26}}}}", e.uri("a.bear")));
    assert_eq!(got, "\"result\":null");
    assert_eq!(e.hover("a.bear", good, "🙂 gap", "🙂 ".len()), "\"result\":null");
    e.goes("a.bear", good, "{gap to m}", 2, "a.bear", good, "let gap", 4, "gap");
    // a mistake behind such text is underlined where the editor counts it
    let bad = good.replace("{gap to m}", "{gap to s}");
    e.change("a.bear", &bad);
    let list = e.mistakes("a.bear").unwrap();
    assert!(list.contains("\"range\":{\"start\":{\"line\":2,\"character\":27},\"end\":{\"line\":2,\"character\":35}}"), "{list}");
    // the same text with the characters written as numbers, the way some editors send them
    let numbers = quote(good).replace("🙂", "\\ud83d\\ude42").replace('è', "\\u00e8");
    e.tell("textDocument/didChange", &format!("{{\"textDocument\":{{\"uri\":\"{}\",\"version\":3}},\"contentChanges\":[{{\"text\":{numbers}}}]}}", e.uri("a.bear")));
    assert_eq!(e.mistakes("a.bear").unwrap(), "[]");
    assert!(e.hover("a.bear", good, "{gap to m}", 1).contains("gap: m\\n"));
    // a file whose name isn't ASCII, and has a space in it
    e.save("mètre 1.bear", LIMITS);
    let name = format!("{}/m%C3%A8tre%201.bear", uri(&e.dir));
    e.tell("textDocument/didOpen", &format!("{{\"textDocument\":{{\"uri\":\"{name}\",\"languageId\":\"bearhug\",\"version\":1,\"text\":{}}}}}", quote(&LIMITS.replace("gap / 2s", "gap / 2m"))));
    e.ask("bearhug/nothing", "{}");
    assert!(e.lists[&name].contains("D011"), "{:?}", e.lists);
    assert_eq!(e.end(), 0);
}

#[test]
fn garbage() {
    let mut e = Editor::start("garbage");
    let text = "fn main() {\n    let gap = 3m\n    print(\"{gap to m}\")\n}\n";
    e.open("a.bear", text);
    // lines that are no header, a body that is no JSON, a length that is no number
    e.bytes(b"hello\r\n\r\nContent-Length: 5\r\n\r\n{{{{{Content-Length: many\r\n\r\n");
    while !e.next().contains("\"error\":{\"code\":-32700") {}
    // JSON that is no message, a message with nothing in it, a method nobody knows
    e.send("[1, 2, {\"a\": null}]");
    e.send("{}");
    e.send("{\"jsonrpc\":\"2.0\",\"method\":7}");
    e.tell("bearhug/nothing", "[true, 1e3, -0.5, \"\\u00e9\\n\"]");
    assert!(e.ask("bearhug/nothing", "{}").contains("\"error\":{\"code\":-32601"));
    // questions with no file, a file that isn't open, a place outside the text
    assert_eq!(e.ask("textDocument/hover", "{}"), "\"result\":null");
    assert_eq!(e.ask("textDocument/hover", "null"), "\"result\":null");
    assert_eq!(e.ask("textDocument/definition", "{\"textDocument\":{\"uri\":\"file:///nowhere/at/all.bear\"},\"position\":{\"line\":0,\"character\":0}}"), "\"result\":null");
    assert_eq!(e.ask("textDocument/hover", "{\"textDocument\":{\"uri\":\"http://example.com/a.bear\"},\"position\":{\"line\":0,\"character\":0}}"), "\"result\":null");
    for place in ["{\"line\":99999,\"character\":99999}", "{\"line\":-3,\"character\":-1}", "{\"line\":\"one\"}", "{\"line\":1e300,\"character\":0.5}"] {
        let got = e.ask("textDocument/hover", &format!("{{\"textDocument\":{{\"uri\":\"{}\"}},\"position\":{place}}}", e.uri("a.bear")));
        assert_eq!(got, "\"result\":null", "{place}");
    }
    // behind the end of a line is the end of the line
    let got = e.ask("textDocument/hover", &format!("{{\"textDocument\":{{\"uri\":\"{}\"}},\"position\":{{\"line\":1,\"character\":99999}}}}", e.uri("a.bear")));
    assert!(got.contains("```bearhug\\nm\\n```"), "{got}");
    // changes to a file that was never opened, with no text, and a text that is not a program at all
    e.change("b.bear", "fn main() {}\n");
    e.tell("textDocument/didChange", &format!("{{\"textDocument\":{{\"uri\":\"{}\"}},\"contentChanges\":[]}}", e.uri("a.bear")));
    e.tell("textDocument/didOpen", "{\"textDocument\":{\"uri\":7}}");
    e.close("b.bear");
    assert_eq!(e.mistakes("b.bear"), None);
    e.change("a.bear", "\u{0}\u{1}}}}} \"never closed\n\t🙂 fn fn fn (((");
    assert!(e.mistakes("a.bear").unwrap().contains("\"code\""));
    e.change("a.bear", &"(".repeat(20000));
    assert!(e.mistakes("a.bear").unwrap().contains("\"code\""));
    e.change("a.bear", "");
    assert_eq!(e.mistakes("a.bear").unwrap(), "[]");
    // after all of that it still answers
    e.change("a.bear", text);
    assert_eq!(e.mistakes("a.bear").unwrap(), "[]");
    assert!(e.hover("a.bear", text, "{gap to m}", 1).contains("gap: m\\n"));
    assert_eq!(e.end(), 0);
}

#[test]
fn ends() {
    // `exit` without `shutdown` before it is an error
    let mut e = Editor::start("exit");
    e.tell("exit", "null");
    assert_eq!(e.child.wait().unwrap().code(), Some(1));
    // an editor that just goes away ends it too
    let e = Editor::start("gone");
    let Editor { mut child, to, dir, .. } = e;
    drop(to);
    assert!(child.wait().unwrap().code().is_some());
    for d in [dir, std::env::temp_dir().join(format!("bearhug-lsp-{}-exit", std::process::id()))] {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// The change behind the light bulb: what it says, and what goes where.
#[test]
fn fixes() {
    let mut e = Editor::start("fixes");
    let text = "fn main() {\n    let speed = 1m/s // aé 🙂\n    print(\"aé 🙂 {sped}\")\n    let late = 1\n}\n";
    e.open("a.bear", text);
    let ask = |e: &mut Editor, from: &str, to: &str| {
        let params = format!("{{\"textDocument\":{{\"uri\":\"{}\"}},\"range\":{{\"start\":{},\"end\":{}}},\"context\":{{\"diagnostics\":[]}}}}", e.uri("a.bear"), position(place(text, from, 0)), position(place(text, to, 0)));
        e.ask("textDocument/codeAction", &params)
    };
    let got = ask(&mut e, "sped", "sped");
    assert!(got.starts_with("\"result\":[{\"title\":\"Change `sped` to `speed`\",\"kind\":\"quickfix\",\"isPreferred\":true,\"diagnostics\":[{"), "{got}");
    let edit = format!("\"edit\":{{\"changes\":{{\"{}\":[{{{},\"newText\":\"speed\"}}]}}}}}}]", e.uri("a.bear"), range(text, "sped", 0, "sped"));
    assert!(got.ends_with(&edit), "{got}\nand not\n{edit}");
    // where nothing is wrong there is nothing to change
    assert_eq!(ask(&mut e, "fn main", "fn main"), "\"result\":[]");
    // what is only worth a look has one too, when the rest is right
    let good = text.replace("{sped}", "{speed}");
    e.change("a.bear", &good);
    let params = format!("{{\"textDocument\":{{\"uri\":\"{}\"}},\"range\":{{\"start\":{},\"end\":{}}}}}", e.uri("a.bear"), position((0, 0)), position((5, 0)));
    let got = e.ask("textDocument/codeAction", &params);
    assert!(got.contains("\"title\":\"Call it `_late`\"") && got.contains("\"isPreferred\":false") && got.contains("\"newText\":\"_\""), "{got}");
    assert_eq!(e.end(), 0);
}
