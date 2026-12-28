// How much a finger changes what is heard, for the tests of bend_m, anvil_m, weather_m, nettle_m and thud_m. A finger that is led to a part of the sound
// that is already at its end, or that the preset does not have, does nothing, and no other test sees it.
//
// colour: the mean difference in dB over 42 bands and steps of 20 ms, left and right apart, wherever one of the two sounds is within 50 dB of the loudest.
// 1 dB louder is 1 dB; a low-pass one octave lower on a saw is about 5. level: the difference in loudness, LU (ITU-R BS.1770, no gate).
// Vibrato counts for little here, so it needs a measure of its own.
import fs from 'node:fs'
import { open, boxes } from '../../js_harness/amxd.mjs'
import { Hands, SR } from './hands.mjs'

const N = 2048, HOP = 960, BANDS = 42, EDGE = Array.from({ length: BANDS + 1 }, (_, i) => 40 * 400 ** (i / BANDS)), WINDOW = Float64Array.from({ length: N }, (_, i) => (0.5 - 0.5 * Math.cos(2 * Math.PI * i / N)) / (N / 2))
const COS = Float64Array.from({ length: N / 2 }, (_, i) => Math.cos(2 * Math.PI * i / N)), SIN = Float64Array.from({ length: N / 2 }, (_, i) => Math.sin(2 * Math.PI * i / N)), BACK = Uint16Array.from({ length: N }, (_, i) => { let r = 0; for (let b = 1, c = N / 2; c; b <<= 1, c >>= 1) if (i & b) r |= c; return r })
function fft(re, im) {
  for (let i = 0; i < N; i++) { const j = BACK[i]; if (j > i) { let t = re[i]; re[i] = re[j]; re[j] = t; t = im[i]; im[i] = im[j]; im[j] = t } }
  for (let size = 2; size <= N; size *= 2) { const half = size / 2, step = N / size; for (let i = 0; i < N; i += size) for (let k = 0; k < half; k++) { const c = COS[k * step], s = SIN[k * step], a = i + k, b = a + half, x = re[b] * c + im[b] * s, y = im[b] * c - re[b] * s; re[b] = re[a] - x; im[b] = im[a] - y; re[a] += x; im[a] += y } }
}
/** The bins of each band, or for the lowest ones the nearest bin and the share of it that they cover. */
const BIN = Array.from({ length: BANDS }, (_, b) => { const w = SR / N, from = Math.ceil(EDGE[b] / w), to = Math.ceil(EDGE[b + 1] / w); return to > from ? [from, to, 1] : (k => [k, k + 1, (EDGE[b + 1] - EDGE[b]) / w])(Math.round(Math.sqrt(EDGE[b] * EDGE[b + 1]) / w)) })
/** dB in each band every 20 ms: [step][band], first left, then right. */
export function picture([l, r]) {
  const out = []
  for (let at = -N / 2; at + N / 2 < l.length; at += HOP) {
    const re = new Float64Array(N), im = new Float64Array(N), row = new Float64Array(2 * BANDS)
    for (let i = 0; i < N; i++) { re[i] = (l[at + i] ?? 0) * WINDOW[i]; im[i] = (r[at + i] ?? 0) * WINDOW[i] }
    fft(re, im)                                            // both sides in one transform
    BIN.forEach(([from, to, part], b) => { let x = 0, y = 0; for (let k = from; k < to; k++) { const j = N - k; x += ((re[k] + re[j]) ** 2 + (im[k] - im[j]) ** 2) / 4; y += ((im[k] + im[j]) ** 2 + (re[k] - re[j]) ** 2) / 4 } row[b] = 10 * Math.log10(x * part + 1e-14); row[BANDS + b] = 10 * Math.log10(y * part + 1e-14) })
    out.push(row)
  }
  return out
}
/** Mean difference in dB of two pictures from second a to b. */
export function colour(p, q, a = 0, b = 1e9, down = 50) {
  p = p.slice(Math.floor(a * 50), Math.floor(b * 50)); q = q.slice(Math.floor(a * 50), Math.floor(b * 50))
  let most = -Infinity, sum = 0, n = 0; for (const x of [p, q]) for (const row of x) for (const v of row) if (v > most) most = v
  const floor = most - down; p.forEach((row, i) => row.forEach((v, k) => { const w = q[i][k]; if (Math.max(v, w) > floor) { sum += Math.abs(Math.max(v, floor) - Math.max(w, floor)); n++ } }))
  return n ? sum / n : 0
}
const weigh = x => { let y = x; for (const [b0, b1, b2, a1, a2] of [[1.53512485958697, -2.69169618940638, 1.19839281085285, -1.69065929318241, 0.73248077421585], [1, -2, 1, -1.99004745483398, 0.99007225036621]]) { let x1 = 0, x2 = 0, y1 = 0, y2 = 0; y = y.map(v => { const o = b0 * v + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2; x2 = x1; x1 = v; y2 = y1; y1 = o; return o }) } return y }
/** LUFS from second a to b. */
export const lufs = (pair, a = 0, b = pair[0].length / SR) => -0.691 + 10 * Math.log10(pair.reduce((s, c) => { const y = weigh(c).subarray(Math.round(a * SR), Math.round(b * SR)); let e = 0; for (const v of y) e += v * v; return s + e / y.length }, 0) + 1e-14)

