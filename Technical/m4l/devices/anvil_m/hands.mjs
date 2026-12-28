// Hands for the tests of four instruments on Play (anvil_m, weather_m, nettle_m, thud_m): the whole built device, played with raw MIDI on MPE channels,
// with the sound of every voice kept apart. Also the loudness of a preset and an exact count of the arithmetic.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { Patch } from '../../js_harness/patch.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'
import { parse, compile } from '../../genexpr/genexpr.mjs'
import * as M from '../../genexpr/measure.mjs'

export const SR = 48000
/** The code of one voice and of the gen~ behind all voices, from the built file. */
export const voiceCode = slug => { const p = JSON.parse(Object.entries(open(slug).files).find(([n]) => n.endsWith('.maxpat'))[1]).patcher; return boxes(boxes(p).find(b => b.varname === 'dsp').patcher).find(b => b.maxclass === 'codebox').code }
export const busCode = slug => boxes(boxes(open(slug).doc.patcher).find(b => b.varname === 'bus').patcher).find(b => b.maxclass === 'codebox').code

export class Hands extends Patch {
  constructor(slug, params = {}, options = {}) {
    super(slug, options)
    this.voices = this.poly.voices
    // told: what each voice heard last. each: the sound of each voice in the last run.
    this.voices.forEach((v, i) => {
      const { set, process } = v.dsp; v.told = {}
      v.dsp.set = (k, x) => { v.told[k] = x; return set(k, x) }
      v.dsp.process = (x, m) => { const y = process(x, m); if (this.taping) { const at = Math.round((this.clock.now - this.since) * this.sr / 1000) - m; for (const c of [0, 1]) this.each[i][c].set(y[c], at) } return y }
    })
    for (const [k, v] of Object.entries(params)) this.set(k, this.params[k].spec.parameter_enum?.includes(v) ? this.params[k].spec.parameter_enum.indexOf(v) : v)
    this.run(0.7)                                       // controls wake the voices for a moment
  }
  /** What builder/voices.js knows: stateOf, keyOf, channelOf ... */
  get script() { return this.find('v8.codebox').find(n => n.box.varname === 'script').script.g }
  down(key, velocity = 100, ch = 0) { this.send(0x90 | ch, key, velocity); return this }
  up(key, ch = 0) { this.send(0x80 | ch, key, 64); return this }
  press(x, ch = 0) { this.send(0xd0 | ch, x); return this }
  cc(n, x, ch = 0) { this.send(0xb0 | ch, n, x); return this }
  /** Up the pad, 0 to 127. */
  slide(x, ch = 0) { return this.cc(74, x, ch) }
  /** Bend in semitones: 2 at most on channel 1, 48 on the others. */
  bend(st, ch = 0) { const v = Math.max(0, Math.min(16383, Math.round(8192 + 8192 * st / (ch ? 48 : 2)))); this.send(0xe0 | ch, v & 127, v >> 7); return this }
  get playing() { return this.voices.filter(v => !v.muted).length }
  run(seconds) {
    const n = Math.round(seconds * this.sr); this.since = this.clock.now
    this.each = this.voices.map(() => [new Float64Array(n), new Float64Array(n)])
    this.taping = true; const y = this.process([], n), e = this.errors(); this.taping = false; if (e.length) throw new Error(e.join('; ')); return y
  }
}
export const top = ([l, r]) => Math.max(M.peak(l), M.peak(r))
/** Equal to the last bit. */
export const equal = (a, b) => a.length === b.length && a.every((v, i) => v === b[i])

/**
 * The proof that a finger reaches its own notes and no others. Two devices play the same n notes, each on a channel of its own as far as the 15 go. In the second
 * one finger after another moves, each differently. After every finger, exactly the voices of the channels that have moved so far may sound different.
 */
export function apart(slug, n, params, moves = ['press', 'slide', 'bend']) {
  const a = new Hands(slug, params), b = new Hands(slug, params), key = i => 40 + i * (n > 16 ? 2 : 3), ch = i => 1 + i % 15, moved = new Set(), amounts = {}
  for (const d of [a, b]) { for (let i = 0; i < n; i++) { d.slide(40, ch(i)); d.down(key(i), 60 + 2 * i, ch(i)) } d.run(0.06) }
  let right = 0, wrong = 0
  for (let c = 1; c <= Math.min(n, 15); c++) {
    const m = amounts[c] = { press: 25 + 6 * c, slide: 45 + 5 * c, bend: 0.37 * c - 2 }
    for (const k of moves) b[k](m[k], c)
    moved.add(c); a.run(0.02); b.run(0.02)
    b.voices.forEach((v, i) => { const same = [0, 1].every(s => equal(a.each[i][s], b.each[i][s])); same === !moved.has(b.script.channelOf[i]) ? right++ : wrong++ })
  }
  return { a, b, right, wrong, amounts, sounding: b.voices.filter((v, i) => b.script.stateOf[i] === 1).length }
}

/** The sound of notes without gestures against before.json, which was written from the version before this one. Returns the largest difference in dB below the peak. */
export function asBefore(slug, code) {
  const { keys: [k, v, k2, v2], cases } = JSON.parse(fs.readFileSync(new URL(`../${slug}/before.json`, import.meta.url))); let worst = 0
  for (const { params, left } of cases) {
    const e = compile(code, { params }), y = [], go = n => y.push(...e.process([], n)[0]), hit = (p, x, n) => { e.set('pitch', p); e.set('velocity', x); e.set('strike', n) }
    hit(k, v, 1); go(14400); hit(k2, v2, 2); go(14400); e.set('velocity', 0); go(9600)
    const d = Math.max(...left.map((x, i) => Math.abs(x - y[i < 8 ? 40 + 37 * i : 797 * (i - 7) + 11 * i]))) / Math.max(...left.map(Math.abs)); worst = Math.max(worst, d); assert.ok(d < 1e-8, `${JSON.stringify(params)}: ${d}`)
  }
  return M.db(worst)
}

