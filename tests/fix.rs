//! `bearhug fix`: what it changes, and what it leaves alone.

use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn fix(name: &str, program: &str) -> (i32, String, String) {
    // the tests run at the same time, so each call has a folder of its own
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!("bearhug-fix-{name}-{}-{}", std::process::id(), CALLS.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let at = dir.join("a.bear");
    std::fs::write(&at, program).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_bearhug")).current_dir(&dir).args(["fix", "a.bear"]).output().unwrap();
    let said = String::from_utf8_lossy(&o.stdout).replace("\r\n", "\n") + &String::from_utf8_lossy(&o.stderr);
    let now = std::fs::read_to_string(&at).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    (o.status.code().unwrap(), said, now)
}

const ROBOT: &str = "type Speed = 0m/s..=1m/s
enum Way { Left, Right }
struct Wheel { size: m }
sensor fn room() -> m? fresh 200ms
motor fn drive(v: Speed)
    when v == 0m/s || room() > 20cm
    off 0m/s
fn beep() { print(\"beep\") }
fn grow(mut xs: [int]) { xs.push(1) }
fn keep(own xs: [int]) { print(xs) }
";

/// One mistake, and the line as it is after the change.
#[test]
fn one_at_a_time() {
    for (name, body, line) in [
        ("name", "let speed = 1\nprint(sped)", "print(speed)"),
        ("function", "bep()", "beep()"),
        ("printf", "printf(\"{1}\")", "print(\"{1}\")"),
        ("true", "print(True)", "print(true)"),
        ("field", "let w = Wheel { size: 1m }\nprint(w.sise)", "print(w.size)"),
        ("made", "print(Wheel { sise: 1m })", "print(Wheel { size: 1m })"),
        ("variant", "print(Way.Lefft)", "print(Way.Left)"),
        ("equals", "var n = 1\nn == 2\nprint(n)", "n = 2"),
        ("let", "let n = 1\nn += 2\nprint(n)", "var n = 1"),
        ("call", "beep", "beep()"),
        ("mut", "var xs = [1]\ngrow(xs)", "grow(mut xs)"),
        ("copy", "let xs = [1]\nfor _ in 0..2 { keep(xs) }", "for _ in 0..2 { keep(xs.copy()) }"),
        ("len", "print([1].len())", "print([1].len)"),
        ("float", "let n = 3\nprint(n * 2cm)", "print(float(n) * 2cm)"),
        ("clamp", "let gap = room() else 0m\nif !drive(gap / 1s) { beep() }", "if !drive(Speed.clamp(gap / 1s)) { beep() }"),
    ] {
        let program = format!("{ROBOT}fn main() {{\n{body}\n}}\n");
        let (code, said, now) = fix(name, &program);
        assert!(now.lines().any(|l| l == line), "{name}: {said}\n{now}");
        assert!(code == 0 && said.ends_with("\n1 change, and no mistakes left\n"), "{name}: {said}\n{now}");
        // nothing else has moved
        assert_eq!(now.lines().filter(|l| !program.lines().any(|o| o == *l)).collect::<Vec<_>>(), [line], "{name}");
    }
}

/// One change shows the next mistake, and the line it was in is in the answer.
#[test]
fn one_after_the_other() {
    let (code, said, now) = fix("chain", &format!("{ROBOT}fn main() {{\n    let speed = 0m/s\n    speed == 3m / 2s // faster\n    if !drive(sped) {{ beep() }}\n}}\n"));
    assert_eq!(code, 0, "{said}");
    assert!(now.ends_with("    var speed = 0m/s\n    speed = 3m / 2s // faster\n    if !drive(Speed.clamp(speed)) { beep() }\n}\n"), "{now}");
    assert!(said.starts_with("a.bear:13: Write one `=`, which gives it the new value\n    speed = 3m / 2s // faster\na.bear:12: Declare it with `var speed`\n    var speed = 0m/s\n"), "{said}");
    assert!(said.ends_with("\n4 changes, and no mistakes left\n"), "{said}");
}

#[test]
fn what_it_leaves_alone() {
    // it doesn't know how far apart these are meant to be
    let wrong = "fn main() {\n    print(1m + 2s)\n}\n";
    let (code, said, now) = fix("units", wrong);
    assert_eq!((code, now.as_str()), (1, wrong), "{said}");
    assert!(said.starts_with("a.bear: 1 mistake left, and none has a change that is sure to be the one: `bearhug check a.bear`"), "{said}");
    // a name that is nothing like another
    let (code, said, now) = fix("name", "fn main() { print(zebra) }\n");
    assert_eq!((code, now.as_str()), (1, "fn main() { print(zebra) }\n"), "{said}");
    // what builds stays as it is, also what is worth a look
    let good = "fn main() {\n    let unused = 1\n    print(2)\n}\n";
    let (code, said, now) = fix("good", good);
    assert_eq!((code, now.as_str(), said.as_str()), (0, good, "a.bear: no mistakes, so nothing is changed\n"));
    // an inner variable with the same name is another one
    let (_, _, now) = fix("inner", "fn main() {\n    let n = 1\n    if n > 0 { let n = 2\n print(n) }\n    n = 3\n    print(n)\n}\n");
    assert_eq!(now, "fn main() {\n    var n = 1\n    if n > 0 { let n = 2\n print(n) }\n    n = 3\n    print(n)\n}\n");
}

/// As `fmt -` does: the program goes in and comes out, and what was done is said next to it.
#[test]
fn piped() {
    use std::io::Write;
    let mut p = Command::new(env!("CARGO_BIN_EXE_bearhug")).args(["fix", "-"]).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap();
    p.stdin.take().unwrap().write_all(b"fn main() {\n    print(True)\n}\n").unwrap();
    let o = p.wait_with_output().unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
    assert_eq!((o.status.code(), text(&o.stdout).as_str()), (Some(0), "fn main() {\n    print(true)\n}\n"));
    assert_eq!(text(&o.stderr), "line 2: Change `True` to `true`\n    print(true)\n\n1 change, and no mistakes left\n");
}
