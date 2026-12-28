//! What reads `bearhug` may stop reading, as `head` does. Then it ends without a
//! word, and without a panic.
#![cfg(unix)]

use std::io::Read;
use std::process::{Command, Stdio};

#[test]
fn a_reader_that_leaves() {
    for args in [&["guide"][..], &["explain"], &["emit", "examples/tank.bear"]] {
        let mut p = Command::new(env!("CARGO_BIN_EXE_bearhug")).args(args).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        let mut few = [0; 10];
        p.stdout.take().unwrap().read_exact(&mut few).unwrap(); // and closed again
        let mut said = String::new();
        p.stderr.take().unwrap().read_to_string(&mut said).unwrap();
        let code = p.wait().unwrap().code();
        // the last lines may have been on their way already
        assert!(said.is_empty() && matches!(code, Some(0 | 141)), "{args:?}: {code:?} {said}");
    }
}
