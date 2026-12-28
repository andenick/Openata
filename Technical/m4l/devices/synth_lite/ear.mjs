// How far a gesture moves a sound, in numbers, for the tests of synth_lite, hearth_m and hollow_m.
// Colour: the sound as a picture, the level in dB of 42 bands from 40 Hz to 16 kHz every 20 ms, left and right apart. Two sounds differ by the mean
// distance of their pictures, over all points where one of them is within 50 dB of the loudest. A level change of 1 dB is 1.0, an octave of Cutoff
// on Synth Lite 4.7. It is our own yardstick, no standard, and says little about clicks and about small vibrato.
import * as M from '../../genexpr/measure.mjs'

const N = 2048, HOP = 960, BANDS = 42, SR = 48000, EDGE = Array.from({ length: BANDS + 1 }, (_, i) => 40 * 400 ** (i / BANDS)), WINDOW = Float64Array.from({ length: N }, (_, i) => 0.5 - 0.5 * Math.cos(2 * Math.PI * i / N))
const COS = Float64Array.from({ length: N / 2 }, (_, i) => Math.cos(2 * Math.PI * i / N)), SIN = Float64Array.from({ length: N / 2 }, (_, i) => -Math.sin(2 * Math.PI * i / N))
// Which lines of the spectrum lie in a band. A low band may hold none: then it takes the nearest one, by its width.
const LINES = Array.from({ length: BANDS }, (_, b) => { const at = [], step = SR / N; for (let i = 0; i <= N / 2; i++) if (i * step >= EDGE[b] && i * step < EDGE[b + 1]) at.push(i); return at.length ? { at, by: 1 } : { at: [Math.round(Math.sqrt(EDGE[b] * EDGE[b + 1]) / step)], by: (EDGE[b + 1] - EDGE[b]) / step } })
/** Power spectrum of two real signals at once. */
function power(l, r, from, a, b) {
  const re = new Float64Array(N), im = new Float64Array(N)
  for (let i = 0; i < N; i++) { re[i] = l[from + i] * WINDOW[i]; im[i] = r[from + i] * WINDOW[i] }
  for (let i = 1, j = 0; i < N; i++) { let m = N >> 1; for (; j & m; m >>= 1) j ^= m; j ^= m; if (i < j) { let t = re[i]; re[i] = re[j]; re[j] = t; t = im[i]; im[i] = im[j]; im[j] = t } }
  for (let s = 2; s <= N; s *= 2) for (let k = 0, w = 0; k < s / 2; k++, w += N / s) { const c = COS[w], d = SIN[w]; for (let i = k; i < N; i += s) { const q = i + s / 2, u = re[q] * c - im[q] * d, v = re[q] * d + im[q] * c; re[q] = re[i] - u; im[q] = im[i] - v; re[i] += u; im[i] += v } }
  for (let i = 0; i <= N / 2; i++) { const j = (N - i) % N, x = re[i] + re[j], y = im[i] - im[j], u = im[i] + im[j], v = re[j] - re[i]; a[i] = (x * x + y * y) / 4; b[i] = (u * u + v * v) / 4 }
}
/** The picture of a stereo sound at 48 kHz: one Float64Array with 84 numbers for each step of 20 ms. */
export function picture([l, r], from = 0, to = l.length / SR) {
  const start = Math.round(from * SR), n = Math.floor((Math.min(Math.round(to * SR), l.length) - start - N) / HOP) + 1, out = new Float64Array(n * 2 * BANDS), a = new Float64Array(N / 2 + 1), b = new Float64Array(N / 2 + 1)
  for (let t = 0; t < n; t++) { power(l, r, start + t * HOP, a, b); LINES.forEach(({ at, by }, i) => { let x = 0, y = 0; for (const k of at) { x += a[k]; y += b[k] } out[t * 2 * BANDS + i] = 10 * Math.log10(x * by + 1e-10); out[(t * 2 + 1) * BANDS + i] = 10 * Math.log10(y * by + 1e-10) }) }
  return out
}
/** How far two pictures are apart, in dB, as long as both last. With `match`, after b is as loud as a, so that only the kind of sound counts. */
export function apart(a, b, { match = 0, down = 50 } = {}) {
  const size = Math.min(a.length, b.length); let most = -Infinity; for (let i = 0; i < size; i++) most = Math.max(most, a[i], b[i] + match)
  let sum = 0, n = 0; const floor = most - down; for (let i = 0; i < size; i++) { const x = Math.max(a[i], floor), y = Math.max(b[i] + match, floor); if (x > floor || y > floor) { sum += Math.abs(x - y); n++ } }
  return sum / Math.max(n, 1)
}
/** Loudness after ITU-R BS.1770, no gate, in LUFS. */
export function loud(pair, from = 0, to = pair[0].length / SR) {
  const bq = (x, [b0, b1, b2, a1, a2]) => { let x1 = 0, x2 = 0, y1 = 0, y2 = 0; return x.map(v => { const y = b0 * v + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2; x2 = x1; x1 = v; y2 = y1; y1 = y; return y }) }
  return -0.691 + 10 * Math.log10(1e-14 + pair.reduce((s, c) => s + M.rms(bq(bq(c, [1.53512485958697, -2.69169618940638, 1.19839281085285, -1.69065929318241, 0.73248077421585]), [1, -2, 1, -1.99004745483398, 0.99007225036621]), Math.round(from * SR), Math.round(to * SR)) ** 2, 0))
}
/** What each gesture does to a chord held by fingers of their own, the slide from the middle of the pad. From `at` on the gesture goes to its end in 0.2 s; then the
    sound is compared for `listen` seconds with the same chord left alone. Gives { rest: LUFS, press: { colour, level, peak }, ... }. make() gives a fresh device. */
