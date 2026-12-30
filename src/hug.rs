//! `bearhug hug file.bear`: everything that can be asked about a program
//! without its robot, in one go. It looks for mistakes, runs the tests, runs
//! them again with every sensor broken, lists the motors, and takes a
//! fingerprint of the code that all of this was said about.
//!
//! Each step is `bearhug` started again with the command a person would type,
//! so nothing here can say something else than those commands do.
//!
//! With a folder it does this for every program in it.
//!
//! `--save` writes a record of a hug, and `bearhug verify` does the hug again and
//! says if the record is true. It never takes the record's word for anything:
//! whoever has a text editor can write one.

use crate::{fail, load, parser, Sources};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::{exit, Command, Output};

/// What came out of the steps.
struct Hug {
    mistakes: Option<String>,
    /// What builds and looks odd.
    odd: usize,
    passed: usize,
    failed: usize,
    /// What the tests printed, for when one of them failed.
    tests: String,
    /// Runs with a broken sensor, and how many of them to look at. Or why
    /// there were none.
    faults: Result<(usize, usize), String>,
    /// The rules that no test made stop their motor, each with its place.
    untried: Vec<String>,
    /// Name, range, number of rules and `off` value of each motor.
    motors: Vec<[String; 4]>,
    print: String,
}

impl Hug {
    /// A program without a mistake whose tests pass. One without tests was
    /// never tried, so it isn't.
    fn good(&self) -> bool {
        self.mistakes.is_none() && self.failed == 0 && self.passed > 0
    }
}

fn me(args: &[&str]) -> Output {
    let own = std::env::current_exe().unwrap_or_else(|e| fail(&format!("can't find bearhug itself: {e}")));
    Command::new(own).args(args).output().unwrap_or_else(|e| fail(&format!("can't start bearhug again: {e}")))
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// The numbers in a line such as `4 passed, 0 failed`.
fn numbers(line: &str) -> Vec<usize> {
    line.split(|c: char| !c.is_ascii_digit()).filter_map(|w| w.parse().ok()).collect()
}

/// The value of `"key":"..."` from here on, in the JSON that `safety` writes.
fn field(json: &str, key: &str) -> Option<String> {
    let rest = json.split_once(&format!("\"{key}\":\""))?.1;
    let mut out = String::new();
    let mut it = rest.chars();
    while let Some(ch) = it.next() {
        match ch {
            '"' => return Some(out),
            '\\' => out.extend(it.next()),
            _ => out.push(ch),
        }
    }
    None
}

fn motors(json: &str) -> Vec<[String; 4]> {
    let Some((all, _)) = json.split_once("],\"sensors\":[") else { return vec![] };
    all.split("\"range\":")
        .zip(all.split("\"range\":").skip(1))
        .map(|(before, after)| {
            // the last name before a range is the motor's own
            let name = before.rsplit_once("{\"name\":\"").and_then(|(_, n)| n.split('"').next()).unwrap_or_default();
            let own = after.split("{\"name\":\"").next().unwrap_or(after);
            let range = field(&format!("\"range\":{own}"), "range").unwrap_or_default();
            [name.to_string(), range, own.matches("\"text\":").count().to_string(), field(own, "off").unwrap_or_default()]
        })
        .collect()
}

/// The fingerprint: SHA-256 over every file of the program, in the order they
/// are read, and then the C files. Each one goes in as its name, a zero, its
/// length, a zero and its text, with the line ends of Unix. So the same code
/// has the same fingerprint in any folder and on any computer.
fn fingerprint(file: &str, linked: &[String]) -> String {
    let mut src = Sources::default();
    let mut program = crate::ast::Program::default();
    let _ = load(Path::new(file), &mut src, &mut parser::Units::default(), &mut program, &mut HashSet::new());
    let mut all: Vec<u8> = vec![];
    let mut add = |name: &str, body: &[u8]| {
        let name = Path::new(name).file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned());
        all.extend(name.as_bytes());
        all.push(0);
        all.extend(body.len().to_string().as_bytes());
        all.push(0);
        all.extend(body);
    };
    for (name, body) in &src.files {
        add(name, body.replace("\r\n", "\n").as_bytes());
    }
    for l in linked {
        match std::fs::read(l) {
            Ok(b) => add(l, String::from_utf8(b.clone()).map_or(b, |t| t.replace("\r\n", "\n").into_bytes()).as_slice()),
            Err(e) => fail(&format!("can't read {l}: {e}")),
        }
    }
    sha256(&all)
}

