use crate::*;
use ct_dsp::pitch::FreqShifter;
use ct_dsp::shape::{OversamplePhase, Oversampler};
use ct_dsp::spectral::SpectrumAnalyzer;
use ct_ui::egui::Color32;
use ct_ui::{Align2, Hero, Rect, Source, pos2};
use ct_dsp::Complex;
use std::cell::RefCell;

thread_local! {
    static ANALYSER: RefCell<Option<(f32, SpectrumAnalyzer)>> = const { RefCell::new(None) };
}

/// The clearest partials of the input, as (Hz, 0..1 strength). Eight at most.
fn partials(h: &Hero) -> Vec<(f32, f32)> {
    let sr = h.sr();
    let (a, b) = (h.samples(Source::In, false, 8192), h.samples(Source::In, true, 8192));
    let mut found: Vec<(f32, f32)> = vec![];
    if a.iter().chain(&b).any(|x| x.abs() > 2e-3) {
        ANALYSER.with_borrow_mut(|slot| {
            if slot.as_ref().is_none_or(|s| s.0 != sr) {
                let mut a = SpectrumAnalyzer::new();
                a.prepare(sr, 8192);
                *slot = Some((sr, a));
            }
            let Some((_, an)) = slot else { return };
            a.iter().zip(&b).for_each(|(a, b)| an.push(0.5 * (a + b)));
            an.update(200.0);
            let db = an.levels_db();
            let tilt = |k: usize| db[k] + 3.0 * (an.bin_hz(k).max(20.0) / 500.0).log2();
            for k in 3..db.len() - 3 {
                let hz = an.bin_hz(k);
                if hz < 14_000.0 && db[k] > -84.0 && (1..=3).all(|d| db[k] >= db[k - d] && db[k] > db[k + d]) && db[k] - 0.5 * (db[k - 3] + db[k + 3]) > 7.0 {
                    found.push((hz, tilt(k)));
                }
            }
        });
    }
    let top = found.iter().fold(-200.0f32, |m, f| m.max(f.1));
    found.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut keep: Vec<(f32, f32)> = vec![];
    for (hz, db) in found {
        if keep.len() < 8 && db > top - 45.0 && keep.iter().all(|k| (k.0 / hz).log2().abs() > 0.12) {
            keep.push((hz, 1.0 + (db - top) / 60.0));
        }
    }
    if keep.len() < 3 {
        // Nothing to go by: show what would happen to a note with harmonics.
        return [1.0, 2.0, 3.0, 4.0, 6.0, 9.0, 14.0, 22.0].iter().map(|n| (110.0 * n, 1.0 / (1.0 + 0.04 * n))).collect();
    }
    keep
}

