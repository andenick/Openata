//! Results: one row per plugin and test, a card per plugin, one table and one summary for all.

use crate::limits::{Limit, TESTS, Theme, short, test};
use std::fmt::Write;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    Fail,
    /// Worth knowing, no limit.
    Info,
    /// Does not apply, or could not be measured. The note says why.
    Skip,
}
impl Verdict {
    pub fn word(self) -> &'static str {
        ["pass", "FAIL", "info", "skip"][self as usize]
    }
}

#[derive(Clone, Debug)]
pub struct Row {
    pub id: String,
    pub theme: Theme,
    pub what: String,
    pub unit: String,
    pub target: String,
    pub value: Option<f32>,
    pub note: String,
    pub verdict: Verdict,
}

/// A result for a test from `limits.rs`.
pub fn row(id: &str, value: f32, note: impl Into<String>) -> Row {
    let t = test(id);
    let verdict = match t.limit {
        Limit::None => Verdict::Info,
        l if l.holds(value) => Verdict::Pass,
        _ => Verdict::Fail,
    };
    Row { id: id.into(), theme: t.theme, what: t.what.into(), unit: t.unit.into(), target: t.limit.text(t.unit), value: Some(value), note: note.into(), verdict }
}
/// The same without a verdict, where the target does not suit this kind of plugin.
pub fn info(id: &str, value: f32, note: impl Into<String>) -> Row {
    Row { verdict: Verdict::Info, ..row(id, value, note) }
}
pub fn skip(id: &str, why: impl Into<String>) -> Row {
    let t = test(id);
    Row { id: id.into(), theme: t.theme, what: t.what.into(), unit: t.unit.into(), target: t.limit.text(t.unit), value: None, note: why.into(), verdict: Verdict::Skip }
}
/// A result with its own reference: the simulation tests.
pub fn against(id: &str, what: &str, value: f32, unit: &str, limit: Limit, note: impl Into<String>) -> Row {
    let verdict = if limit == Limit::None { Verdict::Info } else if limit.holds(value) { Verdict::Pass } else { Verdict::Fail };
    Row { id: id.into(), theme: Theme::Simulation, what: what.into(), unit: unit.into(), target: limit.text(unit), value: Some(value), note: note.into(), verdict }
}
/// The first few names and how many more there are.
pub fn names<S: AsRef<str>>(v: &[S], most: usize) -> String {
    let mut s = v.iter().take(most).map(|x| x.as_ref()).collect::<Vec<_>>().join(", ");
    if v.len() > most {
        let _ = write!(s, " and {} more", v.len() - most);
    }
    s
}

/// All results of one plugin.
#[derive(Clone, Debug)]
pub struct Card {
    pub slug: String,
    pub name: String,
    pub kind: String,
    pub when: String,
    pub rows: Vec<Row>,
    /// The table of knobs and other details, ready to print.
    pub more: String,
    pub cost: String,
}

/// A to D by the number of tests that fail, or a dash if nothing was tested. Never added up over
/// the themes: a silent plugin with perfect timing is not a good plugin.
pub fn letter(rows: &[&Row]) -> &'static str {
    let judged = rows.iter().filter(|r| matches!(r.verdict, Verdict::Pass | Verdict::Fail)).count();
    let failed = rows.iter().filter(|r| r.verdict == Verdict::Fail).count();
    match (judged, failed) {
        (0, _) => "-",
        (_, 0) => "A",
        (_, 1) => "B",
        (_, 2 | 3) => "C",
        _ => "D",
    }
}

