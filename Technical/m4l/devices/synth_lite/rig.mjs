// The whole built device for the tests, with what each gen~ was told and the sound of every voice before the bus, and a fast way to run one voice alone.
import { Patch } from '../../js_harness/patch.mjs'
import { compile } from '../../genexpr/genexpr.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'

const slug = 'synth_lite', gen = p => boxes(p).find(b => b.maxclass === 'codebox').code, files = () => open(slug)
const inside = name => () => gen(boxes(files().doc.patcher).find(b => b.varname === name).patcher)
export const busCode = inside('bus'), sharedCode = inside('shared')
export const voiceCode = () => gen(boxes(JSON.parse(Object.entries(files().files).find(([n]) => n.endsWith('.maxpat'))[1]).patcher).find(b => b.varname === 'dsp').patcher)

export class Rig extends Patch {
  constructor(options = {}, device = slug) {
    super(device, { ...options, load: false })
    for (const { dsp } of [this.behind, this.shared, ...this.poly.voices]) { const { set } = dsp; dsp.told = {}; dsp.set = (k, v) => { dsp.told[k] = v; return set(k, v) } }
    for (const { node, value } of Object.values(this.params)) this.emit(node, 0, [value])
    for (const d of this.find('live.thisdevice')) this.emit(d, 0, ['bang'])
    this.clock.advance(100)
  }
  down(key, velocity = 100, ch = 0) { this.send(0x90 | ch, key, velocity); return this }
  up(key, ch = 0) { this.send(0x80 | ch, key, 64); return this }
  press(x, ch = 0) { this.send(0xd0 | ch, x); return this }
  touch(key, x, ch = 0) { this.send(0xa0 | ch, key, x); return this }
  slide(x, ch = 0) { return this.cc(74, x, ch) }
  cc(n, x, ch = 0) { this.send(0xb0 | ch, n, x); return this }
  /** Bend in semitones: 2 at most on channel 1, 48 on the others. */
  bend(st, ch = 0) { const v = Math.max(0, Math.min(16383, Math.round(8192 + 8192 * st / (ch ? 48 : 2)))); this.send(0xe0 | ch, v & 127, v >> 7); return this }
  /** Picks a preset by the name in its menu. */
  choose(group, name) { const i = this.params[group].spec.parameter_enum.indexOf(name); if (i < 1) throw new Error(`no preset "${name}" in ${group}`); this.set(group, i); return this }
  get playing() { return this.poly.voices.filter(v => !v.muted).length }
  /** The voice that holds this key, and what it was told. */
  of(key) { return this.poly.voices.find(v => v.dsp.told.velocity && v.dsp.told.pitch === key) }
  /** Seconds of sound, as [left, right]. With `each`, this.each holds left + right of every voice before the bus. */
  run(seconds, { block = 64, each = false } = {}) {
    const n = Math.round(seconds * this.sr), out = [new Float64Array(n), new Float64Array(n)], { voices } = this.poly
    this.each = each ? voices.map(() => new Float64Array(n)) : null
    this.ran ??= 0; this.looks ??= 0
    for (let i = 0; i < n; i += block) {
      const m = Math.min(block, n - i), lfo = this.shared.dsp.process([], m), sum = [new Float64Array(m), new Float64Array(m)]
      this.clock.advance(1000 * m / this.sr)
      voices.forEach((v, k) => {
        if (v.muted) return
        this.ran += m
        const y = v.dsp.process(lfo, m); for (const c of [0, 1]) for (let j = 0; j < m; j++) sum[c][j] += y[c][j]
        if (each) for (let j = 0; j < m; j++) this.each[k][i + j] = y[0][j] + y[1][j]
        for (const s of v.find('snapshot~')) s.sample(y[2][m - 1])
      })
      const z = this.behind.dsp.process(sum, m); for (const c of [0, 1]) out[c].set(z[c], i)
      this.looks += m; if (this.looks >= 0.033 * this.sr) { this.looks = 0; this.look(this.behind, z) }
    }
    return out
  }
}
let count = 0
/** One voice without a patch around it. run() gives left + right, mono for a note in the middle; d.env is the envelope. */
export function note(params = {}, { sr = 48000, code = voiceCode() } = {}) {
  const d = compile(code, { sr, params })
  return Object.assign(d, {
    on(k, v = 100) { d.set('pitch', k); d.set('velocity', v); d.set('strike', ++count); return d },
    off() { d.set('velocity', 0); return d },
    run(s, lfo) { const n = Math.round(s * sr), [a, b, e] = d.process(lfo ? [lfo] : [], n); d.env = e; return a.map((x, i) => x + b[i]) },
  })
}