/// Phase and gain of the shifter's in-phase and quadrature paths across the ruler, measured once
/// from the real filters.
struct Paths {
    sr: f32,
    i: Vec<Complex<f32>>,
    q: Vec<Complex<f32>>,
}
/// The paths turn slowly along the ruler, so they are measured at few points; the comb is fine.
const COARSE: usize = 211;
const FINE: usize = 8 * (COARSE - 1) + 1;
fn ruler_hz(k: f32) -> f32 {
    20.0 * 1000f32.powf(k / (COARSE - 1) as f32)
}
impl Paths {
    fn measure(sr: f32) -> Self {
        // One path at a time, through the same oversampler as the sound.
        let run = |second: bool| {
            let (mut f, mut os) = (FreqShifter::new(), Oversampler::new());
            f.prepare(2.0 * sr);
            os.prepare(sr, 2, OversamplePhase::LowLatency);
            let late = os.latency();
            let one = move |n: usize| {
                os.tick(if n == 0 { 1.0 } else { 0.0 }, |v| {
                    let (i, q) = f.quadrature(v);
                    if second { q } else { i }
                })
            };
            ((0..8192).map(one).collect::<Vec<f32>>(), late)
        };
        let ((a, late), (b, _)) = (run(false), run(true));
        let (mut i, mut q) = (vec![], vec![]);
        for k in 0..COARSE {
            let turn = Complex::from_polar(1.0f64, -std::f64::consts::TAU * (ruler_hz(k as f32) / sr) as f64);
            let (mut z, mut p, mut r) = (turn.powi(-(late as i32)), Complex::new(0.0, 0.0), Complex::new(0.0, 0.0));
            for (x, y) in a.iter().zip(&b) {
                p += z * *x as f64;
                r += z * *y as f64;
                z *= turn;
            }
            i.push(Complex::new(p.re as f32, p.im as f32));
            q.push(Complex::new(r.re as f32, r.im as f32));
        }
        Self { sr, i, q }
    }
}
thread_local! {
    static PATHS: RefCell<Option<Paths>> = const { RefCell::new(None) };
}
/// Response in dB at this instant, for shifts slow enough to be seen as a moving comb.
/// `turn` is the carrier's position, `ms` the loop time.
pub fn response(sr: f32, turn: f32, fb: f32, ms: f32, tone: f32, mix: f32) -> Vec<(f32, f32)> {
    PATHS.with_borrow_mut(|p| {
        if p.as_ref().is_none_or(|p| p.sr != sr) {
            *p = Some(Paths::measure(sr));
        }
        let Some(p) = p else { return vec![] };
        let (gd, gw) = crate::dsp::gains(mix);
        let (sin, cos) = (std::f32::consts::TAU * turn).sin_cos();
        let raw: Vec<(f32, f32)> = (0..FINE)
            .map(|n| {
                let (k, t) = ((n / 8).min(COARSE - 2), n as f32 / 8.0 - (n / 8).min(COARSE - 2) as f32);
                let hz = ruler_hz(n as f32 / 8.0);
                let (i, q) = (p.i[k] * (1.0 - t) + p.i[k + 1] * t, p.q[k] * (1.0 - t) + p.q[k + 1] * t);
                let plain = i * cos - q * sin;
                let warp = |f: f32| (std::f32::consts::PI * (f / sr).min(0.49)).tan();
                let filter = match tone {
                    t if t < 0.0 => Complex::new(1.0, warp(hz) / warp(20_000.0 * 0.02f32.powf(-t))).inv(),
                    t if t > 0.0 => Complex::new(1.0, -warp(20.0 * 150f32.powf(t)) / warp(hz)).inv(),
                    _ => Complex::new(1.0, 0.0),
                };
                let round = Complex::from_polar(fb, -std::f32::consts::TAU * hz * ms * 1e-3) * filter * Complex::new(1.0, -5.0 / hz).inv() * plain;
                (hz, (plain * gw / (Complex::new(1.0, 0.0) - round) + gd).norm_sqr())
            })
            .collect();
        // Average over a twelfth of an octave, about what the ear separates: the comb gets
        // tighter than the screen towards the top.
        let reach = FINE / 240;
        (0..FINE)
            .step_by(4)
            .map(|n| {
                let near = &raw[n.saturating_sub(reach)..(n + reach + 1).min(FINE)];
                let power = near.iter().map(|x| x.1).sum::<f32>() / near.len() as f32;
                (raw[n].0, 10.0 * power.max(1e-6).log10())
            })
            .collect()
    })
}

/// Below this many Hz the ear follows a moving comb, above it separate partials.
const SLOW: f32 = 3.0;

/// Rounds of the loop worth drawing: those above 6 % of the level.
fn rounds(fb: f32) -> usize {
    (1..7).take_while(|n| fb.powi(*n) > 0.06).count() + 1
}

/// The ruler everything sits on.
fn ruler(h: &mut Hero, field: Rect, y: f32) {
    for (hz, name) in [(50.0, "50"), (100.0, "100"), (200.0, "200"), (500.0, "500"), (1e3, "1k"), (2e3, "2k"), (5e3, "5k"), (1e4, "10k")] {
        let x = h.x_freq(hz);
        h.segment(pos2(x, y), pos2(x, y + 3.0), 1.0, 0.7);
        h.note(pos2(x, y + 18.0), Align2::CENTER_BOTTOM, name);
    }
    h.segment(pos2(field.left(), y), pos2(field.right(), y), 1.0, 0.7);
}