pub fn main(args: &[String]) -> ! {
    let has = |f: &str| args.iter().any(|a| a == f);
    let (json, save) = (has("--json"), has("--save"));
    if let Some(a) = args.iter().find(|a| a.starts_with('-') && !["--json", "--save"].contains(&a.as_str())) {
        fail(&format!("`bearhug hug` doesn't know {a}. It takes a program, the C files its tests need, `--json` and `--save`"));
    }
    let files: Vec<String> = args.iter().filter(|a| !a.starts_with('-')).cloned().collect();
    let [file, linked @ ..] = files.as_slice() else {
        fail("`bearhug hug` needs a file or a folder: `bearhug hug file.bear`");
    };
    if cfg!(target_family = "wasm") {
        fail("`bearhug hug` starts bearhug again for each step, and as WebAssembly it can't");
    }
    if Path::new(file).is_dir() {
        if let Some(l) = linked.first() {
            fail(&format!("`bearhug hug` takes a folder alone, and {l} came after it"));
        }
        if save {
            fail("`--save` goes with one program, and this is a folder");
        }
        folder(Path::new(file), json);
    }
    let hug = look(file, linked);
    if json {
        println!("{}", hug.json(file));
    } else {
        print!("{}", hug.page(file));
    }
    if save && hug.good() {
        let at = Path::new(file).with_extension("hug");
        std::fs::write(&at, hug.record(file, linked)).unwrap_or_else(|e| fail(&format!("can't write {}: {e}", at.display())));
        let at = at.display();
        eprintln!("\nsaved {at}. `bearhug verify {at}` does it all again, on any computer that has the code");
    } else if save {
        eprintln!("\nthere is no record of this one, because it was let go");
    }
    exit(if hug.good() { 0 } else { 1 })
}

fn name(path: &str) -> String {
    Path::new(path).file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned())
}

/// A value of a record: the text between the quotes, or a number as it stands.
fn value(record: &str, key: &str) -> Option<String> {
    let rest = record.split_once(&format!("\"{key}\":"))?.1.trim_start();
    match rest.strip_prefix('"') {
        Some(_) => field(&format!("\"{key}\":{rest}"), key),
        None => Some(rest.split([',', '\n', '}']).next()?.trim().to_string()),
    }
}

/// `bearhug verify dock.hug`: is this the code of the record, and is it hugged
/// here too?
pub fn verify(args: &[String]) -> ! {
    if let Some(a) = args.iter().find(|a| a.starts_with('-')) {
        fail(&format!("`bearhug verify` doesn't know {a}. It takes a record, and the program if that isn't next to it"));
    }
    let [record, given @ ..] = args else {
        fail("`bearhug verify` needs a record: `bearhug verify file.hug`. `bearhug hug file.bear --save` makes one");
    };
    if cfg!(target_family = "wasm") {
        fail("`bearhug verify` starts bearhug again for each step, and as WebAssembly it can't");
    }
    let said = std::fs::read_to_string(record).unwrap_or_else(|e| fail(&format!("can't read {record}: {e}")));
    let get = |key: &str| value(&said, key).unwrap_or_else(|| fail(&format!("{record} is no record of a hug: it has no `{key}`")));
    if get("hug") != "1" {
        fail(&format!("{record} is a record of another kind than this bearhug knows. A newer one may read it"));
    }
    let print = get("sha256");
    if print.len() != 64 || !print.bytes().all(|b| b.is_ascii_hexdigit()) {
        fail(&format!("{record} is no record of a hug: `{print}` is no fingerprint"));
    }
    // the names in a record are names only, so they are looked for next to it
    let here = |n: &str| Path::new(record).with_file_name(name(n)).display().to_string();
    let files: Vec<String> = match given {
        [] => {
            let with = said.split_once("\"with\":").and_then(|(_, r)| Some(r.split_once('[')?.1.split_once(']')?.0)).unwrap_or("");
            let more = with.split('"').skip(1).step_by(2).map(here);
            std::iter::once(here(&get("program"))).chain(more).collect()
        }
        _ => given.to_vec(),
    };
    let (file, linked) = (&files[0], &files[1..]);
    if !Path::new(file).is_file() {
        fail(&format!("{file} isn't there. `bearhug verify {record} path/to/{}` says where it is", name(file)));
    }
    println!("{record}\n");
    let now = fingerprint(file, linked);
    if now != print {
        println!("  record   {print}\n  here     {now}\n\nʕ°ᴥ°ʔ  Not the same code. Something in {} or in a file it uses is different.", name(file));
        exit(1)
    }
    let hug = look(file, linked);
    if !hug.good() {
        print!("{}", hug.page(file));
        println!("\nIt is the code of the record, but it isn't hugged here.");
        exit(1)
    }
    let (runs, marked) = hug.faults.clone().unwrap_or((0, 0));
    let mine = [("passed", hug.passed), ("broken_sensor_runs", runs), ("to_look_at", marked), ("untried_rules", hug.untried.len())];
    let other: Vec<String> = mine.iter().filter(|(k, n)| get(k) != n.to_string()).map(|(k, n)| format!("  {k}: {} in the record, {n} here", get(k))).collect();
    let by = get("bearhug");
    println!("  code     the same, {}...\n  tests    {} passed\n  faults   {runs} runs with a broken sensor, {marked} to look at", &print[..16], hug.passed);
    if by == env!("CARGO_PKG_VERSION") && !other.is_empty() {
        println!("\n{}\n\nʕ°ᴥ°ʔ  The code is hugged, but the record says something else about it.", other.join("\n"));
        exit(1)
    }
    if !other.is_empty() {
        println!("\nThe record was made by bearhug {by}, and this one counts differently:\n{}", other.join("\n"));
    }
    println!("\nʕ-ᴥ-ʔ  Still hugged.");
    exit(0)
}

