//! The quarter-hour listening test of report 22, section 8: short sounds at equal loudness in a
//! random order, with numbers instead of names, a page to answer on, and a command that reads the
//! answers. The recordings go to a folder that is not in Git.

use crate::measure::Stereo;
use crate::stage::{Phrase, SR, Setting, Stage, words_of};
use crate::useful::backing;
use ct_core::{Family, Kind, Timed};
use ct_test::Rng;
use ct_ui::Plugin;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{fs, io};

/// Loudness everything is brought to, unless a peak would pass [`PEAK_DBTP`]: then all go lower.
const TARGET_LUFS: f32 = -20.0;
const PEAK_DBTP: f32 = -1.0;

/// What the pairs of one session ask.
#[derive(Clone, Debug, PartialEq)]
pub enum Question {
    /// The same phrase without and with pressure: which one is played by a person?
    Hand,
    /// Recordings made by `ct-evaluate render` some time ago against the plugins of today.
    Old(PathBuf),
}
pub struct Plan {
    pub seed: u64,
    pub question: Question,
    /// `slug/preset` of a sound everybody kept, for the second trap.
    pub good: Option<String>,
    pub threads: usize,
}

/// One sound of a session.
struct Sound {
    what: String,
    audio: Stereo,
}

fn lufs_and_peak(s: &Stereo) -> (f32, f32) {
    let l = ct_analysis::level_while(&s.0, &s.1, SR, &|| true).unwrap_or_default();
    (l.integrated_lufs.map_or(-120.0, |v| v as f32), l.true_peak_dbtp.map_or(-120.0, |v| v as f32))
}
fn scale(s: &mut Stereo, db: f32) {
    let g = 10f32.powf(db / 20.0);
    s.0.iter_mut().chain(&mut s.1).for_each(|v| *v *= g);
}
/// Brings all sounds to one loudness, as loud as [`TARGET_LUFS`] and the peaks of all allow.
/// Returns that loudness.
pub fn match_loudness(all: &mut [&mut Stereo]) -> f32 {
    let seen: Vec<_> = all.iter().map(|s| lufs_and_peak(s)).collect();
    let goal = seen.iter().filter(|(l, _)| *l > -70.0).map(|(l, p)| l + PEAK_DBTP - p).fold(TARGET_LUFS, f32::min);
    for (s, (l, _)) in all.iter_mut().zip(&seen) {
        if *l > -70.0 {
            scale(s, goal - l);
        }
    }
    goal
}
/// 5 ms in, 60 ms out, so that no file starts or ends with a click of its own.
fn trim(mut s: Stereo, secs: f32) -> Stereo {
    let n = (secs * SR) as usize;
    let (a, b) = ((0.001 * SR) as usize, (0.06 * SR) as usize);
    for x in [&mut s.0, &mut s.1] {
        x.resize(n, 0.0);
        for i in 0..a {
            x[i] *= i as f32 / a as f32;
        }
        for i in 0..b {
            x[n - 1 - i] *= i as f32 / b as f32;
        }
    }
    s
}

/// 16 bits with a little noise under the last bit, because every browser plays it. No names inside.
pub fn write_wav(path: &Path, s: &Stereo) -> io::Result<()> {
    let n = s.0.len().min(s.1.len());
    let bytes = (n * 4) as u32;
    let mut out = Vec::with_capacity(44 + bytes as usize);
    out.extend(b"RIFF");
    out.extend((36 + bytes).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    for v in [1u16, 2] {
        out.extend(v.to_le_bytes());
    }
    out.extend((SR as u32).to_le_bytes());
    out.extend((SR as u32 * 4).to_le_bytes());
    for v in [4u16, 16] {
        out.extend(v.to_le_bytes());
    }
    out.extend(b"data");
    out.extend(bytes.to_le_bytes());
    let mut rng = Rng(1);
    for i in 0..n {
        for x in [s.0[i], s.1[i]] {
            let v = x * 32_767.0 + rng.next_f32() - rng.next_f32();
            out.extend((v.round().clamp(-32_768.0, 32_767.0) as i16).to_le_bytes());
        }
    }
    fs::write(path, out)
}
/// Reads what [`write_wav`] wrote.
pub fn read_wav(path: &Path) -> io::Result<Stereo> {
    let b = fs::read(path)?;
    if b.len() < 44 || &b[..4] != b"RIFF" || b[22] != 2 || b[34] != 16 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, format!("{} was not written by this tool", path.display())));
    }
    let v = |c: &[u8]| i16::from_le_bytes([c[0], c[1]]) as f32 / 32_767.0;
    Ok(b[44..].chunks_exact(4).map(|c| (v(c), v(&c[2..]))).unzip())
}

