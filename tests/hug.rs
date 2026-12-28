// `bearhug hug`: the steps in one go, and the fingerprint of the code.

use std::path::PathBuf;
use std::process::Command;

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("bearhug-hug-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// What it printed, and what it ended with.
fn hug(file: &std::path::Path, more: &[&str]) -> (String, i32) {
    let r = Command::new(env!("CARGO_BIN_EXE_bearhug")).arg("hug").arg(file).args(more).output().unwrap();
    (String::from_utf8(r.stdout).unwrap() + &String::from_utf8(r.stderr).unwrap(), r.status.code().unwrap())
}

const LIFT: &str = r#"type Speed = -1m/s..=1m/s

sensor fn gate_closed() -> bool

motor fn lift(v: Speed)
    when v == 0m/s || gate_closed()
    off 0m/s

test "the gate" {
    given gate_closed() = true
    assert lift(1m/s)
    given gate_closed() = false
    sleep(10ms)
    assert sent(lift) == 0m/s
}
"#;

fn sha(json: &str) -> &str {
    json.split_once("\"sha256\":\"").unwrap().1.split('"').next().unwrap()
}

#[test]
fn a_good_program() {
    let d = dir("good");
    let at = d.join("lift.bear");
    std::fs::write(&at, LIFT).unwrap();
    let (out, code) = hug(&at, &[]);
    assert_eq!(code, 0, "{out}");
    for says in ["no mistakes", "1 passed", "2 runs with a broken sensor", "lift: -1m/s..=1m/s, 1 rule, off 0m/s", "Hugged."] {
        assert!(out.contains(says), "{says:?} is not in\n{out}");
    }
    let (json, code) = hug(&at, &["--json"]);
    assert_eq!(code, 0);
    assert!(json.starts_with("{\"hugged\":true,"), "{json}");
    assert!(json.contains("\"motors\":[{\"name\":\"lift\",\"range\":\"-1m/s..=1m/s\",\"rules\":1,\"off\":\"0m/s\"}]"), "{json}");
    assert_eq!(sha(&json).len(), 64);
}

#[test]
fn what_it_lets_go() {
    let d = dir("bad");
    let at = d.join("lift.bear");
    // a mistake
    std::fs::write(&at, LIFT.replace("lift(1m/s)", "lift(2m/s)")).unwrap();
    let (out, code) = hug(&at, &[]);
    assert_eq!(code, 1);
    assert!(out.contains("error[D020]") && out.contains("Let go. It doesn't build."), "{out}");
    // a test that fails
    std::fs::write(&at, LIFT.replace("== 0m/s\n}", "== 1m/s\n}")).unwrap();
    let (out, code) = hug(&at, &[]);
    assert_eq!(code, 1);
    assert!(out.contains("0 passed, 1 failed") && out.contains("Let go. A test failed."), "{out}");
    // and no test at all
    std::fs::write(&at, LIFT.split("test \"").next().unwrap()).unwrap();
    let (out, code) = hug(&at, &[]);
    assert_eq!(code, 1);
    assert!(out.contains("Let go. It has no tests"), "{out}");
    assert!(hug(&at, &["--json"]).0.starts_with("{\"hugged\":false,"));
}

#[test]
fn the_same_code_has_the_same_fingerprint() {
    let (a, b) = (dir("a"), dir("b"));
    let (one, two) = (a.join("lift.bear"), b.join("lift.bear"));
    std::fs::write(&one, LIFT).unwrap();
    // in another folder, and saved on Windows
    std::fs::write(&two, LIFT.replace('\n', "\r\n")).unwrap();
    let first = hug(&one, &["--json"]).0;
    assert_eq!(sha(&first), sha(&hug(&two, &["--json"]).0));
    // one letter is enough to change it, also in a comment
    std::fs::write(&two, format!("{LIFT}// .\n")).unwrap();
    assert_ne!(sha(&first), sha(&hug(&two, &["--json"]).0));
}

#[test]
fn a_file_that_it_uses_counts() {
    let d = dir("use");
    let at = d.join("main.bear");
    std::fs::write(d.join("lift.bear"), LIFT).unwrap();
    std::fs::write(&at, "use lift\n\ntest \"up\" {\n    given gate_closed() = true\n    assert lift(1m/s)\n}\n").unwrap();
    let first = hug(&at, &["--json"]).0;
    assert!(first.starts_with("{\"hugged\":true,"), "{first}");
    std::fs::write(d.join("lift.bear"), format!("{LIFT}// .\n")).unwrap();
    assert_ne!(sha(&first), sha(&hug(&at, &["--json"]).0));
}

/// One motor for each case of an enum.
#[test]
fn motors_of_a_group() {
    let d = dir("group");
    let at = d.join("arm.bear");
    std::fs::write(
        &at,
        "type Turn = -1rad/s..=1rad/s\nenum Joint { Pan, Tilt }\nsensor fn angle(j: Joint) -> rad? fresh 200ms\nmotor fn turn(j: Joint, v: Turn)\n    when v == 0rad/s || abs(angle(j)) < 1rad\n    off 0rad/s\n\ntest \"pan\" {\n    given angle(Joint.Pan) = 0rad\n    assert turn(Joint.Pan, 1rad/s)\n}\n",
    )
    .unwrap();
    let (out, code) = hug(&at, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("turn: -1rad/s..=1rad/s, 1 rule, off 0rad/s"), "{out}");
}

#[test]
fn a_folder() {
    let d = dir("folder");
    std::fs::create_dir_all(d.join("arm")).unwrap();
    std::fs::write(d.join("lift.bear"), LIFT).unwrap();
    std::fs::write(d.join("arm/arm.bear"), "use parts\n\ntest \"half\" { assert half(4) == 2 }\n").unwrap();
    std::fs::write(d.join("arm/parts.bear"), "fn half(n: int) -> int { n / 2 }\n").unwrap();
    let (out, code) = hug(&d, &[]);
    assert_eq!(code, 0, "{out}");
    let arm = std::path::Path::new("arm").join("arm.bear");
    for says in [format!("  hugged  {}  1 test\n", arm.display()), "  hugged  lift.bear     1 test, 2 runs with a broken sensor".into(), "Hugged 2 of 2.".into()] {
        assert!(out.contains(&says), "{says}\n{out}");
    }
    assert!(!out.contains("parts.bear"), "a part is no program of its own: {out}");

    std::fs::write(d.join("bad.bear"), "fn main() { print(2m + 4s) }\n").unwrap();
    std::fs::write(d.join("bare.bear"), "fn main() {}\n").unwrap();
    let (out, code) = hug(&d, &[]);
    assert!(code == 1 && out.contains("  let go  bad.bear      it doesn't build\n") && out.contains("bare.bear     it has no tests\n") && out.contains("Hugged 2 of 4."), "{out}");
    let (out, code) = hug(&d, &["--json"]);
    assert!(code == 1 && out.lines().count() == 4 && out.lines().all(|l| l.starts_with("{\"hugged\":")), "{out}");

    assert_eq!(hug(&d, &["hw.c"]).1, 1);
    let empty = dir("empty");
    let (out, code) = hug(&empty, &[]);
    assert!(code == 1 && out.contains("there is no program in"), "{out}");
}