/// The programs in a folder and the folders in it, by name. A file with neither
/// `main` nor a test is a part of another one, and is looked at with that.
fn programs(at: &Path, all: &mut Vec<PathBuf>) {
    let dir = std::fs::read_dir(at).unwrap_or_else(|e| fail(&format!("can't read the folder {}: {e}", at.display())));
    let mut here: Vec<_> = dir.flatten().map(|f| (f.path(), f.file_type().is_ok_and(|t| t.is_dir()))).collect();
    here.sort();
    for (path, is_dir) in here {
        if is_dir {
            programs(&path, all);
        } else if path.extension().is_some_and(|e| e == "bear") {
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            if text.lines().any(|l| l.starts_with("fn main(") || l.starts_with("test \"")) {
                all.push(path);
            }
        }
    }
}

/// `bearhug hug .`: a line for every program, and one verdict.
fn folder(at: &Path, json: bool) -> ! {
    let mut all = vec![];
    programs(at, &mut all);
    if all.is_empty() {
        fail(&format!("there is no program in {}: no .bear file with `fn main()` or a test", at.display()));
    }
    let names: Vec<String> = all.iter().map(|p| p.strip_prefix(at).unwrap_or(p).display().to_string()).collect();
    let wide = names.iter().map(|n| n.chars().count()).max().unwrap_or(0);
    let mut good = 0;
    if !json {
        println!("{}\n", at.display());
    }
    for (path, name) in all.iter().zip(&names) {
        let file = path.display().to_string();
        let hug = look(&file, &[]);
        good += usize::from(hug.good());
        if json {
            println!("{}", hug.json(&file));
        } else {
            println!("  {}  {name:wide$}  {}", if hug.good() { "hugged" } else { "let go" }, hug.line());
        }
    }
    if !json {
        let (face, rest) = if good == all.len() { ("ʕ-ᴥ-ʔ", "") } else { ("ʕ°ᴥ°ʔ", " `bearhug hug` with the name of one says more.") };
        println!("\n{face}  Hugged {good} of {}.{rest}", all.len());
    }
    exit(i32::from(good < all.len()))
}