impl Card {
    pub fn letter(&self, t: Theme) -> &'static str {
        letter(&self.rows.iter().filter(|r| r.theme == t).collect::<Vec<_>>())
    }
    pub fn failed(&self) -> usize {
        self.rows.iter().filter(|r| r.verdict == Verdict::Fail).count()
    }
    pub fn text(&self) -> String {
        let mut s = String::new();
        let _ = writeln!(s, "{}  ({}, {})   measured {} UTC, code of {} UTC", self.name, self.slug, self.kind, self.when, built());
        let _ = writeln!(s, "{}", Theme::ALL.map(|t| format!("{} {}", t.name(), self.letter(t))).join("   "));
        let _ = writeln!(s, "A: no test fails, B: one, C: two or three, D: more. Letters count failed tests. They do not say that a sound is good.");
        for t in Theme::ALL {
            let _ = writeln!(s, "\n{}", t.name());
            let mut rows: Vec<&Row> = self.rows.iter().filter(|r| r.theme == t).collect();
            // Failures first; otherwise in the order they were measured.
            rows.sort_by_key(|r| [1, 0, 2, 3][r.verdict as usize]);
            if rows.is_empty() {
                let _ = writeln!(s, "  nothing measured");
            }
            for r in rows {
                let v = r.value.map_or("-".into(), |v| format!("{} {}", short(v), r.unit).trim().to_string());
                let want = if r.target == "none" { String::new() } else { format!("want {}", r.target) };
                let _ = writeln!(s, "  {}  {:<4} {:<64} {:>14}  {}", r.verdict.word(), r.id, r.what, v, want);
                if !r.note.is_empty() {
                    let _ = writeln!(s, "             {}", r.note);
                }
            }
        }
        if !self.more.is_empty() {
            let _ = writeln!(s, "\n{}", self.more.trim_end());
        }
        let _ = writeln!(s, "\n{}", self.cost);
        s
    }
}

/// `2026-12-28 03:14` in UTC.
pub fn utc(t: SystemTime) -> String {
    let s = t.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    let (days, rest) = (s.div_euclid(86_400), s.rem_euclid(86_400));
    // Days to a date, counting years from March.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + (m <= 2) as i64;
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", rest / 3600, rest % 3600 / 60)
}
/// When this program was built. A copy made with `cp -p` keeps the time.
pub fn built() -> String {
    static AT: OnceLock<String> = OnceLock::new();
    AT.get_or_init(|| std::env::current_exe().and_then(|p| p.metadata()).and_then(|m| m.modified()).map_or("unknown".into(), utc)).clone()
}

pub const HEADER: &str = "plugin,kind,theme,test,what,measured,unit,target,result,note,measured_at_utc,built_at_utc";
fn quote(s: &str) -> String {
    if s.contains([',', '"', '\n']) { format!("\"{}\"", s.replace('"', "\"\"").replace('\n', " ")) } else { s.to_string() }
}
pub fn csv(c: &Card) -> String {
    let mut s = String::new();
    for r in &c.rows {
        let cells = [
            &c.slug, &c.kind, r.theme.name(), &r.id, &r.what, &r.value.map_or(String::new(), |v| format!("{v:.4}")), &r.unit, &r.target,
            &r.verdict.word().to_lowercase(), &r.note, &c.when, &built(),
        ]
        .map(quote);
        s += &cells.join(",");
        s.push('\n');
    }
    s
}
/// The cells of one line written by [`csv`].
pub fn cells(line: &str) -> Vec<String> {
    let (mut out, mut cell, mut inside) = (vec![], String::new(), false);
    let mut it = line.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '"' if inside && it.peek() == Some(&'"') => {
                cell.push('"');
                it.next();
            }
            '"' => inside = !inside,
            ',' if !inside => out.push(std::mem::take(&mut cell)),
            _ => cell.push(c),
        }
    }
    out.push(cell);
    out
}

/// One line of the results table, read back.
#[derive(Clone, Debug)]
pub struct Line {
    pub slug: String,
    pub kind: String,
    pub theme: String,
    pub test: String,
    pub what: String,
    pub value: Option<f32>,
    pub unit: String,
    pub target: String,
    pub result: String,
    pub note: String,
    pub when: String,
    /// When the program was built, and so how old the plugin's code is.
    pub built: String,
}
pub fn read(table: &str) -> Vec<Line> {
    table
        .lines()
        .skip(1)
        .filter_map(|l| {
            let c: [String; 12] = cells(l).try_into().ok()?;
            let [slug, kind, theme, test, what, value, unit, target, result, note, when, built] = c;
            Some(Line { slug, kind, theme, test, what, value: value.parse().ok(), unit, target, result, note, when, built })
        })
        .collect()
}
/// How far a failed value lies from its limit, to put the worst first. The limit is the number in
/// the target that was missed. Decibels, steps and counts are compared as they are, each test only
/// with itself.
fn miss(l: &Line) -> f32 {
    let Some(v) = l.value else { return 0.0 };
    let n: Vec<f32> = l.target.split_whitespace().filter_map(|w| w.parse().ok()).collect();
    match n.as_slice() {
        [a, b] => (a - v).max(v - b),
        [a] => (v - a).abs(),
        _ => 0.0,
    }
}

