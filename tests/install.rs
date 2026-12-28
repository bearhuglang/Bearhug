//! install.sh, with a `curl` that gives files from a folder: what it puts where,
//! and that a download that isn't the released one never gets installed.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const NAMES: [(&str, &str, &str); 4] = [("macos", "x86_64", "bearhug-macos-x86_64"), ("linux", "x86_64", "bearhug-linux-x86_64"), ("linux", "aarch64", "bearhug-linux-arm64"), ("macos", "aarch64", "bearhug-macos-arm64")];

fn sh(at: &Path, line: &str) {
    assert!(Command::new("sh").args(["-c", line]).current_dir(at).status().unwrap().success(), "{line}");
}

/// A release of the program that is being tested, and an empty home.
fn release(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("bearhug-install-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let pack = d.join("web").join(name);
    std::fs::create_dir_all(pack.join("examples")).unwrap();
    std::fs::create_dir_all(d.join("tools")).unwrap();
    std::fs::copy(env!("CARGO_BIN_EXE_bearhug"), pack.join("bearhug")).unwrap();
    std::fs::copy("examples/dock.bear", pack.join("examples/dock.bear")).unwrap();
    sh(&d.join("web"), &format!("tar czf {name}.tar.gz {name} && if command -v sha256sum >/dev/null; then sha256sum *.tar.gz; else shasum -a 256 *.tar.gz; fi > SHA256SUMS"));
    let curl = d.join("tools/curl"); // curl -fsSL URL -o FILE
    std::fs::write(&curl, format!("#!/bin/sh\ncp \"{}/$(basename \"$2\")\" \"$4\"\n", d.join("web").display())).unwrap();
    std::fs::set_permissions(&curl, std::fs::Permissions::from_mode(0o755)).unwrap();
    d
}

fn install(d: &Path) -> (bool, String) {
    let path = format!("{}:{}", d.join("tools").display(), std::env::var("PATH").unwrap());
    let r = Command::new("sh").arg("install.sh").env("PATH", path).env("HOME", d.join("home")).env_remove("BEARHUG_HOME").env_remove("BEARHUG_BIN").env_remove("BEARHUG_VERSION").output().unwrap();
    (r.status.success(), String::from_utf8_lossy(&r.stdout).into_owned() + &String::from_utf8_lossy(&r.stderr))
}

#[test]
fn from_nothing_to_a_hug() {
    let Some((_, _, name)) = NAMES.iter().find(|n| (n.0, n.1) == (std::env::consts::OS, std::env::consts::ARCH)) else { return };
    let d = release(name);
    let program = d.join("home/.local/bin/bearhug");

    // one bit of the file is different from the one that was released
    let file = d.join("web").join(format!("{name}.tar.gz"));
    let good = std::fs::read(&file).unwrap();
    let mut bad = good.clone();
    let middle = bad.len() / 2;
    bad[middle] ^= 1;
    std::fs::write(&file, bad).unwrap();
    let (ok, said) = install(&d);
    assert!(!ok && said.contains("nothing was installed") && !program.exists(), "{said}");
    std::fs::write(&file, good).unwrap();

    // the list doesn't have it
    let list = d.join("web/SHA256SUMS");
    let sums = std::fs::read_to_string(&list).unwrap();
    std::fs::write(&list, "").unwrap();
    let (ok, said) = install(&d);
    assert!(!ok && said.contains("not in the list") && !program.exists(), "{said}");

    // half of the release is missing
    std::fs::remove_file(&list).unwrap();
    let (ok, said) = install(&d);
    assert!(!ok && said.contains("Could not get") && !program.exists(), "{said}");
    std::fs::write(&list, sums).unwrap();

    // and now everything is right, twice, as for a newer release
    for _ in 0..2 {
        let (ok, said) = install(&d);
        assert!(ok && said.contains("is in ") && said.contains("is not on your path yet"), "{said}");
    }
    let r = Command::new(&program).arg("hug").arg(d.join("home/.bearhug/examples/dock.bear")).output().unwrap();
    assert!(r.status.success() && String::from_utf8_lossy(&r.stdout).contains("Hugged."));
}