const biquad = (x, [b0, b1, b2, a1, a2]) => { let x1 = 0, x2 = 0, y1 = 0, y2 = 0; return x.map(v => { const y = b0 * v + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2; x2 = x1; x1 = v; y2 = y1; y1 = y; return y }) }
/** Loudness of the loudest 400 ms in LUFS (ITU-R BS.1770 and EBU Tech 3341, "momentary"), at 48 kHz. Fair to short and to long sounds. */
export function loudness(pair) {
  const k = pair.map(c => biquad(biquad(c, [1.53512485958697, -2.69169618940638, 1.19839281085285, -1.69065929318241, 0.73248077421585]), [1, -2, 1, -1.99004745483398, 0.99007225036621])); let most = 0
  for (let i = 0; i + 19200 <= k[0].length; i += 4800) most = Math.max(most, k.reduce((s, c) => s + M.rms(c, i, i + 19200) ** 2, 0))
  return -0.691 + 10 * Math.log10(most)
}

const SLOW = new Set('sin cos tan exp exp2 log log2 log10 ln pow sqrt dbtoa atodb mtof ftom tanh sinh cosh atan atan2 hypot'.split(' '))
/**
 * GenExpr that counts what it really does: out4 is the number of simple operations of this sample (arithmetic, comparison, choice, memory), out5 that of slow ones
 * (sine, exponential, power, root, tangent). Both sides of every ?: count, and of an if only what runs.
 */
function counting(src) {
  const ast = parse(src), funcs = new Map(ast.funcs.map(f => [f.name, f])), known = new Map(), add = (a, b) => [a[0] + b[0], a[1] + b[1]], sum = l => l.reduce(add, [0, 0])
  const cost = e => {
    if (e.k === 'un') return add([1, 0], cost(e.a)); if (e.k === 'bin') return sum([[1, 0], cost(e.a), cost(e.b)]); if (e.k === 'cond') return sum([[1, 0], cost(e.c), cost(e.a), cost(e.b)])
    if (e.k !== 'call') return [0, 0]
    const a = sum(e.args.map(cost)); return add(a, funcs.has(e.name) ? whole(e.name) : SLOW.has(e.name) ? [0, 1] : e.name === 'clamp' || e.name === 'mix' ? [2, 0] : [1, 0])
  }
  const does = s => s.k === 'expr' ? cost(s.e) : s.k === 'assign' ? add(s.op === '=' ? [0, 0] : [1, 0], sum(s.values.map(cost))) : s.k === 'return' ? sum(s.values.map(cost)) : s.k === 'if' ? sum([cost(s.c), ...s.a.body.map(does), ...(s.b ? s.b.body.map(does) : [])]) : [0, 0]
  const whole = n => { if (!known.has(n)) known.set(n, sum(funcs.get(n).body.map(does))); return known.get(n) }
  const w = e => e.k === 'num' ? String(e.v) : e.k === 'id' ? e.name : e.k === 'str' ? JSON.stringify(e.v) : e.k === 'un' ? `(${e.op}${w(e.a)})` : e.k === 'bin' ? `(${w(e.a)} ${e.op} ${w(e.b)})` : e.k === 'cond' ? `(${w(e.c)} ? ${w(e.a)} : ${w(e.b)})` : `${e.name}(${list(e)})`
  const list = e => [...e.args.map(w), ...Object.entries(e.named).map(([k, v]) => `${k}=${w(v)}`)].join(', '), line = d => `${d.kind} ${d.name}(${list(d)});`
  const say = (s, on) => s.k === 'expr' ? w(s.e) + ';' : s.k === 'assign' ? `${s.names.join(', ')} ${s.op} ${s.values.map(w).join(', ')};` : s.k === 'return' ? `return ${s.values.map(w).join(', ')};`
    : s.k === 'if' ? `if (${w(s.c)}) {${body(s.a.body, on)}}${s.b ? ` else {${body(s.b.body, on)}}` : ''}` : `for (${say(s.init).slice(0, -1)}; ${w(s.c)}; ${say(s.step).slice(0, -1)}) {${body(s.body.body, on, add(cost(s.c), does(s.step)))}}`
  const body = (b, on, more = [0, 0]) => { const c = add(sum(b.map(s => s.k === 'if' ? cost(s.c) : does(s))), more); return (on ? `simple_ += ${c[0]}; slow_ += ${c[1]};\n` : '') + b.map(s => say(s, on)).join('\n') }
  return ast.funcs.map(f => `${f.name}(${f.params.join(', ')}) {${f.decls.map(line).join('\n')}\n${body(f.body)}}`).join('\n') + '\n' + ast.decls.map(line).join('\n') + '\nsimple_ = 0; slow_ = 0;\n' + body(ast.body, true) + '\nout4 = simple_; out5 = slow_;\n'
}
/** Mean operations of one sample, [simple, slow], from `from` to `to` seconds after a strike with these Params. */
export function load(src, params = {}, { from = 0.1, to = 0.6, input = 0, strike = true } = {}) {
  const has = compile(src).params, d = compile(counting(src), { params: Object.fromEntries(Object.entries({ ...(strike ? { pitch: 60, velocity: 100, strike: 1 } : {}), ...params }).filter(([k]) => k in has)), strict: false }), n = Math.round(to * SR), x = Float64Array.from({ length: n }, (_, i) => input * Math.sin(i / 20))
  const y = d.process([x, x], n), a = Math.round(from * SR); return [M.mean(y[3], a), M.mean(y[4], a)]
}