/// The summary over all plugins, from the results table.
pub fn summary(lines: &[Line], when: &str, about: &str) -> String {
    let mut s = String::new();
    let mut slugs: Vec<(&str, &str)> = vec![];
    for l in lines {
        if !slugs.iter().any(|x| x.0 == l.slug) {
            slugs.push((&l.slug, &l.kind));
        }
    }
    slugs.sort_by_key(|x| (x.1 != "engine", x.1.to_string(), x.0.to_string()));
    let fails = |f: &dyn Fn(&&Line) -> bool| lines.iter().filter(|l| l.result == "fail").filter(f).count();
    let judged = lines.iter().filter(|l| l.result == "pass" || l.result == "fail").count();
    let _ = writeln!(s, "# Evaluation of all plugins\n\nWritten by `ct-evaluate summary` at {when}. {about}\n");
    let _ = writeln!(
        s,
        "{} plugins, {} results with a target, {} of them missed. What each number means, where its target comes from and what it cannot tell: [EVALUATION.md](../../Technical/docs/EVALUATION.md). Every result: `evaluation.csv`. One card per plugin with the table of its knobs: `cards/`.\n",
        slugs.iter().filter(|x| x.1 != "engine").count(),
        judged,
        fails(&|_| true)
    );
    let _ = writeln!(s, "These numbers can throw a sound out. They never say that a sound is good, and nobody has listened yet.\n");

    let _ = writeln!(s, "## Tests that fail most often\n\n| Test | What | Target | Failed | Worst |\n|---|---|---|---|---|");
    let mut by: Vec<(&str, usize, usize)> = vec![];
    for t in TESTS.iter().map(|t| t.id) {
        let mine = |r: &str| lines.iter().filter(|l| l.test == t && l.result == r).count();
        by.push((t, mine("fail"), mine("pass")));
    }
    by.sort_by_key(|x| std::cmp::Reverse(x.1));
    for (id, bad, good) in by.iter().filter(|x| x.1 > 0) {
        let t = test(id);
        let mut worst: Vec<&Line> = lines.iter().filter(|l| l.test == *id && l.result == "fail").collect();
        worst.sort_by(|a, b| miss(b).total_cmp(&miss(a)));
        let w: Vec<String> = worst.iter().take(4).map(|l| format!("{} {}", l.slug, l.value.map_or("-".into(), short))).collect();
        let _ = writeln!(s, "| {id} | {} | {} | {bad} of {} | {} |", t.what, t.limit.text(t.unit), bad + good, w.join(", "));
    }

    let _ = writeln!(s, "\n## Letters\n\nA: no test fails, B: one, C: two or three, D: more, -: nothing to test. There is no total on purpose.\n");
    let _ = writeln!(s, "| Plugin | Kind | {} | Failed |\n|---|---|{}---|", Theme::ALL.map(|t| t.name()).join(" | "), "---|".repeat(5));
    for (slug, kind) in &slugs {
        let letters = Theme::ALL.map(|t| {
            let n = |r: &str| lines.iter().filter(|l| l.slug == *slug && l.theme == t.name() && l.result == r).count();
            match (n("pass"), n("fail")) {
                (0, 0) => "-",
                (_, 0) => "A",
                (_, 1) => "B",
                (_, 2 | 3) => "C",
                _ => "D",
            }
        });
        let _ = writeln!(s, "| [{slug}](cards/{slug}.txt) | {kind} | {} | {} |", letters.join(" | "), fails(&|l| l.slug == *slug));
    }

    let _ = writeln!(s, "\n## Accuracy of simulation\n\n| Plugin | What | Measured | Target | Result | Reference |\n|---|---|---|---|---|---|");
    for l in lines.iter().filter(|l| l.theme == "Simulation" && l.value.is_some()) {
        let _ = writeln!(s, "| {} | {} | {} {} | {} | {} | {} |", l.slug, l.what, l.value.map_or("-".into(), short), l.unit, l.target, l.result, l.note.replace('|', "/"));
    }
    let _ = writeln!(s, "\n## Shared engine\n\nMeasured once, on a test plugin whose output is one knob.\n\n| Test | What | Measured | Target | Result | Note |\n|---|---|---|---|---|---|");
    for l in lines.iter().filter(|l| l.kind == "engine") {
        let _ = writeln!(s, "| {} | {} | {} {} | {} | {} | {} |", l.test, l.what, l.value.map_or("-".into(), short), l.unit, l.target, l.result, l.note.replace('|', "/"));
    }
    s
}
