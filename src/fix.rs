//! `bearhug fix`: makes the changes that are known to put a mistake right, in
//! the file it is given, and says what it did. What needs thinking about it
//! leaves alone.

use crate::{diag::Change, fail, lsp};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::exit;

pub fn main(args: &[String]) -> ! {
    let [file] = args else { fail("`bearhug fix` takes one file, `bearhug fix file.bear`, or `-` for a program on stdin") };
    // with `-` the program comes out again on stdout, and what was done to it on stderr
    let piped = file == "-";
    let say = |s: String| if piped { eprintln!("{s}") } else { println!("{s}") };
    let path = Path::new(if piped { "stdin.bear" } else { file });
    let read = if piped { std::io::read_to_string(std::io::stdin()) } else { std::fs::read_to_string(path) };
    let mut text = read.unwrap_or_else(|e| fail(&format!("can't read {file}: {e}")));
    let name = if piped { "line " } else { &format!("{file}:") };
    let was = text.clone();
    let mut before = HashSet::new();
    let mut done = 0;
    // One at a time, because each can show the next one. A text that was there
    // before would go round and round.
    let left = loop {
        let now: HashMap<PathBuf, String> = HashMap::from([(lsp::key(path), text.clone())]);
        let (src, mistakes) = lsp::mistakes(path, &now).unwrap_or_else(|e| fail(&e));
        // a file that this one uses belongs to other programs, too
        let edit = mistakes.iter().filter_map(|d| src.edit(d)).find(|e| e.parts.iter().all(|p| p.span.file == 0));
        let Some(edit) = edit.filter(|_| before.insert(text.clone())) else { break mistakes.len() };
        let mut parts: Vec<&Change> = edit.parts.iter().collect();
        parts.sort_by_key(|p| std::cmp::Reverse(p.span.lo));
        for p in &parts {
            text.replace_range(p.span.lo as usize..p.span.hi as usize, &p.new);
        }
        let at = parts.last().map_or(0, |p| p.span.lo as usize);
        let line = text[..at].matches('\n').count();
        say(format!("{name}{}: {}\n    {}", line + 1, edit.says, text.lines().nth(line).unwrap_or("").trim()));
        done += 1;
    };
    if piped {
        print!("{text}");
    } else if text != was {
        std::fs::write(path, &text).unwrap_or_else(|e| fail(&format!("can't write {file}: {e}")));
    }
    let many = |n: usize, what: &str| format!("{n} {what}{}", if n == 1 { "" } else { "s" });
    // where to go on, which a program on stdin has no name for
    let (on, at) = if piped { (String::new(), String::new()) } else { (format!(": `bearhug check {file}`"), format!("{file}: ")) };
    say(match (done, left) {
        (0, 0) => format!("{at}no mistakes, so nothing is changed"),
        (0, n) => format!("{at}{} left, and none has a change that is sure to be the one{on}", many(n, "mistake")),
        (k, 0) => format!("\n{}, and no mistakes left", many(k, "change")),
        (k, n) => format!("\n{}, and {} left that you have to look at{on}", many(k, "change"), many(n, "mistake")),
    });
    exit((left > 0) as i32)
}
