// Signals and measurements for offline DSP tests. Levels in dBFS, times in seconds.
export const db = x => x > 0 ? 20 * Math.log10(x) : -Infinity
export const silence = n => new Float64Array(n)
export const impulse = (n, a = 1) => { const x = new Float64Array(n); x[0] = a; return x }
export const sine = (hz, n, { sr = 48000, amp = 1, phase = 0 } = {}) => Float64Array.from({ length: n }, (_, i) => amp * Math.sin(2 * Math.PI * (hz * i / sr + phase)))
export const noise = (n, { amp = 1, seed = 1 } = {}) => { let s = seed >>> 0 || 1; return Float64Array.from({ length: n }, () => { s = (s * 1664525 + 1013904223) >>> 0; return amp * (s / 2147483648 - 1) }) }
export const concat = (...a) => { const r = new Float64Array(a.reduce((n, x) => n + x.length, 0)); let i = 0; for (const x of a) { r.set(x, i); i += x.length } return r }
export const peak = (x, a = 0, b = x.length) => { let p = 0; for (let i = a; i < b; i++) p = Math.max(p, Math.abs(x[i])); return p }
export const rms = (x, a = 0, b = x.length) => { let s = 0; for (let i = a; i < b; i++) s += x[i] * x[i]; return Math.sqrt(s / Math.max(1, b - a)) }
export const mean = (x, a = 0, b = x.length) => { let s = 0; for (let i = a; i < b; i++) s += x[i]; return s / Math.max(1, b - a) }
export const finite = (...xs) => xs.every(x => x.every(Number.isFinite))

/** Amplitude and phase of one frequency over x[a..b], Hann windowed. */
export function tone(x, hz, { sr = 48000, from = 0, to = x.length } = {}) {
  let re = 0, im = 0, w = 0; const n = to - from
  for (let i = 0; i < n; i++) { const h = 0.5 - 0.5 * Math.cos(2 * Math.PI * i / n), p = 2 * Math.PI * hz * i / sr; re += h * x[from + i] * Math.cos(p); im -= h * x[from + i] * Math.sin(p); w += h }
  return { amp: 2 * Math.hypot(re, im) / w, phase: Math.atan2(im, re) }
}
/** Magnitude response in dB at each frequency: H = DTFT of the impulse response. Linear systems only. */
export function response(ir, freqs, sr = 48000) {
  return freqs.map(hz => { let re = 0, im = 0; for (let i = 0; i < ir.length; i++) { const p = 2 * Math.PI * hz * i / sr; re += ir[i] * Math.cos(p); im -= ir[i] * Math.sin(p) } return db(Math.hypot(re, im)) })
}
/** Steady-state gain in dB at each frequency for any system: play a sine, skip the settling time, measure. */
export function sweep(make, freqs, { sr = 48000, amp = 0.1, settle = 0.5, length = 0.25, out = 0 } = {}) {
  return freqs.map(hz => { const n = Math.round((settle + length) * sr), x = sine(hz, n, { sr, amp }); return db(tone(make().process([x, x], n)[out], hz, { sr, from: Math.round(settle * sr) }).amp / amp) })
}
/** Total harmonic distortion (ratio) of a sine through the system. */
export function thd(y, hz, { sr = 48000, from = 0, harmonics = 10 } = {}) {
  const a = tone(y, hz, { sr, from }).amp; let s = 0
  for (let h = 2; h <= harmonics && h * hz < sr / 2; h++) s += tone(y, h * hz, { sr, from }).amp ** 2
  return Math.sqrt(s) / a
}
/** Seconds until the signal stays below `floor` dB relative to its own peak. */
export function tail(y, { sr = 48000, floor = -60 } = {}) {
  const t = peak(y) * 10 ** (floor / 20); let i = y.length - 1
  while (i >= 0 && Math.abs(y[i]) < t) i--
  return (i + 1) / sr
}
/**
 * Every parameter at each end, all low, all high, random corners and random jumps, with loud noise then silence.
 * `make(params)` returns a compiled DSP. Returns the worst peak and any failures.
 */
export function extremes(make, { seconds = 0.5, amp = 1, corners = 24, limit = 8, sr = 48000, outs = 2 } = {}) {
  const spec = make({}).params, names = Object.keys(spec), n = Math.round(seconds * sr), fail = []; let worst = 0, r = 7
  const rnd = () => (r = (r * 1664525 + 1013904223) >>> 0) / 4294967296
  const cases = [{}, ...names.flatMap(p => [{ [p]: spec[p].min }, { [p]: spec[p].max }]), Object.fromEntries(names.map(p => [p, spec[p].min])), Object.fromEntries(names.map(p => [p, spec[p].max]))]
  for (let i = 0; i < corners; i++) cases.push(Object.fromEntries(names.map(p => [p, rnd() < 0.5 ? spec[p].min : spec[p].max])))
  const L = concat(noise(n, { amp, seed: 3 }), silence(n)), Rr = concat(noise(n, { amp, seed: 5 }), silence(n))
  const judge = (ys, label) => { ys = ys.slice(0, outs); const p = Math.max(...ys.map(y => peak(y))); worst = Math.max(worst, p); if (!finite(...ys)) fail.push(`not finite: ${label}`); else if (p > limit) fail.push(`peak ${p.toFixed(1)}: ${label}`) }
  for (const c of cases) judge(make(c).process([L, Rr], 2 * n), JSON.stringify(c))
  const d = make({})
  for (let i = 0; i < 60; i++) { for (const p of names) if (rnd() < 0.3) d.set(p, rnd() < 0.3 ? (rnd() < 0.5 ? spec[p].min : spec[p].max) : spec[p].min + rnd() * (spec[p].max - spec[p].min)); judge(d.process([L.subarray(0, 512), Rr.subarray(0, 512)], 512), `random jumps, step ${i}`) }
  return { worst, fail, cases: cases.length }
}
/** Largest sample-to-sample step, for finding clicks after a parameter jump. */
export const maxStep = (x, a = 1, b = x.length) => { let m = 0; for (let i = Math.max(1, a); i < b; i++) m = Math.max(m, Math.abs(x[i] - x[i - 1])); return m }
/** Largest step in `after`, the one from the end of `before` into it included. A control or a note changes something exactly on that seam, so maxStep(after) alone misses the click. */
export const seam = (before, after) => maxStep(concat(before.subarray(-1), after))