/// Slow shifts are heard as a comb that keeps moving one way, so draw the comb.
fn comb(h: &mut Hero, field: Rect, ms: f32) {
    let base = field.bottom() - 14.0;
    let area = Rect::from_min_max(field.min, pos2(field.right(), base - 1.0));
    h.rect = area;
    h.spectrum(Source::Out, -90.0, -6.0, 0.18, true);
    h.rect = field;
    ruler(h, field, base);
    let y = |db: f32| area.top() + 22.0 + (10.0 - db.clamp(-26.0, 14.0)) / 36.0 * (area.height() - 30.0);
    h.segment(pos2(area.left(), y(0.0)), pos2(area.right(), y(0.0)), 1.0, 0.35);
    let curve = response(h.sr(), h.slot(4), h.p(FEEDBACK) * 10f32.powf(h.slot(2) / 20.0), ms, h.p(TONE), h.p(MIX));
    let pts: Vec<_> = curve.iter().map(|(hz, db)| pos2(h.x_freq(*hz), y(*db))).collect();
    let shade = h.th.ink_a(0.14);
    h.fill(&pts, y(0.0), shade);
    h.line(pts, 2.5);
    // Which way it goes. The longer the arrow, the faster; drag its tip.
    let down = h.p(DIRECTION) == 1.0;
    let (from, reach) = (area.left() + 8.0, 150.0);
    let yy = area.top() + 6.0;
    let to = from + 26.0 + reach * (h.p(SHIFT) / SLOW).sqrt();
    h.segment(pos2(from, yy), pos2(to - 7.0, yy), 2.0, 1.0);
    let (tip, d) = if down { (from, 6.0) } else { (to - 9.0, -6.0) };
    h.line(vec![pos2(tip + d, yy - 5.0), pos2(tip, yy), pos2(tip + d, yy + 5.0)], 2.0);
    h.handle(pos2(to, yy), 6.0, Some((SHIFT, &move |px| ((px - from - 26.0) / reach).max(0.0).powi(2) * SLOW)), None);
    h.note(pos2(to + 14.0, yy), Align2::LEFT_CENTER, if h.p(SHIFT) < 0.005 { "standing still" } else if down { "sinks without end" } else { "climbs without end" });
}

