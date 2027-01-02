//! Reads a recording of a run, as a program built with `--record` writes it.

use std::collections::HashMap;
use std::path::Path;

pub struct Recording {
    pub path: String,
    /// What the program had from C, a line each: `sensor range_ahead() -> m?`.
    pub head: Vec<String>,
    /// Every reading of a sensor that is asked without values: how many seconds
    /// into the run it came, how old its driver called it then, and its numbers,
    /// or `None` for no reading.
    pub readings: HashMap<String, Vec<(f64, f64, Option<Vec<String>>)>>,
    /// What the run was started with: the name of a setting and its value.
    pub settings: Vec<(String, String)>,
    /// What `bearhug draw` shows: every answer of a sensor and every value of a motor, in order.
    pub steps: Vec<Step>,
    /// What the program printed, and which rule of which motor said no.
    pub said: Vec<(f64, String)>,
    pub no: Vec<(f64, String, String)>,
    pub units: HashMap<String, String>,
    pub rules: HashMap<(String, String), String>,
    /// When the clock was looked at last, and how the run ended: `end`, or `stop` and why.
    pub took: f64,
    pub end: Option<String>,
}

pub struct Step {
    pub at: f64,
    pub motor: bool,
    pub name: String,
    /// The values that a sensor was asked with.
    pub with: Vec<String>,
    pub got: Option<Vec<String>>,
}

pub const FIRST: &str = "bearhug recording 1";

pub fn read(path: &str) -> Result<Recording, String> {
    let text = std::fs::read(Path::new(path)).map_err(|e| format!("can't read the recording {path}: {e}"))?;
    let text = String::from_utf8_lossy(&text);
    let mut lines = text.lines();
    if lines.next().map(str::trim) != Some(FIRST) {
        return Err(format!("{path} is not a recording that this bearhug can read. One is made with `bearhug run file.bear hw.c --record`"));
    }
    let mut r = Recording { path: path.to_string(), head: vec![], readings: HashMap::new(), settings: vec![], steps: vec![], said: vec![], no: vec![], units: HashMap::new(), rules: HashMap::new(), took: 0.0, end: None };
    let mut maybe: HashMap<String, bool> = HashMap::new();
    let (mut now, mut ago) = (0.0, 0.0);
    for line in lines {
        let mut words = line.split_whitespace();
        match words.next() {
            Some("program" | "sensor" | "motor" | "extern") => {
                let line = line.trim_end();
                if let Some(rest) = line.strip_prefix("sensor ") {
                    maybe.insert(rest.split('(').next().unwrap_or("").to_string(), line.ends_with('?'));
                }
                r.head.push(line.to_string());
            }
            Some("setting") => {
                if let Some((name, value)) = line.strip_prefix("setting ").and_then(|l| l.split_once(' ')) {
                    r.settings.push((name.to_string(), value.trim_end_matches(['\r', '\n']).to_string()));
                }
            }
            Some("unit") => {
                if let (Some(name), Some(unit)) = (words.next(), words.next()) {
                    r.units.insert(name.to_string(), unit.to_string());
                }
            }
            Some("rule") => {
                if let (Some(name), Some(k)) = (words.next(), words.next()) {
                    r.rules.insert((name.to_string(), k.to_string()), words.collect::<Vec<_>>().join(" "));
                }
            }
            Some("said") => r.said.push((now, line.strip_prefix("said ").unwrap_or("").to_string())),
            Some("no") => {
                if let (Some(name), Some(k)) = (words.next(), words.next()) {
                    r.no.push((now, name.to_string(), k.to_string()));
                }
            }
            Some("end" | "stop") if r.end.is_none() => r.end = Some(line.trim().to_string()),
            Some("m") => {
                if let Some(name) = words.next() {
                    r.steps.push(Step { at: now, motor: true, name: name.to_string(), with: vec![], got: Some(words.map(str::to_string).collect()) });
                }
            }
            Some("t") => now = words.next().and_then(|w| w.parse::<i64>().ok()).unwrap_or(0) as f64 * 1e-9,
            Some("age") => ago = words.next().and_then(|w| w.parse::<f64>().ok()).filter(|a| *a > 0.0).unwrap_or(0.0),
            Some("s") => {
                let old = std::mem::take(&mut ago);
                let Some(name) = words.next() else { continue };
                let with: Vec<String> = words.by_ref().take_while(|w| *w != "=").map(str::to_string).collect();
                let mut rest: Vec<String> = words.map(str::to_string).collect();
                let reading = match maybe.get(name) {
                    Some(true) if rest.first().map(String::as_str) == Some("1") => Some(rest.split_off(1)),
                    Some(true) => None,
                    _ => Some(rest),
                };
                r.steps.push(Step { at: now, motor: false, name: name.to_string(), with: with.clone(), got: reading.clone() });
                if !with.is_empty() {
                    continue; // one that is asked with values
                }
                r.readings.entry(name.to_string()).or_default().push((now, old, reading));
            }
            _ => {}
        }
        r.took = r.took.max(now);
    }
    Ok(r)
}

/// A function from C that the recording has in one way and the program in
/// another. Then the numbers would mean something else.
pub fn clash<'a>(then: &'a [String], now: &'a [String]) -> Option<(&'a str, &'a str)> {
    let name = |l: &str| l.split('(').next().unwrap_or("").to_string();
    then.iter().find_map(|t| now.iter().find(|n| name(n) == name(t) && n.as_str() != t.as_str()).map(|n| (t.as_str(), n.as_str())))
}
