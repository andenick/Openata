//! `ct-evaluate <plugin>` measures one plugin in about a minute. `ct-evaluate` alone prints help.

use ct_evaluate::limits::{TESTS, Theme};
use ct_evaluate::listen::{self, Plan, Question};
use ct_evaluate::report::{self, Card, HEADER, Line};
use ct_evaluate::{engine, evaluate};
use ct_ui::Plugin;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, panic};

const HELP: &str = "\
Measures plugins for quality, consistency, usefulness, accuracy of simulation and of modulation.
What the numbers mean: Technical/docs/EVALUATION.md

  ct-evaluate tine drawbar      one or more plugins, about a minute each
  ct-evaluate engine            the shared engine
  ct-evaluate all               everything; with --missing only what is not in the table yet
  ct-evaluate summary           writes the summary again from the table
  ct-evaluate targets           every test with its target and source, as a Markdown table

  ct-evaluate listen [FOLDER]   a blind listening session; with --seed 5, --old FOLDER, --good tine/Name
  ct-evaluate score FOLDER      reads the answers
  ct-evaluate render FOLDER     keeps every preset as it sounds today, for --old later

  --threads 3    --thorough (several times slower)    --print (do not write the table)
  --plugins tine,wand    for listen and render    --out FOLDER    instead of Outputs/evaluation";

fn now() -> String {
    report::utc(SystemTime::now())
}

/// Writes a file in one go, so that a stop in the middle leaves the old one.
fn save(path: &Path, text: &str) {
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let part = path.with_extension("part");
    if let Err(e) = fs::write(&part, text).and_then(|()| fs::rename(&part, path)) {
        eprintln!("{}: {e}", path.display());
        std::process::exit(1);
    }
}

/// Puts the rows of one plugin into the table in place of its old ones.
fn merge(out: &Path, c: &Card) {
    let table = out.join("evaluation.csv");
    let old = fs::read_to_string(&table).unwrap_or_default();
    let mut lines: Vec<&str> = old.lines().skip(1).filter(|l| report::cells(l).first().is_none_or(|s| *s != c.slug)).collect();
    let new = report::csv(c);
    lines.extend(new.lines());
    lines.sort_by_key(|l| l.split(',').next().unwrap_or("").to_string());
    save(&table, &format!("{HEADER}\n{}\n", lines.join("\n")));
    save(&out.join("cards").join(format!("{}.txt", c.slug)), &c.text());
}
fn write_summary(out: &Path) {
    let lines: Vec<Line> = report::read(&fs::read_to_string(out.join("evaluation.csv")).unwrap_or_default());
    let span = |f: &dyn Fn(&Line) -> &String| {
        let (a, b) = (lines.iter().map(f).min(), lines.iter().map(f).max());
        match (a, b) {
            (Some(a), Some(b)) if a != b => format!("from {a} to {b} UTC"),
            (Some(a), _) => format!("at {a} UTC"),
            _ => "-".into(),
        }
    };
    let about = format!(
        "Measured {}, with the code of the plugins as it was built {}. The plugins are being changed all the time, so each row of the table carries both times.",
        span(&|l| &l.when),
        span(&|l| &l.built)
    );
    save(&out.join("SUMMARY.md"), &report::summary(&lines, &format!("{} UTC", now()), &about));
}

fn targets() {
    for theme in Theme::ALL {
        println!("\n### {}\n\n| Test | What | Target | Source |\n|---|---|---|---|", theme.name());
        for t in TESTS.iter().filter(|t| t.theme == theme) {
            println!("| {} | {} | {} | {} |", t.id, t.what, t.limit.text(t.unit), t.source);
        }
    }
}

