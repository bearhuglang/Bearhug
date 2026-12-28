//! docs/mistakes.md, which `bearhug explain` prints: every mistake is in it, every
//! wrong program gives the mistake it stands under, and every right one builds.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

fn page() -> Vec<(String, String)> {
    let text = std::fs::read_to_string("docs/mistakes.md").unwrap().replace("\r\n", "\n");
    text.split("\n## ").skip(1).map(|s| (s[..4].to_string(), s.to_string())).collect()
}

/// The numbers that stand in the compiler, as `"D020"`.
fn used(dir: &Path, all: &mut BTreeSet<String>) {
    for f in std::fs::read_dir(dir).unwrap() {
        let f = f.unwrap().path();
        if f.is_dir() {
            used(&f, all);
        } else {
            let text = std::fs::read_to_string(&f).unwrap();
            for part in text.split("\"D").skip(1) {
                if part.len() > 4 && part.as_bytes()[..3].iter().all(u8::is_ascii_digit) && part.as_bytes()[3] == b'"' {
                    all.insert(format!("D{}", &part[..3]));
                }
            }
        }
    }
}

#[test]
fn every_mistake_is_there() {
    let mut all = BTreeSet::new();
    used(Path::new("src"), &mut all);
    let there: BTreeSet<String> = page().into_iter().map(|s| s.0).collect();
    assert_eq!(all, there);
}

#[test]
fn the_programs_do_what_the_page_says() {
    let dir = std::env::temp_dir().join(format!("bearhug-explain-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut tried = 0;
    for (code, text) in page() {
        for (mark, wrong) in [("*Wrong:*", true), ("*Right:*", false)] {
            let Some((_, rest)) = text.split_once(mark) else { continue };
            let program = rest.split("```\n").nth(1).unwrap();
            let at = dir.join("it.bear");
            std::fs::write(&at, program).unwrap();
            // a mistake in a recording shows when the test wants to play it
            let how = if program.contains("test \"") { "test" } else { "check" };
            let r = Command::new(env!("CARGO_BIN_EXE_bearhug")).args([how, "--json"]).arg(&at).output().unwrap();
            let said = String::from_utf8_lossy(&r.stderr).into_owned() + &String::from_utf8_lossy(&r.stdout);
            let codes: Vec<&str> = said.lines().filter_map(|l| l.strip_prefix("{\"code\":\"")).map(|l| &l[..4]).collect();
            if wrong {
                assert_eq!(codes, [code.as_str()], "the wrong program of {code}\n{program}\n{said}");
            } else {
                assert!(codes.is_empty() && r.status.success(), "the right program of {code}\n{program}\n{said}");
            }
            tried += 1;
        }
    }
    assert!(tried > 140, "only {tried} programs");
}

#[test]
fn asking() {
    let ask = |args: &[&str]| {
        let r = Command::new(env!("CARGO_BIN_EXE_bearhug")).arg("explain").args(args).output().unwrap();
        (r.status.success(), String::from_utf8_lossy(&r.stdout).into_owned() + &String::from_utf8_lossy(&r.stderr))
    };
    let (ok, said) = ask(&["D020"]);
    assert!(ok && said.starts_with("D020: Outside the limits\n\n") && said.contains("\nThis doesn't build:\n") && said.contains("\n    fn main() { turn(400deg) }\n"), "{said}");
    assert!(!said.contains("```") && said.lines().all(|l| l.chars().count() <= 80), "{said}");
    for way in ["d20", "20", "error[D020]"] {
        assert_eq!(ask(&[way]).1, said, "{way}");
    }
    let (ok, list) = ask(&[]);
    assert!(ok && list.lines().count() > 80 && list.contains("D081  The motor can say no"), "{list}");
    for no in ["D998", "arm.bear", ""] {
        assert!(!ask(&[no]).0, "{no}");
    }
}
