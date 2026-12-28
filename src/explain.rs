//! `bearhug explain D020`: what a mistake means, with a program that has it and
//! one that doesn't. The texts are docs/mistakes.md, which a test checks
//! against the compiler.

use crate::fail;

const PAGE: &str = include_str!("../docs/mistakes.md");

/// `D020`, its title and what is under it.
fn sections() -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
    PAGE.split("\n## ").skip(1).filter_map(|s| {
        let (head, body) = s.split_once('\n')?;
        let (code, title) = head.split_once(": ")?;
        Some((code, title, body.trim()))
    })
}

/// `d20`, `20` and `error[D020]` are all D020.
fn code(asked: &str) -> Option<String> {
    let digits: String = asked.chars().filter(char::is_ascii_digit).collect();
    let rest = asked.to_ascii_lowercase().replace("error", "");
    let known = rest.chars().all(|c| c.is_ascii_digit() || "d[]:".contains(c));
    let n: u32 = digits.parse().ok().filter(|_| known)?;
    Some(format!("D{n:03}"))
}

/// The page as it is read in a terminal: programs are set in, and nothing is
/// marked with stars.
fn plain(body: &str) -> String {
    let mut out = String::new();
    let (mut program, mut last) = (false, "");
    for line in body.lines() {
        match line {
            "```" => program = !program,
            // one empty line is enough where a fence was between two
            "" if last.is_empty() && !program => continue,
            "*Wrong:*" => out += "This doesn't build:\n",
            "*Right:*" => out += "This does:\n",
            _ if program && !line.is_empty() => out += &format!("    {line}\n"),
            _ => out += &format!("{line}\n"),
        }
        // behind a program the empty line stays
        last = if line == "```" && program { "" } else { line };
    }
    out
}

/// Breaks a text that is one long line in the page.
fn wrap(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let mut wide = 0;
        if line.starts_with("    ") {
            out += line;
        } else {
            for word in line.split(' ') {
                let n = word.chars().count();
                if wide > 0 && wide + 1 + n > 80 {
                    out.push('\n');
                    wide = 0;
                } else if wide > 0 {
                    out.push(' ');
                    wide += 1;
                }
                out += word;
                wide += n;
            }
        }
        out.push('\n');
    }
    out
}

pub fn main(args: &[String]) {
    match args {
        [] => {
            for (code, title, _) in sections() {
                println!("{code}  {title}");
            }
            println!("\n`bearhug explain D020` says more about one of them");
        }
        [asked] => {
            let found = code(asked).and_then(|c| sections().find(|s| s.0 == c));
            let Some((code, title, body)) = found else {
                fail(&format!("there is no mistake `{asked}`. `bearhug explain` lists them all"));
            };
            print!("{code}: {title}\n\n{}", wrap(&plain(body)));
        }
        _ => fail("`bearhug explain` takes one number, such as `bearhug explain D020`"),
    }
}