export const presetsOf = slug => { const all = JSON.parse(fs.readFileSync(new URL(`../${slug}/presets.json`, import.meta.url))).presets; return all.map(p => ({ ...p, place: all.filter(x => x.group === p.group).indexOf(p) + 1 })) }
/** What a finger or wheel does: from second a to b it goes to its end and stays there. Every finger lands in the middle of its pad. */
const MOVES = { press: (d, x, c) => d.press(Math.round(127 * x), c), light: (d, x, c) => d.press(Math.round(32 * x), c), half: (d, x, c) => d.press(Math.round(64 * x), c), up: (d, x, c) => d.slide(Math.round(64 + 63 * x), c), down: (d, x, c) => d.slide(Math.round(64 - 64 * x), c), side: (d, x, c) => d.bend(x, c), strip: (d, x) => d.bend(2 * x), wheel: (d, x) => d.cc(1, Math.round(127 * x)) }
/** Plays keys, each with a finger of its own, with a move or without one. set: a preset and controls. */
export function perform(slug, { preset, set = {}, keys = [60], velocity = 90, move, from = 0.4, to = 0.6, hold = 1.6, seconds = hold } = {}) {
  const d = new Hands(slug); if (preset) d.set(preset.group, preset.place); for (const [k, v] of Object.entries(set)) d.set(k, d.params[k].spec.parameter_enum?.includes(v) ? d.params[k].spec.parameter_enum.indexOf(v) : v)
  d.run(0.2); keys.forEach((k, i) => d.slide(64, i + 1).press(0, i + 1).bend(0, i + 1).down(k, velocity, i + 1))
  const parts = [], go = s => parts.push(d.run(s)); go(from)
  for (let i = 1, n = Math.round((to - from) / 0.01); i <= n; i++) { if (move) keys.forEach((_, c) => MOVES[move](d, i / n, c + 1)); go(0.01) }
  go(hold - to); if (seconds > hold) { keys.forEach((k, i) => d.up(k, i + 1)); go(seconds - hold) }
  return Object.assign([0, 1].map(c => { const y = new Float64Array(Math.round(seconds * SR)); let at = 0; for (const p of parts) { y.set(p[c].subarray(0, y.length - at), at); at += p[c].length } return y }), { device: d })
}
/** { press: { colour, level, peak }, up: ..., rest: LUFS } of the moves asked for. early: 60 ms after the blow, for sounds that die away. */
export function feel(slug, { moves = ['press', 'up', 'down', 'wheel'], early = false, window, ...how } = {}) {
  const time = early ? { from: 0.06, to: 0.2, hold: 1.2 } : {}, o = { ...time, ...how }, [a, b] = window ?? (early ? [0.06, 1.2] : [o.to ?? 0.6, o.hold ?? 1.6]), still = perform(slug, o), p = picture(still), out = { rest: lufs(still, a, b), peak: Math.max(...still.map(c => c.reduce((m, v) => Math.max(m, Math.abs(v)), 0))) }
  for (const move of moves) { const y = perform(slug, { ...o, move }); out[move] = { colour: colour(p, picture(y), a, b), level: lufs(y, a, b) - out.rest, peak: Math.max(...y.map(c => c.reduce((m, v) => Math.max(m, Math.abs(v)), 0))) } }
  return out
}
export const say = f => Object.entries(f).filter(([, v]) => typeof v === 'object').map(([k, v]) => `${k} ${v.colour.toFixed(1)}/${v.level >= 0 ? '+' : ''}${v.level.toFixed(1)}`).join('  ')

/**
 * The rule for a gesture on the device as it opens and in every preset: every finger that is led somewhere is heard, and none is a volume control.
 * least: dB of colour that each move must bring. most: LU that it may add. waive: { preset: [moves] } for sounds that are made around one of them.
 * how(preset): keys and times of perform() for this one. Returns the faults, and one line for each sound.
 */
export function rule(slug, { least = { press: 3, up: 3, down: 3, wheel: 3 }, most = { press: 6, up: 6, down: 6, wheel: 3 }, waive = {}, how = () => ({}) } = {}) {
  const faults = [], lines = []
  for (const preset of [undefined, ...presetsOf(slug)]) {
    const name = preset?.name ?? 'as it opens', f = feel(slug, { preset, moves: Object.keys(least), ...how(preset) }); lines.push(`${name}: ${say(f)}`)
    for (const [move, x] of Object.entries(least)) { if (waive[name]?.includes(move)) continue; if (!(f[move].colour >= x)) faults.push(`${name}: ${move} changes ${f[move].colour.toFixed(1)} dB`); if (f[move].level > most[move]) faults.push(`${name}: ${move} is ${f[move].level.toFixed(1)} LU louder`) }
  }
  return { faults, lines }
}
/** The preset menus as the eye reads them, row by row, against Push; short names that two controls share; whether Live sends MPE; whether the Set keeps the last held chord. */
export function panel(slug) {
  const { doc, entry } = open(slug), bank = entry.push_banks.find(b => b.name === 'Presets').parameters, short = entry.parameters.map(p => p.short)
  const at = boxes(doc.patcher).filter(b => b.presentation && bank.includes(b.saved_attribute_attributes?.valueof?.parameter_longname)).sort((a, b) => a.presentation_rect[1] - b.presentation_rect[1] || a.presentation_rect[0] - b.presentation_rect[0]).map(b => b.saved_attribute_attributes.valueof.parameter_longname)
  return { seen: at, bank, twice: short.filter((s, i) => short.indexOf(s) !== i), mpe: doc.patcher.is_mpe, keeps: boxes(doc.patcher).find(b => b.varname === 'script').saved_object_attributes?.parameter_enable }
}
