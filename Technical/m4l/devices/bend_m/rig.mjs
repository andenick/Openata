// The whole built device for the tests of bend_m, hearth_m and hollow_m: raw MIDI in, sound out, and what each voice was told and gave by itself.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { Patch } from '../../js_harness/patch.mjs'
import { compile } from '../../genexpr/genexpr.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'
import * as M from '../../genexpr/measure.mjs'

export const SR = 48000, near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b} within ${tol}`)
export const below = (a, b, m = '') => assert.ok(a < b, `${m} got ${a}, expected below ${b}`)
export const hz = k => 440 * 2 ** ((k - 69) / 12), cents = (a, b) => 1200 * Math.log2(a / b), top = pair => Math.max(...pair.map(c => M.peak(c)))
/** Equal to the last bit. Not deepEqual: on two long signals that differ it runs out of memory while it writes the difference. */
export const same = (a, b, m = 'the signals differ') => assert.ok(a.length === b.length && a.every((v, i) => v === b[i]), m)
const codebox = p => boxes(p).find(b => b.maxclass === 'codebox').code
export const voiceCode = slug => codebox(boxes(JSON.parse(Object.entries(open(slug).files).find(([n]) => n.endsWith('.maxpat'))[1]).patcher).find(b => b.varname === 'dsp').patcher)
export const gen = (slug, name) => codebox(boxes(open(slug).doc.patcher).find(b => b.varname === name).patcher)

export class Rig extends Patch {
  /** set: control values that stand before the device starts, as in a saved Set. */
  constructor(slug, set = {}, options = {}) {
    super(slug, { ...options, load: false })
    for (const { dsp } of [this.behind, ...this.poly.voices]) { const { set: tell } = dsp; dsp.told = {}; dsp.set = (k, v) => { dsp.told[k] = v; return tell(k, v) } }
    for (const [k, v] of Object.entries(set)) { assert.ok(this.params[k], k); this.params[k].value = v }
    for (const { node, value } of Object.values(this.params)) this.emit(node, 0, [value])
    for (const d of this.find('live.thisdevice')) this.emit(d, 0, ['bang'])
    this.clock.advance(100)
  }
  down(key, velocity = 100, ch = 0) { this.send(0x90 | ch, key, velocity); return this }
  up(key, ch = 0, speed = 64) { this.send(0x80 | ch, key, speed); return this }
  press(x, ch = 0) { this.send(0xd0 | ch, x); return this }
  /** Pressure of one key. */
  lean(key, x, ch = 0) { this.send(0xa0 | ch, key, x); return this }
  cc(n, x, ch = 0) { this.send(0xb0 | ch, n, x); return this }
  /** Bend in semitones: 2 at most on channel 1, 48 on the others. */
  bend(st, ch = 0) { const v = Math.max(0, Math.min(16383, Math.round(8192 + 8192 * st / (ch ? 48 : 2)))); this.send(0xe0 | ch, v & 127, v >> 7); return this }
  get playing() { return this.poly.voices.filter(v => !v.muted).length }
  /** The voices that a key holds: [{ pitch, told, i }], lowest first. */
  get keys() { return this.poly.voices.map((v, i) => ({ i, pitch: v.dsp.told.pitch, told: v.dsp.told })).filter(v => v.told.velocity).sort((a, b) => a.pitch - b.pitch) }
  /** Seconds of sound, as [left, right]. each: what every voice gave before the bus is in this.each. ran counts samples times voices. */
  run(seconds, each = false, block = 64) {
    const n = Math.round(seconds * this.sr), voices = this.poly.voices, out = [new Float64Array(n), new Float64Array(n)]
    this.each = each ? voices.map(() => [new Float64Array(n), new Float64Array(n)]) : null
    this.ran ??= 0; this.looks ??= 0
    for (let i = 0; i < n; i += block) {
      const m = Math.min(block, n - i), common = this.shared ? this.shared.dsp.process([], m) : [], sum = [new Float64Array(m), new Float64Array(m)]
      this.clock.advance(1000 * m / this.sr)
      voices.forEach((v, k) => {
        if (v.muted) return
        this.ran += m
        const y = v.dsp.process(common, m); for (const c of [0, 1]) { for (let j = 0; j < m; j++) sum[c][j] += y[c][j]; if (each) this.each[k][c].set(y[c], i) }
        for (const s of v.find('snapshot~')) s.sample(y[2][m - 1])
      })
      const z = this.behind.dsp.process(sum, m); for (const c of [0, 1]) out[c].set(z[c], i)
      this.looks += m; if (this.looks >= 0.033 * this.sr) { this.looks = 0; this.look(this.behind, z) }
    }
    return out
  }
}
/** A rig that has slept: all voices muted, controls set. */
export const ready = (slug, set = {}, o = {}) => { const d = new Rig(slug, set, o); d.run(0.75); return d }

/** The preset file of a device, and where each one stands in its menu. */
export const presetsOf = slug => { const all = JSON.parse(fs.readFileSync(new URL(`../${slug}/presets.json`, import.meta.url))).presets; return all.map(p => ({ ...p, place: all.filter(x => x.group === p.group).indexOf(p) + 1 })) }
export const MENUS = ['electronic', 'hiphop', 'ambient', 'songs', 'bands'], TEN = [36, 40, 43, 48, 52, 55, 60, 64, 67, 72]
/** Loudness after ITU-R BS.1770 (48 kHz, no gate), in LUFS. */
export const loudness = pair => { const bq = (x, [b0, b1, b2, a1, a2]) => { let x1 = 0, x2 = 0, y1 = 0, y2 = 0; return x.map(v => { const y = b0 * v + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2; x2 = x1; x1 = v; y2 = y1; y1 = y; return y }) }; return -0.691 + 10 * Math.log10(pair.reduce((s, c) => s + M.rms(bq(bq(c, [1.53512485958697, -2.69169618940638, 1.19839281085285, -1.69065929318241, 0.73248077421585]), [1, -2, 1, -1.99004745483398, 0.99007225036621])) ** 2, 0)) }

/** So many keys, each with a finger of its own: pressure for each key, slide and bend for each of the 15 channels that MPE has. From the 16th on two keys
    share a channel, and with it slide and bend, as MPE prescribes. moved(i) says which fingers move. */
export function hands(slug, n, set, moved, { hold = 0.05, seconds = 0.08, wide = 3 } = {}) {
  const d = ready(slug, set), keys = Array.from({ length: n }, (_, i) => ({ key: 36 + i * (n > 12 ? 2 : 5), ch: 1 + i % 15 }))
  for (let c = 1; c < 16; c++) d.cc(74, 40, c)
  for (const { key, ch } of keys) d.down(key, 100, ch)
  d.run(hold)
  const finger = i => ({ press: (17 + 29 * i) % 128, slide: (90 + 37 * (i % 15)) % 128, bend: Math.round(8192 * ((i % 15) * 7 % 13 - 6) / 6 * wide / 48) / 8192 * 48 })
  keys.forEach(({ key, ch }, i) => { if (!moved(i)) return; const f = finger(i); d.lean(key, f.press, ch); d.cc(74, f.slide, ch); d.bend(f.bend, ch) })
  const out = d.run(seconds, true); assert.deepEqual(d.errors(), [])
  return { d, out, keys: keys.map((k, i) => ({ ...k, ...finger(i), voice: d.poly.voices.findIndex(v => v.dsp.told.pitch === k.key && v.dsp.told.velocity) })) }
}
/**
 * The proof that a finger changes only its own note. Everyone moves; nobody moves; then one at a time moves. The voice of a finger must give the same samples
 * whether the others move or not, and the voices of the others the same samples as if nobody had moved. told(finger) is what the voice must have been told.
 */
export function alone(slug, n, set, told, options) {
  const all = hands(slug, n, set, () => true, options), none = hands(slug, n, set, () => false, options), sounding = all.keys.filter(k => k.voice >= 0), kept = all.d.poly.voices.length
  assert.equal(sounding.length, Math.min(n, kept), `${n} keys on ${kept} voices`); assert.ok(sounding.some(k => k.key === 36), 'the lowest key was taken')
  for (const k of sounding) for (const [name, x] of Object.entries(told(k))) near(all.d.poly.voices[k.voice].dsp.told[name] ?? 0, x, 1e-3 * Math.max(1, Math.abs(x)), `${n} keys, key ${k.key}, ${name}`)
  let least = Infinity
  for (const c of [0, 1]) for (const k of sounding) { const a = all.d.each[k.voice][c], b = none.d.each[k.voice][c], e = M.rms(b); if (e > 1e-6) least = Math.min(least, M.rms(a.map((v, i) => v - b[i])) / e) }
  const some = n <= 4 ? sounding : [0, 0.3, 0.6, 1].map(x => sounding[Math.round(x * (sounding.length - 1))])
  for (const one of some) {
    // Keys on the same channel share slide and bend, so they move along.
    const y = hands(slug, n, set, i => all.keys[i] === one || all.keys[i].key === one.key, options)
    for (const k of sounding) for (const c of [0, 1]) if (k.key === one.key) same(y.d.each[k.voice][c], (n > 15 && all.keys.some(o => o !== one && o.ch === one.ch) ? hands(slug, n, set, i => all.keys[i].ch === one.ch, options) : all).d.each[k.voice][c], `${n} keys: key ${k.key} hears another finger`)
      else if (k.ch !== one.ch) same(y.d.each[k.voice][c], none.d.each[k.voice][c], `${n} keys: key ${k.key} hears the finger on ${one.key}`)
  }
  return { least, peak: top(all.out), sounding: sounding.length }
}
let count = 0
/** One voice without a patch around it, with what a shared gen~ gives it if there is one. */
export function voiceOf(slug, params = {}, sr = SR, code = voiceCode(slug), shared = null) {
  const d = compile(code, { sr, params }), s = shared && compile(shared, { sr })
  return Object.assign(d, { on(k, v = 100) { d.set('pitch', k); d.set('velocity', v); d.set('strike', ++count); return d }, off() { d.set('velocity', 0); return d }, run(sec) { const n = Math.round(sec * sr); return d.process(s ? s.process([], n) : [], n) } })
}
/** Arithmetic of one sample: see operations() in ../tine_m/rig.mjs. The control step of 32 samples counts as 1/32, a sound that is there as there. */
export const everySample = (code, count, extra = () => null) => count(code, c => extra(c) ?? (/struck|count/.test(c) ? 1 / 32 : /quiet|awake/.test(c) ? 1 : 0.5))
/** before.json: samples of the device as it was before. Returns the largest difference, and the first line that says where. */
export function before(slug, limit = () => 1e-9, more = {}) {
  const { cases } = JSON.parse(fs.readFileSync(new URL(`../${slug}/before.json`, import.meta.url))), worst = []
  for (const c of cases) {
    const d = new Rig(slug, { ...c.set, ...more }), y = [[], []]; d.run(0.75); let t = 0
    const go = n => { if (n > t) { const z = d.run((n - t) / SR); z.forEach((x, i) => y[i].push(x)); t = n } }
    for (const [s, k, v] of c.keys) { go(Math.round(s * SR)); v ? d.down(k, v) : d.up(k) } go(57600)
    const [l, r] = y.map(a => M.concat(...a)); let e = 0
    c.at.forEach((n, i) => { for (const [a, b] of [[l[n], c.left[i]], [r[n], c.right[i]]]) { e = Math.max(e, Math.abs(a - b)); near(a, b, limit(c), `${JSON.stringify(c.set)}, sample ${n}`) } }); worst.push(e)
  }
  return worst
}
/** What a click is: a jump of the fourth difference. */
export const rough = x => { let m = 0; for (let i = 4; i < x.length; i++) m = Math.max(m, Math.abs(x[i] - 4 * x[i - 1] + 6 * x[i - 2] - 4 * x[i - 3] + x[i - 4])); return m }
/** How late a finger arrives, in milliseconds: bend from the phase that the note has lost by the time it is there, Level from when 63 % of the way is done.
    level: place of Level in the menus. */
export function reach(slug, set, level) {
  const go = act => { const d = ready(slug, { ...set, press_to: level, press_amt: 100, press_curve: 0 }); d.down(57, 100, 1); d.run(0.5); act(d); d.run(0.5, true); return d.each[d.keys[0].i][0] }
  const rest = go(() => {}), bent = go(d => d.bend(1.5, 1)), loud = go(d => d.press(127, 1)), span = { from: 12000, to: 21600 }, [f, g] = [hz(57), hz(58.5)]
  const turns = (g - f) * 0.25 - (M.tone(bent, g, span).phase - M.tone(rest, f, span).phase) / (2 * Math.PI), gain = Array.from({ length: 100 }, (_, i) => M.rms(loud, i * 48, i * 48 + 240) / M.rms(rest, i * 48, i * 48 + 240))
  return { bend: 1000 * (turns - Math.floor(turns)) / (g - f), level: 2.5 + gain.findIndex(x => x > 2 - Math.exp(-1)), last: gain[80] }
}
/** How much louder a chord is under a full press than without, in LU: as the device opens, then in each preset. */
export const pressed = (slug, wait) => [null, ...presetsOf(slug)].map(p => {
  const go = x => { const d = ready(slug); if (p) d.set(p.group, p.place); for (const k of ['Mono', 'Legato'].includes(p?.values.mode) ? [40] : [48, 55, 60, 64]) d.down(k, 92); d.run(wait); if (x) d.press(x); d.run(0.2); return loudness(d.run(0.7)) }
  return [p?.name ?? 'as it opens', go(127) - go(0)]
})
