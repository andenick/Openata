//! Two screens of real pixels: the wave memory, and the path of pitch through one note.

use crate::*;
use ct_ui::{Align2, Hero, Pos2, Rect, pos2, vec2};
use std::sync::LazyLock;

static MEMORY: LazyLock<Memory> = LazyLock::new(Memory::new);
const ROWS: usize = 16;
const COLUMNS: usize = 28;
/// Milliseconds per column of the pitch screen.
const COLUMN_MS: f32 = 25.0;

pub fn hero(h: &mut Hero) {
    let full = h.rect;
    let cell = ((full.height() - 20.0) / ROWS as f32).min(11.7);
    let top = full.top();
    let (kind, shape, bits) = (h.p(VOICE) as usize, h.p(SHAPE), h.p(BITS));
    let volume = h.slot(2);
    let on = volume > 0.0;

    // The wave, as many rows as four bits have levels.
    let left = full.left();
    let cell_at = |x0: f32, i: usize, row: f32| Rect::from_min_size(pos2(x0 + i as f32 * cell, top + (ROWS as f32 - 1.0 - row) * cell), vec2(cell, cell)).shrink(0.7);
    let level = |s: f32| match kind {
        NOISE => noise_levels(s),
        k => MEMORY.table(k, s, bits),
    };
    let (faint, light, ink) = (h.th.ink_a(0.07), h.th.ink_a(0.3), h.th.ink);
    for i in 0..STEPS {
        for row in 0..ROWS {
            h.block(cell_at(left, i, row as f32), 0.0, faint);
        }
    }
    let table = level(shape);
    let live = level(if on { h.slot(3) } else { shape });
    for i in 0..STEPS {
        let row = |v: f32| ((v * 0.5 + 0.5) * (ROWS as f32 - 1.0)).round();
        // From the middle line to the level, light; the level itself, dark.
        let (a, mid) = (row(table[i]), 7.5f32);
        let (lo, hi) = (a.min(mid).ceil() as usize, a.max(mid).floor() as usize);
        for r in lo..=hi {
            h.block(cell_at(left, i, r as f32), 0.0, light);
        }
        let v = if on { live[i] * volume.min(1.0) } else { table[i] };
        h.block(cell_at(left, i, row(v)), 0.0, ink);
    }
    let foot = full.bottom() + 2.0;
    let caption = match kind {
        PULSE => format!("Pulse, {:.0} % high", 100.0 * duty(shape)),
        STAIRS => "Stairs, one turn".to_string(),
        TABLE => format!("Wave {:.1} of 8", 1.0 + 7.0 * shape),
        _ => ["Noise, 32767 steps long", "Noise, 511 steps long", "Noise, 127 steps long", "Noise, loop of 31", "Noise, loop of 15"][noise_loop(shape)].to_string(),
    };
    h.note(pos2(left, foot), Align2::LEFT_BOTTOM, caption);
    let mid_y = top + ROWS as f32 * cell * 0.5;
    let w = STEPS as f32 * cell;
    if kind == PULSE {
        h.handle(pos2(left + w * duty(shape), mid_y), 7.0, Some((SHAPE, &|x| (0.5 - (x - left) / w) / 0.44)), None);
    } else {
        h.handle(pos2(left + w * (0.03 + 0.94 * shape), mid_y), 7.0, Some((SHAPE, &|x| ((x - left) / w - 0.03) / 0.94)), None);
    }

    // Pitch over the first 700 ms of a held note, darker where it is louder.
    let x0 = full.right() - COLUMNS as f32 * cell;
    let speed = SPEEDS[h.p(SPEED) as usize % 6];
    let bpm = h.sh.viz.bpm.get().max(20.0) as f64;
    let per = if speed > 0.0 { speed * 60_000.0 / bpm } else { 1000.0 / -speed };
    let arp = ARPS[h.p(ARP) as usize % 6];
    let held: &[f32] = &[0.0, 4.0, 9.0];
    let arp = if h.p(ARP) as usize == HELD { held } else { arp };
    let (sweep, time, vib, rate) = (h.p(SWEEP), h.p(SWEEP_MS), h.p(VIBRATO).powi(2), h.p(VIB_HZ));
    let pitch = |ms: f32| arp[(ms as f64 / per) as usize % arp.len()] + sweep * sweep_at(ms, time) + vib * vibrato_at(ms) * (std::f32::consts::TAU * rate * ms * 1e-3).sin();
    let (attack, decay, sustain) = (h.p(ATTACK), h.p(DECAY), h.p(SUSTAIN));
    let loud = |ms: f32| if ms < attack { ms / attack } else { sustain + (1.0 - sustain) * (-6.9 * (ms - attack) / decay).exp() };
    // One row is a semitone when that fits, else as many as needed.
    let (mut lo, mut hi) = (0.0f32, 0.0f32);
    for k in 0..COLUMNS * 5 {
        let p = pitch(k as f32 * COLUMN_MS / 5.0);
        (lo, hi) = (lo.min(p), hi.max(p));
    }
    let per_row = ((hi - lo) / 14.0).max(1.0);
    let low = if hi - lo < 14.0 { (0.5 * (hi + lo) - 7.0).floor() } else { lo };
    let row = |p: f32| ((p - low) / per_row).clamp(0.0, ROWS as f32 - 1.0);
    for i in 0..COLUMNS {
        for r in 0..ROWS {
            h.block(cell_at(x0, i, r as f32), 0.0, faint);
        }
    }
    let now = if on { Some((h.slot(0) / COLUMN_MS) as usize) } else { None };
    for i in 0..COLUMNS {
        // Fast arps touch several rows within one column.
        let mut seen = [0.0f32; ROWS];
        for q in 0..5 {
            let ms = (i as f32 + (q as f32 + 0.5) / 5.0) * COLUMN_MS;
            let r = row(pitch(ms)).round() as usize;
            seen[r.min(ROWS - 1)] = loud(ms);
        }
        // Volume stands behind the pitch as a light column, in the steps it is played in.
        let v = loud((i as f32 + 0.5) * COLUMN_MS);
        let v = if h.p(STEPPED) > 0.5 { stepped(v, bits.max(2.0)) } else { v };
        for r in 0..(v * ROWS as f32).round() as usize {
            h.block(cell_at(x0, i, r as f32), 0.0, h.th.ink_a(0.2));
        }
        for (r, _) in seen.iter().enumerate().filter(|(_, a)| **a > 0.0) {
            h.block(cell_at(x0, i, r as f32), 0.0, ink);
        }
        if now == Some(i) {
            let x = x0 + i as f32 * cell;
            let c = h.th.ink_a(0.25);
            h.block(Rect::from_min_max(pos2(x, top), pos2(x + cell, top + ROWS as f32 * cell)), 0.0, c);
        }
    }
    let wide = COLUMNS as f32 * cell;
    h.note(pos2(x0, foot), Align2::LEFT_BOTTOM, "One note: pitch dark, volume light");
    h.note(pos2(full.right(), foot), Align2::RIGHT_BOTTOM, format!("{:.1} s", COLUMNS as f32 * COLUMN_MS / 1000.0));
        let y_of = |p: f32| top + (ROWS as f32 - 0.5 - row(p)) * cell;
    // The handle sits on the curve half way home, where a quarter of the sweep is left.
    let now_y = y_of(0.25 * sweep);
    let to_sweep = |y: f32| sweep + (now_y - y) / cell * 4.0 * per_row;
    let time_at = |x: f32| 2.0 * (x - x0) / wide * COLUMNS as f32 * COLUMN_MS;
    let p: Pos2 = pos2(x0 + (0.5 * time / COLUMN_MS * cell).min(wide), now_y);
    h.handle(p, 7.0, Some((SWEEP_MS, &time_at)), Some((SWEEP, &to_sweep)));
}