export function gestures(make, { keys = [55, 60, 64, 71], velocity = 90, at = 0.4, listen = 0.6, which = ['press', 'half', 'up', 'down', 'wheel'] } = {}) {
  const from = at + 0.2, end = from + listen, play = move => {
    const d = make(), out = [[], []], add = s => d.run(s).forEach((y, c) => out[c].push(y))
    keys.forEach((k, i) => { d.cc(74, 64, i + 1); d.press(0, i + 1); d.down(k, velocity, i + 1) }); add(at)
    for (let i = 1; i <= 20; i++) { if (move) keys.forEach((_, c) => move(d, i / 20, c + 1)); add(0.01) }
    add(listen); return out.map(y => M.concat(...y))
  }
  const act = { press: (d, x, c) => d.press(Math.round(127 * x), c), half: (d, x, c) => d.press(Math.round(64 * x), c), up: (d, x, c) => d.cc(74, Math.round(64 + 63 * x), c), down: (d, x, c) => d.cc(74, Math.round(64 - 64 * x), c), wheel: (d, x, c) => { if (c === 1) d.cc(1, Math.round(127 * x)) }, side: (d, x, c) => d.bend(x, c) }
  const none = play(), a = picture(none, from, end), was = loud(none, from, end), out = { rest: was, whole: loud(none, 0, end), sound: none }
  for (const g of which) { const y = play(act[g]); out[g] = { colour: apart(a, picture(y, from, end)), level: loud(y, from, end) - was, peak: Math.max(M.peak(y[0]), M.peak(y[1])) } }
  return out
}
export const say = r => ['press', 'half', 'up', 'down', 'wheel'].filter(g => r[g]).map(g => `${g} ${r[g].colour.toFixed(1)} dB ${r[g].level >= 0 ? '+' : ''}${r[g].level.toFixed(1)} LU`).join(', ')
/** Measures a list of presets. make(preset) gives a function for gestures(), keys(preset) what is held. Gives what gestures() gives, with name, and in `near`
    the preset that sounds most like it: [name, distance], both made equally loud. */
export function bank(all, make, keys, more = {}) {
  const rows = all.map(p => { const r = gestures(make(p), { keys: keys(p), which: ['press', 'up', 'down', 'wheel'], ...(more[p.group] ?? {}) }); return { ...r, name: p.name, whole: r.whole, look: picture(r.sound, 0, 0.94), sound: null } })
  for (const r of rows) { r.near = ['', Infinity]; for (const q of rows) if (q !== r) { const d = apart(r.look, q.look, { match: r.whole - q.whole, down: 45 }); if (d < r.near[1]) r.near = [q.name, d] } }
  return rows
}
/** What is wrong with a bank, as text. A gesture is heard from 2.5 dB on, or if it is Level's, from 2.5 LU on. */
export const dull = (rows, { press = 2.5, slide = 2.5, wheel = 2, alike = 4 } = {}) => rows.flatMap(r => [...[['press', press], ['up', slide], ['down', slide], ['wheel', wheel]].filter(([g, least]) => Math.max(r[g].colour, Math.abs(r[g].level)) < least).map(([g]) => `${r.name}: ${g} ${r[g].colour.toFixed(1)} dB`), ...(r.near[1] < alike ? [`${r.name} sounds like ${r.near[0]}, ${r.near[1].toFixed(1)} dB`] : [])])
