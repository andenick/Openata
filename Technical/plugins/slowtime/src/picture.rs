use crate::*;
use ct_ui::{Align2, Hero, Rect, pos2};

/// Source position (in windows from the start of the current one) for 97 moments across it.
fn path(h: &Hero, speed: f32, wb: f64, window: f32) -> Vec<(f32, f32)> {
    const N: usize = 96;
    let rev = h.on(REVERSE);
    let auto = auto_beats(h.p(AUTO_STOP) as usize, 4.0);
    let brake = stop_beats(h.p(STOP_TIME) as usize, 4.0);
    let (mut pos, mut motor) = (if speed > 1.0 && !rev { -1.0f32 } else { 0.0 }, 1.0f32);
    let mut v = vec![(pos, 1.0)];
    for k in 0..N {
        if let Some(p) = auto {
            let into = ((window as f64 + (k as f64 + 0.5) / N as f64) * wb).rem_euclid(p);
            if p - into <= brake.min(p) {
                motor = (motor - (wb / N as f64 / brake) as f32).max(0.0);
            } else {
                motor = 1.0;
            }
        }
        pos += motor * speed * if rev { -1.0 } else { 1.0 } / N as f32;
        if speed > 1.0 {
            if !rev && pos >= -1e-4 && k + 1 < N {
                pos -= 1.0;
            } else if rev && pos <= -1.0 + 1e-4 && k + 1 < N {
                pos += 1.0;
            }
        }
        v.push((pos, motor));
    }
    v
}