/// Plays a phrase several times in a row.
fn again(p: &Phrase, times: u32, every: f32, tail: f32) -> Phrase {
    let step = (every * SR) as u32;
    let mut notes: Vec<Timed> = (0..times).flat_map(|k| p.notes.iter().map(move |t| Timed { at: t.at + k * step, note: t.note })).collect();
    notes.sort_by_key(|t| t.at);
    let end = times as f32 * every;
    Phrase { secs: end + tail, sounding: end - 0.4, notes, marks: p.marks }
}
/// The phrase that suits a preset, three times over.
fn tune(d: &ct_core::PluginDef, words: &str) -> Phrase {
    again(&Phrase::for_use(d, words), 3, 2.4, 0.8)
}
fn stages(plugins: &[&'static Plugin], threads: usize) -> Vec<Stage> {
    plugins.iter().map(|p| Stage::new(p, threads)).collect()
}
fn preset(st: &Stage, i: usize) -> (Setting, String, String) {
    let e = &st.def().library()[i];
    (Setting::of(e), words_of(e), format!("{}/{}", st.def().slug, e.name))
}
/// A name that is safe as a file name.
fn file_name(s: &str) -> String {
    s.chars().map(|c| if c.is_alphanumeric() || " -_.".contains(c) { c } else { '_' }).collect()
}

/// Writes every preset of the given plugins as one file each, `folder/slug/preset.wav`, as it
/// sounds today. The material of an "old against new" session later.
pub fn render(folder: &Path, plugins: &[&'static Plugin], threads: usize) -> io::Result<usize> {
    let mut n = 0;
    for p in plugins {
        let st = Stage::new(p, threads);
        let dir = folder.join(p.def.slug);
        fs::create_dir_all(&dir)?;
        let all: Vec<usize> = (0..p.def.library().len()).collect();
        for r in st.each(&all, |i| {
            let (s, w, _) = preset(&st, *i);
            let x = trim(st.render(&s, &tune(st.def(), &w)), 7.0);
            write_wav(&dir.join(format!("{}.wav", file_name(&p.def.library()[*i].name))), &x)
        }) {
            r?;
            n += 1;
        }
    }
    Ok(n)
}

fn shuffle<T>(v: &mut [T], rng: &mut Rng) {
    for i in (1..v.len()).rev() {
        v.swap(i, (rng.next_f32() * (i + 1) as f32) as usize % (i + 1));
    }
}
/// A copy anybody should turn down: overdriven, with a gap ten times a second.
fn broken(s: &Stereo) -> Stereo {
    let gate = |i: usize| if i % 4_800 < 500 { 0.0 } else { 1.0 };
    let one = |x: &[f32]| {
        let top = ct_test::peak(x).max(1e-6);
        x.iter().enumerate().map(|(i, v)| (v / top * 40.0).clamp(-1.0, 1.0) * gate(i)).collect()
    };
    (one(&s.0), one(&s.1))
}

/// Builds a session. Returns what to tell the person.
pub fn build(folder: &Path, plugins: &[&'static Plugin], plan: &Plan) -> io::Result<String> {
    if folder.join("sealed").exists() {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, format!("{} already holds a session. Choose another folder", folder.display())));
    }
    let mut rng = Rng(plan.seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut list: Vec<&'static Plugin> = plugins.iter().copied().filter(|p| p.def.kind != Kind::Midi && !p.def.library().is_empty()).collect();
    shuffle(&mut list, &mut rng);
    // Every plugin once before any plugin twice, instruments and effects as they come.
    let all = stages(&list[..list.len().min(26)], plan.threads);
    if all.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "no plugin with presets was given"));
    }
    let mut picked: Vec<(usize, usize)> = vec![];
    let mut order: Vec<Vec<usize>> = all.iter().map(|s| { let mut v: Vec<usize> = (0..s.def().library().len()).collect(); shuffle(&mut v, &mut rng); v }).collect();
    'full: loop {
        let before = picked.len();
        for (i, o) in order.iter_mut().enumerate() {
            if let Some(k) = o.pop() {
                picked.push((i, k));
                if picked.len() == 24 {
                    break 'full;
                }
            }
        }
        if picked.len() == before {
            break;
        }
    }
    let sound = |i: usize, k: usize, secs: f32, touch: f32| -> Sound {
        let (s, w, what) = preset(&all[i], k);
        let mut p = tune(all[i].def(), &w);
        if touch > 0.0 {
            p = p.touched(touch, 0.3 * touch);
        }
        Sound { what, audio: trim(all[i].render(&s, &p), secs) }
    };

    // Part 3: twenty sounds, six of them again, two traps.
    let new = picked.len().saturating_sub(2).clamp(1, 20);
    let warm: Vec<Sound> = picked[new..].iter().take(2).map(|(i, k)| sound(*i, *k, 8.0, 0.0)).collect();
    let warm = if warm.is_empty() { vec![sound(picked[0].0, picked[0].1, 8.0, 0.0)] } else { warm };
    let mut singles: Vec<(Sound, &str)> = picked[..new].iter().map(|(i, k)| (sound(*i, *k, 8.0, 0.0), "new")).collect();
    let trap = broken(&singles[0].0.audio);
    singles.push((Sound { what: format!("{} broken on purpose", singles[0].0.what), audio: trap }, "trap: drop"));
    if let Some(good) = &plan.good {
        let (slug, name) = good.split_once('/').unwrap_or((good, ""));
        let p = plugins.iter().find(|p| p.def.slug == slug).ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("no plugin '{slug}'")))?;
        let k = p.def.library().iter().position(|e| e.name == name).ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("{slug} has no preset '{name}'")))?;
        let st = Stage::new(p, plan.threads);
        let (s, w, what) = preset(&st, k);
        singles.push((Sound { what, audio: trim(st.render(&s, &tune(st.def(), &w)), 8.0) }, "trap: keep"));
    }

    // Part 2: pairs. One question for the whole session.
    let mut pairs: Vec<(Sound, Sound)> = vec![];
    match &plan.question {
        Question::Hand => {
            // Whatever answers to pressure: instruments, but not drums, whose pressure is a roll.
            let mut can: Vec<(usize, usize)> = vec![];
            for (i, s) in all.iter().enumerate().filter(|(_, s)| s.def().kind == Kind::Instrument && s.def().family != Family::Drum) {
                can.extend((0..s.def().library().len()).map(|k| (i, k)));
            }
            shuffle(&mut can, &mut rng);
            for (i, k) in one_of_each_first(can).into_iter().take(12) {
                let (mut a, mut b) = (sound(i, k, 7.0, 0.0), sound(i, k, 7.0, 0.8));
                a.what += " | plain";
                b.what += " | pressure";
                pairs.push((a, b));
            }
        }
        Question::Old(dir) => {
            let mut have: Vec<(usize, usize, PathBuf)> = vec![];
            for (i, s) in all.iter().enumerate() {
                for (k, e) in s.def().library().iter().enumerate() {
                    let f = dir.join(s.def().slug).join(format!("{}.wav", file_name(&e.name)));
                    if f.exists() {
                        have.push((i, k, f));
                    }
                }
            }
            shuffle(&mut have, &mut rng);
            for (i, k, f) in have {
                let old = read_wav(&f)?;
                let mut b = sound(i, k, 7.0, 0.0);
                // The same sound proves nothing.
                let gap = old.0.iter().zip(&b.audio.0).map(|(x, y)| (x - y).abs()).fold(0.0, f32::max);
                if gap < 1e-3 {
                    continue;
                }
                let a = Sound { what: format!("{} | old", b.what), audio: trim(old, 7.0) };
                b.what += " | new";
                pairs.push((a, b));
                if pairs.len() == 12 {
                    break;
                }
            }
        }
    }

    // Part 4: the same bed with one or another preset of one instrument, 6 LU below the bed.
    let bed: Stereo = {
        let b = backing();
        let n = (2.0 * SR) as usize;
        let one = |x: &[f32]| (0..(7.0 * SR) as usize).map(|i| x[i % n]).collect::<Vec<f32>>();
        (one(&b.0), one(&b.1))
    };
    let bed_lufs = lufs_and_peak(&bed).0;
    let mut songs: Vec<(Sound, Sound)> = vec![];
    let mut order: Vec<usize> = (0..all.len()).collect();
    shuffle(&mut order, &mut rng);
    for (i, s) in order.iter().map(|i| (*i, &all[*i])).filter(|(_, s)| s.def().kind == Kind::Instrument && s.def().family != Family::Drum && s.def().library().len() > 1) {
        let mut v: Vec<usize> = (0..s.def().library().len()).collect();
        shuffle(&mut v, &mut rng);
        let mix = |k: usize| {
            let mut x = sound(i, k, 7.0, 0.0);
            let l = lufs_and_peak(&x.audio).0;
            if l > -70.0 {
                scale(&mut x.audio, bed_lufs - 6.0 - l);
            }
            x.audio.0.iter_mut().zip(&bed.0).chain(x.audio.1.iter_mut().zip(&bed.1)).for_each(|(a, b)| *a += b);
            x
        };
        songs.push((mix(v[0]), mix(v[1])));
        if songs.len() == 4 {
            break;
        }
    }

    // Equal loudness for all, then the order.
    let mut warm = warm;
    let goal = {
        let mut every: Vec<&mut Stereo> = vec![];
        every.extend(warm.iter_mut().map(|s| &mut s.audio));
        every.extend(singles.iter_mut().map(|s| &mut s.0.audio));
        every.extend(pairs.iter_mut().chain(&mut songs).flat_map(|(a, b)| [&mut a.audio, &mut b.audio]));
        match_loudness(&mut every)
    };
    let mut plays: Vec<(usize, &str)> = (0..singles.len()).map(|i| (i, singles[i].1)).collect();
    shuffle(&mut plays, &mut rng);
    // The repeats come at least eight plays after the first time.
    let twice: Vec<usize> = plays.iter().filter(|p| p.1 == "new").map(|p| p.0).take(6).collect();
    for i in twice {
        let from = plays.iter().position(|p| p.0 == i).unwrap_or(0) + 8;
        let at = if from >= plays.len() { plays.len() } else { from + (rng.next_f32() * (plays.len() - from) as f32) as usize };
        plays.insert(at.min(plays.len()), (i, "again"));
    }

    let dirs = ["part 1 warm-up", "part 2 pairs", "part 3 sounds", "part 4 in a song"];
    for d in dirs.iter().chain(&["sealed"]) {
        fs::create_dir_all(folder.join(d))?;
    }
    let mut key = String::from("number,part,role,A or only,B\n");
    let mut sheet = String::from("number,answer,word\n");
    let mut page: Vec<String> = vec![];
    let mut n = 0;
    let q = |s: &str| s.replace(',', ";");
    for s in &warm {
        n += 1;
        write_wav(&folder.join(dirs[0]).join(format!("{n:02}.wav")), &s.audio)?;
        let _ = writeln!(key, "{n:02},1,warm-up,{},", q(&s.what));
        page.push(format!("{{n:\"{n:02}\",p:1,f:[\"{}/{n:02}.wav\"]}}", dirs[0]));
    }
    let both = |part: usize, list: &[(Sound, Sound)], n: &mut usize, key: &mut String, sheet: &mut String, page: &mut Vec<String>, rng: &mut Rng| -> io::Result<()> {
        for (a, b) in list {
            *n += 1;
            let (x, y) = if rng.next_f32() < 0.5 { (a, b) } else { (b, a) };
            for (side, s) in [("A", x), ("B", y)] {
                write_wav(&folder.join(dirs[part - 1]).join(format!("{n:02} {side}.wav")), &s.audio)?;
            }
            let _ = writeln!(key, "{n:02},{part},pair,{},{}", q(&x.what), q(&y.what));
            let _ = writeln!(sheet, "{n:02},,");
            page.push(format!("{{n:\"{n:02}\",p:{part},f:[\"{0}/{n:02} A.wav\",\"{0}/{n:02} B.wav\"]}}", dirs[part - 1]));
        }
        Ok(())
    };
    both(2, &pairs, &mut n, &mut key, &mut sheet, &mut page, &mut rng)?;
    for (i, role) in &plays {
        n += 1;
        write_wav(&folder.join(dirs[2]).join(format!("{n:02}.wav")), &singles[*i].0.audio)?;
        let _ = writeln!(key, "{n:02},3,{role},{},", q(&singles[*i].0.what));
        let _ = writeln!(sheet, "{n:02},,");
        page.push(format!("{{n:\"{n:02}\",p:3,f:[\"{}/{n:02}.wav\"]}}", dirs[2]));
    }
    both(4, &songs, &mut n, &mut key, &mut sheet, &mut page, &mut rng)?;
    let _ = writeln!(sheet, "remembered,,");
    let ask = if plan.question == Question::Hand { "Which one is played by a person?" } else { "Which one would you rather use?" };
    fs::write(folder.join("sealed/key.txt"), format!("seed {}, question: {ask}, loudness {goal:.1} LUFS\n{key}", plan.seed))?;
    fs::write(folder.join("answers.csv"), sheet)?;
    fs::write(folder.join("START.html"), include_str!("../listen.html").replace("/*LIST*/", &page.join(",\n")).replace("/*ASK*/", ask))?;
    let minutes = (warm.len() as f32 * 10.0 + (pairs.len() + songs.len()) as f32 * 18.0 + plays.len() as f32 * 12.0) / 60.0;
    Ok(format!(
        "{} questions, about {minutes:.0} minutes, all at {goal:.1} LUFS.\nOpen {} in a browser. It works without internet.\nAt the end save answers.csv over the one in the folder, then run: ct-evaluate score \"{}\"\nDo not open sealed/key.txt before.",
        pairs.len() + songs.len() + plays.len(),
        folder.join("START.html").display(),
        folder.display()
    ))
}

