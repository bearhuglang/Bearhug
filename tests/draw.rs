//! `bearhug draw`: what a robot does in its tests and in a recorded run, as a
//! chart in letters and as SVG.

use std::path::{Path, PathBuf};
use std::process::Command;

fn room(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("bearhug-draw-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(c: &mut Command) -> (i32, String, String) {
    let o = c.output().unwrap();
    let s = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
    (o.status.code().unwrap_or(-1), s(&o.stdout), s(&o.stderr))
}

fn bearhug(dir: &Path, args: &[&str]) -> (i32, String, String) {
    run(Command::new(env!("CARGO_BIN_EXE_bearhug")).current_dir(dir).args(args))
}

const CART: &str = r#"type Speed = -1m/s..=1m/s
enum Side { Left, Right }

sensor fn room() -> m? fresh 200ms
sensor fn door() -> bool
sensor fn wheel(n: int) -> float
sensor fn arm(side: Side) -> rad
motor fn drive(v: Speed)
    when v <= 0m/s || room() > 20cm
    off 0m/s
motor fn lamp(on: bool)
    when true
    off false

test "to the wall" {
    given room() = 1m changing by -sent(drive)
    assert drive(0.5m/s)
    print("off <we> go")
    within 2s {
        every 10ms { if !drive(0.5m/s) { break } }
    } else {}
    assert sent(drive) == 0m/s
}

test "nothing seen" {
    given room() = 1m
    given door() = false
    given wheel(3) = 2.5
    given arm(Side.Right) = 1rad
    print("{wheel(3)} {arm(Side.Right)}")
    assert lamp(true) && !door()
    assert drive(0.5m/s)
    given room() = none
    sleep(500ms)
    given door() = true
    assert door()
    assert lamp(false)
    sleep(500ms)
}

test "it goes wrong" {
    given room() = 1m
    sleep(1s)
    assert (room() else 0m) == 2m
}

test "numbers" { assert 1 + 1 == 2 }
"#;

#[test]
fn in_letters() {
    let dir = room("letters");
    std::fs::write(dir.join("cart.bear"), CART).unwrap();
    let (code, out, err) = bearhug(&dir, &["draw", "cart.bear"]);
    // one of them fails, so this does
    assert_eq!((code, err.as_str()), (1, ""), "{out}");
    let all: Vec<&str> = out.split("\n\n").collect();
    assert_eq!(all.len(), 4, "{out}");

    // it comes closer at a steady speed until the rule stops it
    assert!(all[0].starts_with("to the wall: passed, 1.6"), "{out}");
    let line = |test: usize, name: &str| all[test].lines().find(|l| l.trim_start().starts_with(name)).unwrap_or_else(|| panic!("no {name} in\n{out}")).to_string();
    assert!(line(0, "room").contains("  ███▇▇▇") && line(0, "room").ends_with("▁▁  0.2 to 1 m"), "{out}");
    assert!(line(0, "drive").contains("  ██████████████████████████████████████████████") && line(0, "drive").ends_with("▁  0 to 0.5 m/s"), "{out}");
    assert!(all[0].contains("0 s  \"off <we> go\"\n"), "{out}");
    assert!(all[0].ends_with("    1.6 s  drive stopped by: when v <= 0m/s || room() > 20cm"), "{out}");

    // a `bool`, a sensor asked with a value, and one that goes quiet
    assert!(all[1].starts_with("nothing seen: passed, 1 s"), "{out}");
    assert!(line(1, "door").contains("  ························████████████████████████"), "{out}");
    assert!(line(1, "lamp").contains("  ████████████████████████························"), "{out}");
    assert!(line(1, "wheel(3)").ends_with("  2.5") && line(1, "arm(Right)").ends_with("  1 rad"), "{out}");
    let room = line(1, "room");
    assert!(room.contains("▅?") && !room.contains("?▅") && room.ends_with("?  1 m"), "{out}");

    assert!(all[2].starts_with("it goes wrong: failed, 1 s") && all[2].contains("cart.bear:44: assert (room() else 0m) == 2m, left: 1 m, right: 2 m"), "{out}");
    assert_eq!(all[3], "numbers: passed, no time went by\n  nothing to draw\n", "{out}");
}

/// An SVG is XML: every tag is closed, and nothing in a text opens one.
fn is_xml(svg: &str) {
    let mut open: Vec<&str> = vec![];
    for part in svg.split('<').skip(1) {
        let (tag, text) = part.split_once('>').unwrap_or_else(|| panic!("a tag is not closed: {part}"));
        assert!(!text.contains('>'), "{text}");
        for (i, _) in text.match_indices('&') {
            assert!(["&amp;", "&lt;", "&gt;", "&quot;"].iter().any(|e| text[i..].starts_with(e)), "{text}");
        }
        assert_eq!(tag.matches('"').count() % 2, 0, "{tag}");
        assert!(!tag.contains("NaN") && !tag.contains("inf"), "{tag}");
        if let Some(name) = tag.strip_prefix('/') {
            assert_eq!(open.pop(), Some(name), "{svg}");
        } else if !tag.ends_with('/') {
            open.push(tag.split_whitespace().next().unwrap());
        }
    }
    assert!(open.is_empty() && svg.starts_with("<svg ") && svg.ends_with("</svg>\n"));
}

#[test]
fn as_svg() {
    let dir = room("svg");
    std::fs::write(dir.join("cart.bear"), CART).unwrap();
    let (code, svg, err) = bearhug(&dir, &["draw", "cart.bear", "--svg"]);
    assert_eq!((code, err.as_str()), (1, ""));
    is_xml(&svg);
    for says in ["to the wall", "“off &lt;we&gt; go”", "0.2 to 1 m", "drive stopped by: when v &lt;= 0m/s || room() &gt; 20cm", "no reading", ">1 rad<", ">arm(Right)<", "failed"] {
        assert!(svg.contains(says), "{says} is not in\n{svg}");
    }
    // a test without a robot in it has no picture
    assert!(!svg.contains("numbers"), "{svg}");
    // the one for a phone has the same in it, in half the width
    let (_, narrow, _) = bearhug(&dir, &["draw", "cart.bear", "--svg", "--narrow"]);
    is_xml(&narrow);
    assert!(svg.contains("viewBox=\"0 0 1200 ") && narrow.contains("viewBox=\"0 0 600 ") && narrow.contains(">arm(Right)<"), "{narrow}");
    let (code, out, _) = bearhug(&dir, &["draw", "cart.bear", "-o", "cart.svg"]);
    assert_eq!((code, out.as_str()), (1, "the picture is in cart.svg\n"));
    assert_eq!(std::fs::read_to_string(dir.join("cart.svg")).unwrap(), svg);
}

/// What the program prints and which rules stop a motor is in a recording, with
/// the units, and the run is played again as if these lines weren't there.
#[test]
fn a_recorded_run() {
    let dir = room("run");
    std::fs::write(
        dir.join("go.bear"),
        r#"type Speed = 0m/s..=1m/s
sensor fn room() -> m? fresh 200ms
sensor fn door() -> bool
sensor fn place() -> point in Base? fresh 200ms
frame Base
motor fn drive(v: Speed)
    when v == 0m/s || (room() else 0m) > 20cm
    off 0m/s
fn main() {
    print("off we go")
    print("LONG{door()}{place()}")
    var n = 0
    every 5ms {
        n += 1
        if !drive(0.5m/s) { break }
    }
    print("stopped")
}
"#
        .replace("LONG", &"long ".repeat(300)),
    )
    .unwrap();
    std::fs::write(
        dir.join("go.c"),
        "#include <stdbool.h>\nstatic double left = 1;\nbool room(double *m) { *m = left; return true; }\nbool door(void) { return true; }\nbool place(double p[3]) { p[0] = 1; p[1] = 2; p[2] = 3; return true; }\nvoid drive(double v) { left -= v * 0.05; }\n",
    )
    .unwrap();
    for _ in 0..5 {
        let (code, out, err) = run(Command::new(env!("CARGO_BIN_EXE_bearhug")).current_dir(&dir).env("BEARHUG_RECORD", "go.rec").args(["run", "go.bear", "go.c", "--record"]));
        // the machine stood still for a tenth of a second: once more
        if err.contains("stuck") {
            continue;
        }
        assert_eq!(code, 0, "{out}{err}");
        assert!(out.ends_with("stopped\n"), "{out}");
        break;
    }
    let (code, out, err) = bearhug(&dir, &["replay", "go.bear", "go.rec"]);
    assert!(code == 0 && err.contains("It ended as it did then: the program came to its end"), "{out}{err}");
    let (code, out, err) = bearhug(&dir, &["draw", "go.rec"]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert!(out.starts_with("go.bear: came to its end, "), "{out}");
    for says in ["\"off we go\"\n", "  drive stopped by: when v == 0m/s || (room() else 0m) > 20cm\n", "\"stopped\"\n", " to 1 m\n", "  0 to 0.5 m/s\n", "  always true\n", "|"] {
        assert!(out.contains(says), "{says:?} is not in\n{out}");
    }
    let (code, svg, _) = bearhug(&dir, &["draw", "go.rec", "--svg"]);
    assert_eq!(code, 0);
    is_xml(&svg);

    // one from before these lines were written still has its numbers
    let old: String = std::fs::read_to_string(dir.join("go.rec")).unwrap().lines().filter(|l| !["unit ", "cases ", "rule ", "said ", "no "].iter().any(|k| l.starts_with(k))).map(|l| format!("{l}\n")).collect();
    std::fs::write(dir.join("old.rec"), old.replace("\nend\n", "\nstop signal 3\n")).unwrap();
    let (code, out, _) = bearhug(&dir, &["draw", "old.rec"]);
    assert!(code == 0 && out.starts_with("go.bear: stopped from outside, ") && out.contains("  0 to 0.5\n"), "{out}");
}

#[test]
fn what_it_says_no_to() {
    let dir = room("no");
    std::fs::write(dir.join("plain.bear"), "test \"adds\" { assert 1 + 1 == 2 }\n").unwrap();
    std::fs::write(dir.join("none.bear"), "fn main() {}\n").unwrap();
    std::fs::write(dir.join("c.bear"), "extern fn twice(x: int) -> int\ntest \"c\" { assert twice(1) == 2 }\n").unwrap();
    for (args, says) in [
        (&["draw", "plain.bear", "--svg"][..], "there is nothing to draw"),
        (&["draw", "c.bear"], "c.bear can't be drawn, because its tests need a built program: `twice` is an `extern fn`, which is C code"),
        (&["draw", "plain.bear", "--faults"], "`--faults` goes with `bearhug test`"),
        (&["draw", "plain.bear", "--json"], "`--json` doesn't go with `bearhug draw`"),
        (&["test", "plain.bear", "--svg"], "`--svg` goes with `bearhug draw`"),
        (&["draw", "run.rec"], "can't read the recording run.rec"),
    ] {
        let (code, out, err) = bearhug(&dir, args);
        assert!(code != 0 && err.contains(says), "{args:?}: {out}{err}");
    }
    let (code, out, _) = bearhug(&dir, &["draw", "none.bear"]);
    assert_eq!((code, out.as_str()), (0, "none.bear has no tests\n"));
}
