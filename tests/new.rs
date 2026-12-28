//! `bearhug new`: what it makes is hugged and runs, and it never writes over
//! something.

use std::path::Path;
use std::process::Command;

fn bearhug(at: &Path, args: &[&str]) -> (bool, String) {
    let r = Command::new(env!("CARGO_BIN_EXE_bearhug")).args(args).current_dir(at).output().unwrap();
    (r.status.success(), String::from_utf8_lossy(&r.stdout).into_owned() + &String::from_utf8_lossy(&r.stderr))
}

#[test]
fn a_robot_that_works() {
    let d = std::env::temp_dir().join(format!("bearhug-new-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let (ok, said) = bearhug(&d, &["new", "my-bot"]);
    assert!(ok && said.contains("bearhug run my-bot.bear my-bot.c"), "{said}");
    let at = d.join("my-bot");
    let program = std::fs::read_to_string(at.join("my-bot.bear")).unwrap();
    assert!(program.contains("bearhug hug my-bot.bear") && !program.contains("rover") && !program.contains("bearhug new"), "{program}");
    let (ok, said) = bearhug(&at, &["hug", "my-bot.bear"]);
    assert!(ok && said.contains("Hugged."), "{said}");
    let (ok, said) = bearhug(&at, &["run", "my-bot.bear", "my-bot.c"]);
    assert!(ok && said.contains("stopped at the wall"), "{said}");

    // a second time, over what somebody may have changed
    std::fs::write(at.join("my-bot.bear"), "mine").unwrap();
    let (ok, said) = bearhug(&d, &["new", "my-bot"]);
    assert!(!ok && said.contains("is there already"), "{said}");
    assert_eq!(std::fs::read_to_string(at.join("my-bot.bear")).unwrap(), "mine");

    for no in [&["new"][..], &["new", "a", "b"], &["new", "my bot"], &["new", "2bots"], &["new", ".."], &["new", ""], &["new", "--help"]] {
        assert!(!bearhug(&d, no).0, "{no:?}");
    }
    assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
}
