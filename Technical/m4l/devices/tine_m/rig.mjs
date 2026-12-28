// The whole built device for the tests. The shared simulator (js_harness/patch.mjs) does not know two things this device needs: a message for
// one voice of poly~ ("target 3"), and a gen~ behind poly~. Both are added here, and a fast way to run one voice and the bus by themselves.
import { Patch } from '../../js_harness/patch.mjs'
import { compile, parse } from '../../genexpr/genexpr.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'

export class Rig extends Patch {
  constructor(device = 'tine_m', options = {}) {
    super(device, { ...options, load: false })
    const n = this.poly, all = n.in; let target = 0
    n.in = a => {
      if (a[0] === 'target') { target = a[1]; if (!(target >= 0 && target <= n.voices.length)) throw new Error(`poly~ has no voice ${target}`); if (!target) all(a) }
      else if (!target) all(a)
      else { const v = n.voices[target - 1]; v.emit(v.find('in').find(x => x.box.text === 'in 1'), 0, a) }
    }
    this.bus = this.find('gen~').find(x => x.box.varname === 'bus')
    this.looks = 0
    // What each gen~ was last told, for the tests: dsp.told.
    for (const { dsp } of [this.bus, ...n.voices]) { const { set } = dsp; dsp.told = {}; dsp.set = (k, v) => { dsp.told[k] = v; return set(k, v) } }
    for (const { node, value } of Object.values(this.params)) this.emit(node, 0, [value])
    for (const d of this.find('live.thisdevice')) this.emit(d, 0, ['bang'])
    this.clock.advance(100)
  }
  down(key, velocity = 100, ch = 0) { this.send(0x90 | ch, key, velocity); return this }
  up(key, ch = 0) { this.send(0x80 | ch, key, 64); return this }
  press(x, ch = 0) { this.send(0xd0 | ch, x); return this }
  cc(n, x, ch = 0) { this.send(0xb0 | ch, n, x); return this }
  /** Bend in semitones: 2 at most on channel 1, 48 on the others. */
  bend(st, ch = 0) { const v = Math.max(0, Math.min(16383, Math.round(8192 + 8192 * st / (ch ? 48 : 2)))); this.send(0xe0 | ch, v & 127, v >> 7); return this }
  get playing() { return this.poly.voices.filter(v => !v.muted).length }
  /** Seconds of sound, as [left, right]. `dry` is what the keys gave before the bus. */
  run(seconds, block = 64) {
    const n = Math.round(seconds * this.sr), out = [new Float64Array(n), new Float64Array(n)], dry = this.dry = [new Float64Array(n), new Float64Array(n)]
    this.ran ??= 0; this.worked ??= 0
    for (let i = 0; i < n; i += block) {
      const m = Math.min(block, n - i)
      this.clock.advance(1000 * m / this.sr); this.worked += m
      for (const v of this.poly.voices) {
        if (v.muted) continue
        this.ran += m
        const y = v.dsp.process([], m); for (const c of [0, 1]) for (let k = 0; k < m; k++) dry[c][i + k] += y[c][k]
        for (const s of v.find('snapshot~')) s.sample(y[2][m - 1])
      }
      const z = this.bus.dsp.process(dry.map(d => d.subarray(i, i + m)), m)
      for (const c of [0, 1]) out[c].set(z[c], i)
      this.looks += m
      if (this.looks >= 0.033 * this.sr) { this.looks = 0; for (const c of [2, 3]) for (const [s] of this.bus.out[c]) s.sample(z[c][m - 1]) }
    }
    return out
  }
}
const files = () => open('tine_m')
export const voiceCode = () => boxes(boxes(JSON.parse(Object.entries(files().files).find(([n]) => n.endsWith('.maxpat'))[1]).patcher).find(b => b.varname === 'dsp').patcher).find(b => b.maxclass === 'codebox').code
export const busCode = () => boxes(boxes(files().doc.patcher).find(b => b.varname === 'bus').patcher).find(b => b.maxclass === 'codebox').code
let count = 0
/** One voice without a patch around it. run() gives the pickup signal at twice the sample rate. */
export function key(params = {}, { sr = 48000, code = voiceCode() } = {}) {
  const d = compile(code, { sr, params })
  return Object.assign(d, {
    on(k, v = 100) { d.set('pitch', k); d.set('velocity', v); d.set('strike', ++count); return d },
    off() { d.set('velocity', 0); return d },
    run(s) { const [a, b, e] = d.process([], Math.round(s * sr)), y = new Float64Array(2 * a.length); for (let i = 0; i < a.length; i++) { y[2 * i] = a[i]; y[2 * i + 1] = b[i] } d.loud = e; return y },
  })
}
/**
 * Arithmetic of one sample, counted in the syntax tree, functions and both sides of every ?: included. An `if` counts as often as
 * `share(condition)` says it runs. Sines, exponentials, roots of any order and divisions are counted apart because they cost much more.
 */
export function operations(code, share = () => 1) {
  const ast = parse(code), funcs = new Map(ast.funcs.map(f => [f.name, f])), dear = new Set('sin cos tan tanh exp exp2 log pow mtof dbtoa cycle'.split(' ')), n = { plain: 0, divide: 0, dear: 0 }
  const src = e => e.k === 'id' ? e.name : e.k === 'num' ? e.v : e.k === 'bin' ? `${src(e.a)} ${e.op} ${src(e.b)}` : e.k === 'call' ? `${e.name}()` : e.k
  const go = (e, w) => {
    if (!e || typeof e !== 'object') return
    if (Array.isArray(e)) return e.forEach(x => go(x, w))
    if (e.k === 'if') { go(e.c, w); const s = share(src(e.c)); go(e.a, w * s); return go(e.b, w * (1 - s)) }
    if (e.k === 'bin') { if (e.op === '/' && !(e.b.k === 'num')) n.divide += w; else if (e.op === '%') n.divide += w; else n.plain += w }
    else if (e.k === 'un' || e.k === 'cond') n.plain += w
    else if (e.k === 'call') { const f = funcs.get(e.name); if (f) go(f.body, w); else if (dear.has(e.name)) n.dear += w; else if (e.name === 'sqrt') n.divide += w; else n.plain += w }
    else if (e.k === 'method') n.plain += 4 * w
    for (const [k, v] of Object.entries(e)) if (k !== 'pos' && v && typeof v === 'object' && k !== 'named') go(v, w)
  }
  go(ast.body, 1)
  return { ...n, weighed: n.plain + 5 * n.divide + 15 * n.dear }
}