fn look(file: &str, linked: &[String]) -> Hug {
    let mut hug = Hug { mistakes: None, odd: 0, passed: 0, failed: 0, tests: String::new(), faults: Err("not tried".into()), untried: vec![], motors: vec![], print: String::new() };
    let check = me(&["check", file]);
    if !check.status.success() {
        hug.mistakes = Some(text(&check.stderr));
        return hug;
    }
    hug.odd = text(&check.stdout).lines().filter(|l| l.starts_with("look: ")).count();
    hug.print = fingerprint(file, linked);
    hug.motors = motors(&text(&me(&["safety", file, "--json"]).stdout));
    let mut with = vec!["test", file];
    with.extend(linked.iter().map(String::as_str));
    let test = me(&with);
    hug.tests = text(&test.stdout) + &text(&test.stderr);
    match hug.tests.lines().rev().find(|l| l.contains(" passed, ") && l.ends_with(" failed")).map(numbers).as_deref() {
        Some([p, f]) => (hug.passed, hug.failed) = (*p, *f),
        // they didn't get as far as counting
        _ if !test.status.success() => hug.failed = 1,
        _ => {}
    }
    if hug.passed == 0 || hug.failed > 0 {
        return hug;
    }
    if let Some((_, list)) = hug.tests.split_once("no test made these rules stop their motor:\n") {
        hug.untried = list.lines().map_while(|l| l.strip_prefix("  ")).map(str::to_string).collect();
    }
    let faults = me(&["test", file, "--faults"]);
    let said = text(&faults.stdout);
    hug.faults = match said.lines().rev().find(|l| l.ends_with(" to look at")).map(numbers).as_deref() {
        Some([0, _]) => Err("nothing to break: no test turns a motor on with a sensor".into()),
        Some([runs, marked]) => Ok((*runs, *marked)),
        _ => Err("not tried: these tests need the C code".into()),
    };
    hug
}

impl Hug {
    /// All of it in a few words, for a list.
    fn line(&self) -> String {
        if self.mistakes.is_some() {
            return "it doesn't build".into();
        }
        let tests = |n: usize| format!("{n} test{}", if n == 1 { "" } else { "s" });
        match (self.passed, self.failed, &self.faults) {
            (0, 0, _) => "it has no tests".into(),
            (_, f, _) if f > 0 => format!("{} failed", tests(f)),
            (p, _, Ok((runs, 0))) => format!("{}, {runs} runs with a broken sensor", tests(p)),
            (p, _, Ok((runs, n))) => format!("{}, {runs} runs with a broken sensor, {n} to look at", tests(p)),
            (p, _, Err(_)) => tests(p),
        }
    }

    fn page(&self, file: &str) -> String {
        if let Some(m) = &self.mistakes {
            return format!("{}\n\nʕ°ᴥ°ʔ  Let go. It doesn't build.\n", m.trim_end());
        }
        let odd = match self.odd {
            0 => String::new(),
            n => format!("{}: `bearhug check {file}`", crate::look::count(n)),
        };
        let mut out = format!("{file}\n\n  code     no mistakes{odd}\n");
        if self.failed > 0 {
            out = format!("{}\n\n{out}", self.tests.trim_end());
        }
        out += &match (self.passed, self.failed) {
            (0, 0) => "  tests    none\n".to_string(),
            (p, 0) => format!("  tests    {p} passed\n"),
            (p, f) => format!("  tests    {p} passed, {f} failed\n"),
        };
        if self.good() {
            out += &match &self.faults {
                Ok((runs, 0)) => format!("  faults   {runs} runs with a broken sensor, none to look at\n"),
                Ok((runs, n)) => format!("  faults   {runs} runs with a broken sensor, {n} to look at: `bearhug test {file} --faults`\n"),
                Err(why) => format!("  faults   {why}\n"),
            };
        }
        for (i, rule) in self.untried.iter().enumerate() {
            let it = if self.untried.len() == 1 { "a rule that no test has tried" } else { "rules that no test has tried" };
            out += &if i == 0 { format!("  rules    {it}:\n") } else { String::new() };
            out += &format!("             {rule}\n");
        }
        for (i, [name, range, rules, off]) in self.motors.iter().enumerate() {
            let s = if rules == "1" { "" } else { "s" };
            out += &format!("  {}   {name}: {range}, {rules} rule{s}, off {off}\n", if i == 0 { "motors" } else { "      " });
        }
        out += &format!("  sha256   {}\n\n", self.print);
        out + match (self.good(), self.failed) {
            (true, _) => "ʕ-ᴥ-ʔ  Hugged.\n",
            (_, 0) => "ʕ°ᴥ°ʔ  Let go. It has no tests, so nobody knows what it does.\n",
            _ => "ʕ°ᴥ°ʔ  Let go. A test failed.\n",
        }
    }