fn plugins(list: &[&str]) -> Vec<&'static Plugin> {
    list.iter()
        .map(|s| {
            ct_registry::find(s).unwrap_or_else(|| {
                eprintln!("no plugin '{s}'. There are: {}", ct_registry::all().iter().map(|p| p.def.slug).collect::<Vec<_>>().join(" "));
                std::process::exit(2);
            })
        })
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut words, mut flags): (Vec<&str>, Vec<(&str, &str)>) = (vec![], vec![]);
    let mut it = args.iter().map(String::as_str);
    while let Some(a) = it.next() {
        match a {
            "--thorough" | "--print" | "--missing" => flags.push((a, "")),
            "--threads" | "--seed" | "--old" | "--good" | "--plugins" | "--out" => match it.next() {
                Some(v) => flags.push((a, v)),
                None => {
                    eprintln!("{a} needs a value");
                    std::process::exit(2);
                }
            },
            _ if a.starts_with('-') => {
                println!("{HELP}");
                std::process::exit((a != "--help" && a != "-h") as i32 * 2);
            }
            _ => words.push(a),
        }
    }
    let flag = |n: &str| flags.iter().find(|f| f.0 == n).map(|f| f.1);
    let threads: usize = flag("--threads").and_then(|v| v.parse().ok()).unwrap_or_else(|| std::thread::available_parallelism().map_or(2, |n| n.get()));
    // The project this was built in. A copy of the program still writes there.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(3).unwrap_or(Path::new("."));
    let out = flag("--out").map_or(root.join("Outputs/evaluation"), PathBuf::from);
    let some = || flag("--plugins").map_or(ct_registry::all().to_vec(), |v| plugins(&v.split(',').collect::<Vec<_>>()));
    let check = |r: std::io::Result<String>| match r {
        Ok(s) => println!("{s}"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    match words.first().copied() {
        None => println!("{HELP}"),
        Some("targets") => targets(),
        Some("summary") => write_summary(&out),
        Some("listen") => {
            let seed = flag("--seed").and_then(|v| v.parse().ok()).unwrap_or_else(|| SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_secs() % 100_000));
            // Outputs/audio is left out of Git.
            let to = words.get(1).map_or(root.join(format!("Outputs/audio/listen {} {seed}", &now()[..10])), PathBuf::from);
            let question = flag("--old").map_or(Question::Hand, |v| Question::Old(v.into()));
            check(listen::build(&to, &some(), &Plan { seed, question, good: flag("--good").map(str::to_string), threads }));
        }
        Some("score") => check(listen::score(Path::new(words.get(1).copied().unwrap_or(".")))),
        Some("render") => {
            let to = words.get(1).map_or(root.join(format!("Outputs/audio/render {}", &now()[..10])), PathBuf::from);
            check(listen::render(&to, &some(), threads).map(|n| format!("{n} files in {}", to.display())));
        }
        Some(first) => {
            let whole = first == "all";
            let mut list = if whole { ct_registry::all().to_vec() } else { plugins(&words.iter().copied().filter(|w| *w != "engine").collect::<Vec<_>>()) };
            let mut core = whole || words.contains(&"engine");
            if flag("--missing").is_some() {
                let have: HashSet<String> = report::read(&fs::read_to_string(out.join("evaluation.csv")).unwrap_or_default()).into_iter().map(|l| l.slug).collect();
                list.retain(|p| !have.contains(p.def.slug));
                core &= !have.contains("engine");
            }
            let write = flag("--print").is_none();
            let finish = |c: &Card, i: usize, n: usize| {
                if whole {
                    println!("{i}/{n} {}: {} missed. {}", c.slug, c.failed(), c.cost);
                } else {
                    println!("{}", c.text());
                }
                if write {
                    merge(&out, c);
                }
            };
            let n = list.len() + core as usize;
            if core {
                finish(&engine::card(&now()), 1, n);
            }
            for (i, p) in list.iter().enumerate() {
                let when = now();
                let card = panic::catch_unwind(|| evaluate(p, threads, flag("--thorough").is_some(), &when)).unwrap_or_else(|e| {
                    let why = e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                    let mut r = report::row("Q10", 1.0, format!("Stopped with an error, nothing else was measured: {why}"));
                    r.verdict = report::Verdict::Fail;
                    Card { slug: p.def.slug.into(), name: p.def.name.into(), kind: if p.def.kind == ct_core::Kind::Effect { "effect" } else { "instrument" }.into(), when: when.clone(), rows: vec![r], more: String::new(), cost: String::new() }
                });
                finish(&card, i + 1 + core as usize, n);
            }
            if write {
                write_summary(&out);
                println!("\nWritten to {}", out.display());
            }
        }
    }
}