// ---------------------------------------------------------------------------------------------

/// Pairs of plugin and preset in an order that takes one of every plugin before the second of any.
pub fn one_of_each_first(list: Vec<(usize, usize)>) -> Vec<(usize, usize)> {
    let mut used: HashMap<usize, usize> = HashMap::new();
    let mut turn: Vec<(usize, (usize, usize))> = list
        .into_iter()
        .map(|x| {
            let n = used.entry(x.0).or_default();
            *n += 1;
            (*n, x)
        })
        .collect();
    turn.sort_by_key(|t| t.0);
    turn.into_iter().map(|t| t.1).collect()
}

/// Chance of `k` or more hits in `n` tries.
pub fn chance(n: usize, k: usize, p: f64) -> f64 {
    let mut sum = 0.0;
    let mut c = 1.0f64;
    for i in 0..=n {
        if i > 0 {
            c = c * (n - i + 1) as f64 / i as f64;
        }
        if i >= k {
            sum += c * p.powi(i as i32) * (1.0 - p).powi((n - i) as i32);
        }
    }
    sum
}

/// Reads the answers of a session.
pub fn score(folder: &Path) -> io::Result<String> {
    let key = fs::read_to_string(folder.join("sealed/key.txt"))?;
    let sheet = fs::read_to_string(folder.join("answers.csv"))?;
    Ok(verdicts(&key, &sheet))
}
/// The same from the two texts.
pub fn verdicts(key: &str, sheet: &str) -> String {
    let answers: HashMap<String, (String, String)> = sheet
        .lines()
        .skip(1)
        .filter_map(|l| {
            let c = crate::report::cells(l);
            let n = c.first()?.trim().trim_start_matches('0').to_string();
            Some((n, (c.get(1)?.trim().to_lowercase(), c.get(2).map_or(String::new(), |s| s.trim().to_string()))))
        })
        .collect();
    let keys: Vec<Vec<String>> = key.lines().skip(2).map(crate::report::cells).filter(|c| c.len() >= 5).collect();
    let get = |n: &str| answers.get(n.trim_start_matches('0')).filter(|a| !a.0.is_empty());
    // 1, 2, 3 or the first letter of the word.
    let single = |a: &str| match a.chars().next() {
        Some('1' | 'k') => "keep",
        Some('2' | 'm') => "maybe",
        Some('3' | 'd') => "drop",
        _ => "",
    };
    let mut s = String::new();
    let part = |p: &str| keys.iter().filter(move |c| c[1] == p).collect::<Vec<_>>();
    let sounds = part("3");
    let asked = sounds.len() + part("2").len() + part("4").len();
    let given = keys.iter().filter(|c| c[1] != "1" && get(&c[0]).is_some()).count();
    let _ = writeln!(s, "{} ({given} of {asked} questions answered)\n", key.lines().next().unwrap_or(""));

    // Can we trust today's ears?
    let heard: Vec<(&Vec<String>, &str)> = sounds.iter().filter_map(|c| Some((*c, single(&get(&c[0])?.0)))).filter(|x| !x.1.is_empty()).collect();
    let (mut same, mut pairs) = (0, 0);
    for (c, a) in heard.iter().filter(|x| x.0[2] == "again") {
        if let Some((_, first)) = heard.iter().find(|x| x.0[2] == "new" && x.0[3] == c[3]) {
            pairs += 1;
            same += (a == first) as usize;
        }
    }
    let share = |w: &str| heard.iter().filter(|x| x.1 == w).count() as f64 / heard.len().max(1) as f64;
    let luck = share("keep").powi(2) + share("maybe").powi(2) + share("drop").powi(2);
    let traps: Vec<bool> = heard.iter().filter_map(|x| match x.0[2].as_str() { "trap: drop" => Some(x.1 == "drop"), "trap: keep" => Some(x.1 != "drop"), _ => None }).collect();
    let steady = pairs > 0 && same + 1 >= pairs && pairs >= 5;
    let trusted = steady && traps.iter().all(|t| *t);
    let _ = writeln!(s, "Can today's answers be trusted? {}", if trusted { "Yes." } else { "No. Do it again on another day; this says nothing about the listener." });
    let _ = writeln!(s, "  Heard twice, same answer: {same} of {pairs} (5 of 6 wanted; somebody answering without listening, as often keep and drop as today, passes {:.0} % of the time)", 100.0 * chance(pairs, pairs.saturating_sub(1).max(1), luck));
    let _ = writeln!(s, "  Traps seen through: {} of {}\n", traps.iter().filter(|t| **t).count(), traps.len());

    for (p, title) in [("2", "Pairs"), ("4", "In a song")] {
        let mut count: Vec<(String, usize)> = vec![];
        let mut none = 0;
        let mut lines = String::new();
        for c in part(p) {
            let Some((a, _)) = get(&c[0]) else { continue };
            let won = match a.chars().next() {
                Some('1' | 'a') => &c[3],
                Some('2' | 'b') => &c[4],
                _ => {
                    none += 1;
                    continue;
                }
            };
            // The side after the bar is what the session asks about.
            let side = won.split('|').next_back().unwrap_or(won).trim().to_string();
            match count.iter_mut().find(|x| x.0 == side) {
                Some(x) => x.1 += 1,
                None => count.push((side, 1)),
            }
            let _ = writeln!(lines, "  {} preferred over {}", won, if *won == c[3] { &c[4] } else { &c[3] });
        }
        if count.is_empty() && none == 0 {
            continue;
        }
        let _ = writeln!(s, "{title}");
        if p == "2" {
            let clear: usize = count.iter().map(|x| x.1).sum();
            count.sort_by_key(|x| std::cmp::Reverse(x.1));
            let said = count.iter().map(|x| format!("{} {}", x.0, x.1)).collect::<Vec<_>>().join(", ");
            let best = count.first().map_or(0, |x| x.1);
            // Two-sided: either side could have won.
            let luck = (2.0 * chance(clear, best, 0.5)).min(1.0);
            let verdict = if clear < 10 { "too few clear answers for a verdict".into() } else if luck < 0.05 { format!("{} wins", count[0].0) } else { "no verdict: this could be chance".into() };
            let _ = writeln!(s, "  {said}, no difference {none}: {verdict} (by luck {:.0} %)", 100.0 * luck);
        } else {
            s += &lines;
        }
        s.push('\n');
    }

    let _ = writeln!(s, "Sounds");
    for want in ["drop", "maybe", "keep"] {
        for (c, a) in heard.iter().filter(|x| x.1 == want && x.0[2] == "new") {
            let twice = heard.iter().find(|x| x.0[2] == "again" && x.0[3] == c[3]).map_or(String::new(), |x| format!(", then {}", x.1));
            let word = get(&c[0]).map_or("", |a| a.1.as_str());
            let _ = writeln!(s, "  {a}{twice}: {}{}", c[3], if word.is_empty() { String::new() } else { format!(" ({word})") });
        }
    }
    let k = heard.iter().filter(|x| x.0[2] == "new" && x.1 == "keep").count();
    let _ = writeln!(s, "\n{k} of {} new sounds kept. One session is no percentage: 15 of 20 fits a true rate anywhere from 53 to 89 %.", heard.iter().filter(|x| x.0[2] == "new").count());
    if let Some((_, w)) = answers.get("remembered").filter(|a| !a.1.is_empty() || !a.0.is_empty()) {
        let _ = writeln!(s, "Remembered: {} {w}", answers["remembered"].0);
    }
    s
}
