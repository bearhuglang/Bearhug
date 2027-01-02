//! What builds and looks odd: `check` says it, and nothing else changes.
use std::process::Command;

const ROBOT: &str = "type Speed = -1m/s..=1m/s
sensor fn room() -> m? fresh 200ms
motor fn drive(v: Speed)
    when v <= 0m/s || room() > 20cm
    off 0m/s
";

fn check(name: &str, program: &str) -> (bool, String) {
    let dir = std::env::temp_dir().join(format!("bearhug-look-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join(format!("{name}.bear"));
    std::fs::write(&f, format!("{ROBOT}{program}")).unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_bearhug")).arg("check").arg(&f).output().unwrap();
    (o.status.success(), String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr))
}

#[test]
fn says_it() {
    let use_it = "    if !drive(-0.1m/s) { print(\"no\") }\n";
    for (name, program, says) in [
        ("value", format!("fn main() {{\n    let left = room() // left\n{use_it}}}\n"), "nobody uses `left`"),
        ("function", format!("fn helper() {{ print(\"x\") }}\nfn main() {{\n{use_it}}}\n"), "nobody calls `helper`"),
        ("itself", format!("fn main() {{\n    var a = 1\n    a = a\n    print(a)\n{use_it}}}\n"), "`a` gets the value that it has already"),
        ("sides", format!("fn main() {{\n    let a = 1m\n    print(a == a)\n{use_it}}}\n"), "both sides of `==` are `a`"),
        ("twice", format!("fn main() {{\n    let a = 1\n    if a > 0 {{ print(1) }} else if  a > 0 {{ print(2) }}\n{use_it}}}\n"), "line 8 asks the same"),
        ("ways", format!("fn main() {{\n    let a = 1\n    if a > 0 {{ print(1) }} else {{ print(1) }}\n{use_it}}}\n"), "it does the same whether"),
        ("late", format!("fn main() {{\n    within 10ms {{\n        every 20ms {{ if room() == none {{ break }} }}\n    }} else {{ }}\n{use_it}}}\n"), "the 10ms around this loop are over"),
        ("exact", format!("fn main() {{\n    let gap = room() else {{ return }}\n    if gap == 30cm {{ print(1) }}\n{use_it}}}\n"), "`gap` is measured, so it is almost never exactly 30cm"),
        ("turned", format!("fn main() {{\n    if let gap = room() {{ if -2m != gap {{ print(1) }} }}\n{use_it}}}\n"), "`gap` is measured, so it is almost always something else than -2m"),
        ("test", "test \"nothing\" { given room() = 1m }\n".to_string(), "this test has no `assert`"),
    ] {
        let (good, said) = check(name, &program);
        assert!(good, "{name}: {said}");
        assert!(said.contains(says), "{name}: {said}");
        assert!(said.ends_with("no mistakes, 1 to look at\n"), "{name}: {said}");
    }
}

#[test]
fn keeps_quiet() {
    let (good, said) = check(
        "quiet",
        "fn near() -> bool { (room() else 0m) < 1m }
fn holds(x: bool) { assert x }
fn main() {
    let _left = room()
    let name = \"bear\"
    print(\"{name}\")
    var n = 0
    n = n + 1
    if near() { print(n) } else if near() { print(n + 1) }
    print(near() == near())
    if !drive(-0.1m/s) { print(\"no\") }
    // zero can be exact, one reading can be the same as the last, and a number that is counted is exact
    let gap = room() else 0m
    if gap == 0m || gap == (room() else 1m) { print(1) }
    var half = gap
    half = 2m
    if half == 2m { print(1) }
}
test \"by way of another\" {
    given room() = 2m
    assert (room() else 0m) == 2m
    holds(!near())
}
",
    );
    assert!(good && said == "no mistakes\n", "{said}");
}

/// A library has no `main`, and what nobody calls in it is what it's for.
#[test]
fn a_library_offers() {
    let (good, said) = check("library", "fn go() -> bool { drive(-0.1m/s) }\n");
    assert!(good && said == "no mistakes\n", "{said}");
}