pub fn hero(h: &mut Hero) {
    let r = h.rect;
    let speed = snapped(h.p(SPEED), h.p(SNAP) as usize);
    let rev = h.on(REVERSE);
    let wb = window_beats(h.p(WINDOW) as usize, 4.0);
    let window = h.slot(5);
    // Backwards and fast playback read the window before this one.
    let previous = rev || speed > 1.0;
    let shift = if previous { 1.0 } else { 0.0 };
    let top = Rect::from_min_max(pos2(r.left(), r.top() + 20.0), pos2(r.right() - 158.0, r.top() + 64.0));
    let bot = Rect::from_min_max(pos2(r.left(), r.bottom() - 74.0), pos2(top.right(), r.bottom() - 20.0));
    let x = |t: f32| top.left() + t.clamp(0.0, 1.0) * top.width();
    let path = path(h, speed, wb, window);

    // Which part of the source is heard at all.
    let (a, b) = path.iter().fold((1.0f32, 0.0f32), |(a, b), (p, _)| (a.min(p + shift), b.max(p + shift)));
    let (lo, hi) = (h.th.field_lo, h.th.field_hi);
    h.block(top, 3.0, lo);
    h.block(Rect::from_x_y_ranges(x(a)..=x(b).max(x(a) + 2.0), top.y_range()), 3.0, hi);
    h.block(bot, 3.0, hi);

    let phase = h.slot(3).clamp(0.0, 1.0);
    let odd = window as i64 & 1;
    let now_bin = (phase * 256.0) as usize;
    let gain = (0..256).fold(0.1f32, |m, k| (0..3).fold(m, |m, c| m.max(h.sh.viz.curve(c, k))));
    let w = top.width() / 256.0;
    for k in 0..256 {
        // Ahead of the write head the rail still shows what was there last time round.
        let which = if previous { 1 - odd } else if k <= now_bin { odd } else { 1 - odd };
        let t = (k as f32 + 0.5) / 256.0;
        let (vi, vo) = (h.sh.viz.curve(which as usize, k) / gain, h.sh.viz.curve(2, k) / gain);
        let (hi, ho) = (vi * top.height() * 0.44, vo * bot.height() * 0.46);
        let heard = t >= a && t <= b;
        let px = x(t);
        if hi > 0.3 {
            h.segment(pos2(px, top.center().y - hi), pos2(px, top.center().y + hi), w * 0.72, if heard { 0.55 } else { 0.22 });
        }
        if ho > 0.3 {
            h.segment(pos2(px, bot.center().y - ho), pos2(px, bot.center().y + ho), w * 0.72, 1.0);
        }
    }

    // The warp threads: where every sixteenth of the output comes from.
    for k in 0..=16 {
        let (p, motor) = path[k * 6];
        let strong = k % 4 == 0;
        let (width, alpha) = if strong { (2.0, 0.6) } else { (1.0, 0.4) };
        let fade = if motor <= 0.0 { 0.25 } else { 1.0 };
        h.segment(pos2(x(p + shift), top.bottom() + 1.0), pos2(x(k as f32 / 16.0), bot.top() - 1.0), width, alpha * fade);
    }

    // Heads.
    let playing = h.sh.viz.peak[0].get() + h.sh.viz.peak[2].get() > 1e-4;
    if playing {
        let src = x(h.slot(4) + shift);
        let out = x(phase);
        h.line(vec![pos2(src, top.top() - 2.0), pos2(src, top.bottom()), pos2(out, bot.top()), pos2(out, bot.bottom() + 2.0)], 3.0);
        if !previous {
            h.segment(pos2(out, top.top() - 2.0), pos2(out, top.bottom() + 2.0), 1.5, 0.6);
        }
    }

    // The slice end is the speed. Backwards it moves from the other side.
    let end = if rev { 1.0 - speed.min(1.0) } else { speed.min(1.0) };
    let (left, width) = (top.left(), top.width());
    let c = pos2(x(end), top.bottom());
    h.handle(c, 7.0, Some((SPEED, &move |px| {
        let t = ((px - left) / width).clamp(0.0, 1.0);
        if rev { 1.0 - t } else { t }.max(0.25)
    })), None);

    let name = ["eighth note", "quarter note", "half note", "bar", "2 bars", "4 bars"][h.p(WINDOW) as usize];
    let these = if h.p(WINDOW) > 3.0 { "these" } else { "this" };
    h.title(pos2(r.left(), r.top() - 2.0), Align2::LEFT_TOP, "In");
    h.note(pos2(r.left() + 20.0, r.top()), Align2::LEFT_TOP, if previous { format!("the last {name}") } else { format!("{these} {name}") });
    if b - a < 0.85 {
        let (px, anchor) = if rev { (x(a) - 6.0, Align2::RIGHT_TOP) } else { (top.right(), Align2::RIGHT_TOP) };
        if !rev || px > r.left() + 170.0 {
            h.note(pos2(px, r.top()), anchor, "not heard");
        }
    }
    h.title(pos2(r.left(), r.bottom() + 3.0), Align2::LEFT_BOTTOM, "Out");

    // Reading column.
    let cx = r.right();
    let motor = h.slot(6);
    let stopping = h.on(STOP) || (playing && motor < 1.0);
    let shown = if stopping { h.slot(0).abs() } else { speed };
    let big = h.number(pos2(cx, r.top() - 4.0), Align2::RIGHT_TOP, 34.0, format!("{:.0} %", shown * 100.0));
    let st = 12.0 * speed.log2();
    let mut y = big.bottom() + 4.0;
    let mut say = |h: &mut Hero, s: String| {
        h.note(pos2(cx, y), Align2::RIGHT_TOP, s);
        y += 17.0;
    };
    let word = match (stopping, speed) {
        (true, _) if motor <= 0.0 => "Stopped",
        (true, _) if h.on(STOP) || h.p(AUTO_STOP) > 0.0 => "Braking",
        (true, _) => "Spinning up",
        (_, s) if (s - 0.5).abs() < 1e-3 => "Half speed",
        (_, s) if (s - 1.0).abs() < 1e-3 => "Normal speed",
        (_, s) if (s - 2.0).abs() < 1e-3 => "Double speed",
        (_, s) if s < 1.0 => "Slowed down",
        _ => "Sped up",
    };
    say(h, format!("{word}{}", if rev { ", backwards" } else { "" }));
    if st.abs() > 0.005 {
        say(h, if (st - st.round()).abs() < 0.005 { format!("{st:+.0} semitones") } else { format!("{st:+.2} semitones") });
    }
    if let Some(p) = auto_beats(h.p(AUTO_STOP) as usize, 1.0) {
        say(h, if p > 1.0 { format!("Brakes every {p:.0} bars") } else { "Brakes every bar".into() });
    }
}
