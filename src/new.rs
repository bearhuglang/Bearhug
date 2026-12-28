//! `bearhug new rover`: a folder with a robot that works already. It is
//! examples/rover.bear and its C side, under the name that was asked for.

use crate::fail;
use std::path::Path;

const PROGRAM: &str = include_str!("../examples/rover.bear");
const BODY: &str = include_str!("../examples/rover.c");

/// The two lines about where the program comes from are only true in examples/.
fn yours(text: &str, name: &str) -> String {
    text.replace("\r\n", "\n")
        .replace("//\n// `bearhug new` starts a robot of your own from this one.\n", "")
        .replace("rover.", &format!("{name}."))
}

pub fn main(args: &[String]) {
    let [dir] = args else {
        fail("`bearhug new` takes one name, such as `bearhug new rover`");
    };
    let path = Path::new(dir);
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    // it is the name of two files, and is typed in every command after this
    let fits = name.starts_with(|c: char| c.is_ascii_alphabetic()) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if !fits {
        fail(&format!("`{dir}` can't be the name: use letters, digits, `-` and `_`, with a letter first"));
    }
    if path.exists() {
        fail(&format!("`{dir}` is there already, and nothing in it was changed"));
    }
    std::fs::create_dir_all(path).unwrap_or_else(|e| fail(&format!("can't make the folder {dir}: {e}")));
    for (end, text) in [("bear", PROGRAM), ("c", BODY)] {
        let file = path.join(format!("{name}.{end}"));
        std::fs::write(&file, yours(text, name)).unwrap_or_else(|e| fail(&format!("can't write {}: {e}", file.display())));
    }
    println!(
        "{dir} is ready

  {name}.bear   the robot: its limits, its rules, what it does, and tests
  {name}.c      its body, made of numbers until you have a real one

try it
  cd {dir}
  bearhug hug {name}.bear
  bearhug run {name}.bear {name}.c

`bearhug guide` has the whole language on one page"
    );
}