    /// What `--save` writes. The names have no folders, which say more about a
    /// computer than about the code.
    fn record(&self, file: &str, linked: &[String]) -> String {
        let (runs, marked) = self.faults.clone().unwrap_or((0, 0));
        let with: Vec<String> = linked.iter().map(|l| q(&name(l))).collect();
        format!(
            "{{\n  \"hug\": 1,\n  \"program\": {},\n  \"with\": [{}],\n  \"sha256\": {},\n  \"bearhug\": {},\n  \"passed\": {},\n  \"broken_sensor_runs\": {runs},\n  \"to_look_at\": {marked},\n  \"untried_rules\": {}\n}}\n",
            q(&name(file)),
            with.join(", "),
            q(&self.print),
            q(env!("CARGO_PKG_VERSION")),
            self.passed,
            self.untried.len(),
        )
    }

    fn json(&self, file: &str) -> String {
        let motors: Vec<String> = self.motors.iter().map(|[n, r, k, o]| format!("{{\"name\":{},\"range\":{},\"rules\":{k},\"off\":{}}}", q(n), q(r), q(o))).collect();
        let faults = match &self.faults {
            Ok((runs, n)) => format!("{{\"runs\":{runs},\"to_look_at\":{n}}}"),
            Err(_) => "null".into(),
        };
        format!(
            "{{\"hugged\":{},\"file\":{},\"bearhug\":{},\"mistakes\":{},\"passed\":{},\"failed\":{},\"faults\":{faults},\"untried\":[{}],\"motors\":[{}],\"sha256\":{}}}",
            self.good(),
            q(file),
            q(env!("CARGO_PKG_VERSION")),
            self.mistakes.as_deref().map_or("null".into(), |m| q(m.trim_end())),
            self.passed,
            self.failed,
            self.untried.iter().map(|u| q(u)).collect::<Vec<_>>().join(","),
            motors.join(","),
            if self.print.is_empty() { "null".into() } else { q(&self.print) },
        )
    }
}

/// A text as JSON writes it.
fn q(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            '\n' => out += "\\n",
            c if (c as u32) < 32 => out += &format!("\\u{:04x}", c as u32),
            c => out.push(c),
        }
    }
    out + "\""
}

/// SHA-256, as FIPS 180-4 writes it down.
fn sha256(data: &[u8]) -> String {
    // the first 32 bits behind the point of the roots of the first primes
    let primes: Vec<u64> = (2u64..).filter(|n| (2..*n).take_while(|d| d * d <= *n).all(|d| n % d != 0)).take(64).collect();
    // the largest r with r^k <= p * 2^(32k), and of that the low 32 bits
    let root = |p: u64, k: u32| {
        let most = (p as u128) << (32 * k);
        let mut r = 0u128;
        for bit in (0..37).rev() {
            let t = r | 1 << bit;
            if t.pow(k) <= most {
                r = t;
            }
        }
        r as u32
    };
    let k: Vec<u32> = primes.iter().map(|p| root(*p, 3)).collect();
    let mut h: Vec<u32> = primes[..8].iter().map(|p| root(*p, 2)).collect();
    let mut m = data.to_vec();
    m.push(0x80);
    while m.len() % 64 != 56 {
        m.push(0);
    }
    m.extend((data.len() as u64 * 8).to_be_bytes());
    for block in m.chunks(64) {
        let mut w: Vec<u32> = block.chunks(4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]])).collect();
        for i in 16..64 {
            let (a, b) = (w[i - 15], w[i - 2]);
            let s0 = a.rotate_right(7) ^ a.rotate_right(18) ^ (a >> 3);
            let s1 = b.rotate_right(17) ^ b.rotate_right(19) ^ (b >> 10);
            w.push(w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1));
        }
        let mut v = h.clone();
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(k[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            v.rotate_right(1);
            v[4] = v[4].wrapping_add(t1);
            v[0] = t1.wrapping_add(s0).wrapping_add(maj);
        }
        for (a, b) in h.iter_mut().zip(v) {
            *a = a.wrapping_add(b);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_fingerprints() {
        assert_eq!(sha256(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(sha256(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
    }
}