/// Faster shifts are heard as partials in new places, so follow each one through the loop.
fn threads(h: &mut Hero, field: Rect, live: f32, mode: usize) {
    let strip = 42.0;
    let base = field.bottom() - 14.0;
    let (top, bottom) = (field.top() + strip, base - strip);
    h.rect = Rect::from_min_max(field.min, pos2(field.right(), top));
    h.spectrum(Source::In, -80.0, -22.0, 0.3, true);
    h.rect = Rect::from_min_max(pos2(field.left(), bottom), pos2(field.right(), base));
    h.spectrum(Source::Out, -80.0, -22.0, 1.0, true);
    h.rect = field;
    ruler(h, field, base);

    let fb = h.p(FEEDBACK);
    let sign = if mode == 1 { -1.0 } else { 1.0 };
    let n_rounds = if mode == 2 { rounds(fb).min(2) } else { rounds(fb) };
    let row = (bottom - top) / n_rounds as f32;
    let y = |n: usize| top + n as f32 * row;
    let lo: Color32 = h.th.field_lo;
    let edge = field.right();
    for n in 1..n_rounds {
        h.block(Rect::from_min_max(pos2(field.left(), y(n) - 0.75), pos2(edge, y(n) + 0.75)), 0.0, lo);
    }
    for (hz, strength) in partials(h) {
        for n in 0..n_rounds {
            let level = strength * fb.powi(n as i32);
            let (width, a) = (1.0 + 2.5 * level, 0.25 + 0.75 * level);
            let step = |h: &mut Hero, from: f32, to: f32| {
                // Folding through zero reads as a bounce off the left edge.
                let pts: Vec<_> = (0..=10)
                    .map(|k| {
                        let t = k as f32 / 10.0;
                        pos2(h.x_freq((from + (to - from) * t).abs().max(20.0)), y(n) + t * row)
                    })
                    .take_while(|p| p.x < edge)
                    .collect();
                if pts.len() > 1 {
                    h.line_a(pts, width, a);
                }
            };
            if mode == 2 {
                // Both ways at once: after n rounds the partial has spread over n + 1 places.
                for k in 0..=n {
                    let from = hz + (2.0 * k as f32 - n as f32) * live;
                    step(h, from, from + live);
                    step(h, from, from - live);
                }
            } else {
                step(h, hz + n as f32 * sign * live, hz + (n + 1) as f32 * sign * live);
            }
        }
    }
    // Where 0 Hz lands is the shift itself, up or down alike. Drag it along the ruler.
    let (left, span) = (field.left(), field.width());
    let hz_at = move |px: f32| 20.0 * 1000f32.powf(((px - left) / span).clamp(0.0, 1.0));
    let c = pos2(h.x_freq(h.p(SHIFT).max(20.0)), y(1).min(bottom - 10.0));
    h.segment(pos2(left, top), pos2(c.x - 6.0, c.y - 3.0), 1.0, 0.5);
    h.handle(c, 7.0, Some((SHIFT, &move |px| hz_at(px))), None);
}

pub fn hero(h: &mut Hero) {
    let full = h.rect;
    let r = full;
    let field = Rect::from_min_max(r.min, pos2(r.right() - 182.0, r.bottom() + 4.0));
    let hot = h.sh.viz.peak[0].get() + h.sh.viz.peak[2].get() > 1e-4;
    let mode = h.p(DIRECTION) as usize;
    let shift = h.p(SHIFT);
    let live = if hot { h.slot(0).abs() } else { shift };
    let ms = match h.p(SYNC) as usize {
        0 => h.p(DELAY),
        k => (SYNC_BEATS[k - 1] * 60_000.0 / h.sh.viz.bpm.get().max(20.0) as f64) as f32,
    };
    let slow = shift < SLOW && mode != 2;
    if slow {
        comb(h, field, ms);
    } else {
        threads(h, field, live, mode);
    }
    h.rect = full;

    // Reading column.
    let x = r.right();
    let now = if h.p(MOTION) > 0.0 || h.p(FOLLOW) != 0.0 { live } else { shift };
    let text = match now {
        n if n >= 1000.0 => format!("{:.2}k", n / 1000.0),
        n if n >= 100.0 => format!("{n:.0}"),
        n if n >= 10.0 => format!("{n:.1}"),
        n => format!("{n:.2}"),
    };
    let big = h.number(pos2(x, r.top() - 4.0), Align2::RIGHT_TOP, 34.0, format!("{}{text}", ["+", "-", "±"][mode]));
    let mut line = big.bottom() + 3.0;
    let mut say = |h: &mut Hero, s: String| {
        h.note(pos2(x, line), Align2::RIGHT_TOP, s);
        line += 17.0;
    };
    say(h, "Hz on every partial".into());
    let mix = h.p(MIX);
    if slow && now > 0.004 {
        say(h, "Notes stay in tune".into());
        say(h, format!("One sweep takes {}", if now < 1.0 { format!("{:.1} s", 1.0 / now) } else { format!("{:.0} ms", 1000.0 / now) }));
    } else if !slow && now < 25.0 && mix > 0.05 && mix < 0.95 {
        say(h, "Beats against the original".into());
    }
    let time = if ms < 10.0 { format!("{ms:.1} ms") } else { format!("{ms:.0} ms") };
    h.note(pos2(x, r.bottom() + 4.0), Align2::RIGHT_BOTTOM, format!("One round of the loop: {time}"));
}
