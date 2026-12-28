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

#[test]
fn a_rule_that_no_test_tried() {
    let d = dir("untried");
    let at = d.join("lift.bear");
    std::fs::write(&at, LIFT).unwrap();
    assert!(!hug(&at, &[]).0.contains("no test has tried"));
    // the same tests, and a rule that nothing in them comes near
    std::fs::write(&at, LIFT.replace("    off 0m/s", "    when v <= 0.9m/s || gate_closed() || !gate_closed()\n    off 0m/s")).unwrap();
    let (out, code) = hug(&at, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("  rules    a rule that no test has tried:\n             lift.bear:7  when v <= 0.9m/s || "), "{out}");
    assert!(hug(&at, &["--json"]).0.contains("\"untried\":[\"lift.bear:7  when v <= 0.9m/s"));
}

#[test]
fn a_record_that_somebody_else_can_check() {
    let verify = |args: &[&std::path::Path]| {
        let r = Command::new(env!("CARGO_BIN_EXE_bearhug")).arg("verify").args(args).output().unwrap();
        (String::from_utf8(r.stdout).unwrap() + &String::from_utf8(r.stderr).unwrap(), r.status.code().unwrap())
    };
    let (a, b) = (dir("mine"), dir("theirs"));
    let at = a.join("lift.bear");
    std::fs::write(&at, LIFT).unwrap();
    let (out, code) = hug(&at, &["--save"]);
    assert!(code == 0 && out.contains("saved "), "{out}");
    let record = std::fs::read_to_string(a.join("lift.hug")).unwrap();
    assert!(!record.contains(a.to_str().unwrap()), "no folder of this computer is in it: {record}");

    // on another computer, saved with the line ends of Windows
    let (there, theirs) = (b.join("lift.hug"), b.join("lift.bear"));
    std::fs::write(&there, record.replace('\n', "\r\n")).unwrap();
    std::fs::write(&theirs, LIFT.replace('\n', "\r\n")).unwrap();
    let (out, code) = verify(&[&there]);
    assert!(code == 0 && out.contains("Still hugged."), "{out}");
    // the program is somewhere else
    let away = b.join("away");
    std::fs::create_dir_all(&away).unwrap();
    std::fs::rename(&theirs, away.join("lift.bear")).unwrap();
    let (out, code) = verify(&[&there]);
    assert!(code == 1 && out.contains("isn't there"), "{out}");
    assert_eq!(verify(&[&there, &away.join("lift.bear")]).1, 0);
    // a name in a record can't lead out of its folder
    std::fs::write(&there, record.replace("\"lift.bear\"", "\"../mine/lift.bear\"")).unwrap();
    assert!(verify(&[&there]).0.contains("isn't there"));

    // another program under the same name, here one with a looser rule
    std::fs::write(&theirs, LIFT.replace("when v == 0m/s || gate_closed()", "when v == 0m/s || gate_closed() || v < 0.5m/s")).unwrap();
    std::fs::write(&there, &record).unwrap();
    let (out, code) = verify(&[&there]);
    assert!(code == 1 && out.contains("Not the same code."), "{out}");
    // the right code, and a record that somebody made better
    std::fs::write(&theirs, LIFT).unwrap();
    std::fs::write(&there, record.replace("\"passed\": 1", "\"passed\": 12")).unwrap();
    let (out, code) = verify(&[&there]);
    assert!(code == 1 && out.contains("passed: 12 in the record, 1 here"), "{out}");
    // an older bearhug may have counted in another way, and that is no lie
    std::fs::write(&there, record.replace("\"passed\": 1", "\"passed\": 12").replace(env!("CARGO_PKG_VERSION"), "0.0.9")).unwrap();
    let (out, code) = verify(&[&there]);
    assert!(code == 0 && out.contains("made by bearhug 0.0.9"), "{out}");
    // the fingerprint fits, and the tests don't pass
    let fails = LIFT.replace("== 0m/s\n}", "== 1m/s\n}");
    std::fs::write(&theirs, &fails).unwrap();
    let print = sha(&hug(&theirs, &["--json"]).0).to_string();
    std::fs::write(&there, record.replace(sha(&hug(&at, &["--json"]).0), &print)).unwrap();
    let (out, code) = verify(&[&there]);
    assert!(code == 1 && out.contains("it isn't hugged here"), "{out}");
    // and none of it is saved for a program that was let go
    let (out, code) = hug(&theirs, &["--save"]);
    assert!(code == 1 && out.contains("no record of this one"), "{out}");

    for no in ["", "{}", "hello", "{\"hug\": 2, \"program\": \"lift.bear\"}", "{\"hug\": 1, \"program\": \"lift.bear\", \"sha256\": \"abc\"}"] {
        std::fs::write(&there, no).unwrap();
        let (out, code) = verify(&[&there]);
        assert!(code == 1 && out.contains(" record of ") && !out.contains("hugged"), "{no}: {out}");
    }
    assert_eq!(hug(&a, &["--save"]).1, 1);
}
