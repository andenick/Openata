// The module for notes and fingers (builder/voices.js), tested in the built fixture "fingers" from MIDI byte to gen~ Param. The model below says
// what must sound after every single message. It is written apart from the module and in another way: a list of notes, no voices, no messages.
// One test plants faults in the module and checks that this file notices each one.
import { test } from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { Patch } from '../../js_harness/patch.mjs'
import { ROOT, boxes, open } from '../../js_harness/amxd.mjs'

const CHORD = [[0], [0, 12], [0, 7], [0, 7, 12], [0, 4, 7], [0, 3, 7], [0, 2, 7], [0, 5, 7], [0, 3, 6], [0, 4, 8], [0, 4, 7, 9], [0, 3, 7, 9], [0, 4, 7, 11], [0, 3, 7, 10], [0, 4, 7, 10], [0, 4, 7, 11, 14], [0, 3, 7, 10, 14], [0, 4, 7, 10, 14]]
const random = s => () => { s = Math.imul(s ^ (s >>> 15), s | 1); s ^= s + Math.imul(s ^ (s >>> 7), s | 61); return ((s ^ (s >>> 14)) >>> 0) / 4294967296 }
const range = (n, f = i => i) => Array.from({ length: n }, (_, i) => f(i)), count = { checks: 0, events: 0, notes: 0, stolen: 0 }
const built = open('fingers')

/** The fixture with any number of voices. `fault` is [text, other text] to break the script with. */
function make(voices = 16, { fault, params = {} } = {}) {
  const doc = structuredClone(built.doc)
  for (const b of boxes(doc.patcher)) {
    if (b.text?.startsWith('poly~')) b.text = b.text.replace(/ \d+$/, ` ${voices}`)
    if (b.varname === 'script') { b.code = b.code.replace(/VOICES = \d+/, `VOICES = ${voices}`); if (fault) { assert.ok(b.code.includes(fault[0]), `the module has no "${fault[0]}" any more`); b.code = b.code.replace(...fault) } }
  }
  const p = new Patch({ doc, files: built.files })
  p.heard = p.poly.voices.map(v => { const h = { pitch: 0, velocity: 0, strikes: 0, bend: 0, bright: 0, swell: 0, flick: 0 }, set = v.dsp.set; v.dsp.set = (k, x) => { if (k === 'strike') h.strikes++; else h[k] = x; return set(k, x) }; return h })
  p.common = {}; for (const [n, g] of [['bus', p.behind], ['shared', p.shared]]) { const set = g.dsp.set; p.common[n] = {}; g.dsp.set = (k, x) => { p.common[n][k] = x; return set(k, x) } }
  for (const [k, v] of Object.entries(params)) p.set(k, v)
  return p
}
const near = (a, b) => Math.abs(a - b) < 1e-9
const row = h => [h.pitch, h.bend, h.bright, h.swell], order = (a, b) => { for (let i = 0; i < a.length; i++) if (!near(a[i], b[i])) return a[i] - b[i]; return 0 }
const sounding = p => p.heard.filter(h => h.velocity > 0)
/** What the voices hear must be what the model says, note for note. */
function same(p, model, what) {
  const a = sounding(p).map(row).sort(order), b = model.sounding().sort(order), blows = p.heard.reduce((n, h) => n + h.strikes, 0)
  count.checks++
  if (blows !== model.blows) assert.fail(`${what}: ${blows} blows, should be ${model.blows}`)
  if (a.length !== b.length || a.some((x, i) => x.some((v, k) => !near(v, b[i][k])))) assert.fail(`${what}: pitch, bend, bright, swell\n heard ${JSON.stringify(a)}\n right ${JSON.stringify(b)}`)
}

/** Fingers, pedals, chords and one-voice playing, said once more. */
class Model {
  constructor(p) { this.p = p; this.t = p.clock.now; this.notes = []; this.waiting = []; this.keys = []; this.pedal = this.middle = false; this.wheel = 0; this.born = 0; this.blows = 0; this.poly = {}; this.ch = range(16, () => ({ press: 0, slide: 0, bend: 0 })); this.lower = 15; this.reach = range(16, c => c ? 48 : 2) }
  v(id) { return this.p.params[id].value }
  lead(c) { return c >= 1 && c <= this.lower ? 0 : c }
  /** The finger's own part, read while it is down and kept afterwards. */
  read(n) { const alone = this.lead(n.c) !== n.c, c = this.ch[n.c]; n.own = alone ? { press: c.press, slide: c.slide, side: c.bend * this.reach[n.c] } : { press: 0, slide: 0, side: 0 } }
  sounding() {
    return this.notes.map(n => {
      const all = this.ch[this.lead(n.c)], sum = [0, 0, 0, 0, 0]                                        // off, pitch, bright, swell, shake
      const said = { press: n.finger ? Math.max(this.poly[n.c * 128 + n.k] ?? 0, n.own.press, all.press) : 0, slide: Math.max(n.own.slide, all.slide), side: n.own.side, strip: all.bend, wheel: this.wheel, lift: 0 }
      for (const [s, x] of Object.entries(said)) {
        const to = this.v(`${s}_to`), amount = this.v(`${s}_amt`) / 100, full = s === 'side' ? Math.max(-1, Math.min(1, x / 2)) : x, shaped = Math.sign(full) * Math.abs(full) ** (4 ** (this.v(`${s}_curve`) / 100)) * amount
        sum[to] += to !== 1 ? shaped : s === 'side' ? x * amount : s === 'strip' ? x * this.reach[this.lead(n.c)] * amount : 12 * shaped
      }
      const cut = x => Math.max(-1, Math.min(1, x)); return [n.pitch, sum[1], cut(sum[2]), cut(sum[3])]
    })
  }
  group(k) {
    const last = this.v('chord') === 18, steps = last ? this.last ?? [0] : CHORD[this.v('chord')], open = this.v('spread'), out = steps.map((s, i) => k + s + (i && open ? (open === 1 ? [0, 12] : [12, 24])[i % 2] : 0))
    return [...new Set(out.filter(x => x < 128))].sort((a, b) => a - b)
  }
  start(c, k, pitch, vel) {
    let n = this.notes.find(x => x.pitch === pitch && x.finger && x.k === k && x.c === c)
    if (!n) { const kept = this.notes.filter(x => x.pitch === pitch && !x.finger).sort((a, b) => a.born - b.born)[0]; n = { caught: kept?.caught ?? false }; if (kept) this.notes = this.notes.filter(x => x !== kept); this.notes.push(n) }
    Object.assign(n, { c, k, pitch, vel, finger: true, born: ++this.born }); this.read(n); this.blows++; count.notes++; return n
  }
  on(c, k, vel) {
    this.keys = this.keys.filter(x => x.c !== c || x.k !== k); this.keys.push({ c, k, vel }); delete this.poly[c * 128 + k]
    if (this.v('mode')) return this.one(true)
    const g = this.group(k), strum = this.v('strum'), line = strum < 0 ? [...g].reverse() : g
    this.waiting = this.waiting.filter(w => w.c !== c || w.k !== k); this.notes = this.notes.filter(n => !(n.finger && n.c === c && n.k === k && !g.includes(n.pitch)))
    line.forEach((pitch, i) => { const late = Math.abs(strum) * i; if (late < 1) this.start(c, k, pitch, vel); else this.waiting.push({ at: this.t + late, c, k, pitch, vel, down: true }) })
    if (this.keys.length > 1 && this.v('chord') !== 18) { const low = Math.min(...this.keys.map(x => x.k)); this.together = [...new Set(this.keys.map(x => x.k - low))].sort((a, b) => a - b).slice(0, 16) }
  }
  off(c, k) {
    this.keys = this.keys.filter(x => x.c !== c || x.k !== k)
    if (this.v('mode')) { const n = this.notes.find(x => x.finger && x.c === c && x.k === k); if (n && this.keys.length) return this.one(false); if (n) this.leave(n) }
    else {
      for (const w of this.waiting) if (w.down && w.c === c && w.k === k) { w.down = false; this.read(w) }
      if (!this.pedal) this.waiting = this.waiting.filter(w => w.down)
      for (const n of this.notes.filter(x => x.finger && x.c === c && x.k === k)) this.leave(n)
    }
    delete this.poly[c * 128 + k]
  }
  leave(n) { n.finger = false; if (!this.pedal && !n.caught) this.notes = this.notes.filter(x => x !== n) }
  /** One voice: which key it plays now. */
  one(blow) {
    const by = this.v('priority'), l = [...this.keys].reverse(), k = by ? l.reduce((a, b) => (by === 1 ? b.k < a.k : b.k > a.k) ? b : a) : l[0], was = this.notes[0]
    if (blow && k !== l[0]) return
    if (blow && !(this.v('mode') === 2 && was?.finger && l.length > 1)) this.blows++
    this.notes = [{ ...k, pitch: k.k, finger: true, born: ++this.born, caught: was?.pitch === k.k ? was.caught : false }]; this.read(this.notes[0])
  }
  sustain(on) { this.pedal = on; if (!on) { this.waiting = this.waiting.filter(w => w.down); this.notes = this.notes.filter(n => n.finger || n.caught) } }
  sostenuto(on) { if (on === this.middle) return; this.middle = on; for (const n of this.notes) n.caught = on && n.finger; if (!on) this.notes = this.notes.filter(n => n.finger || this.pedal) }
  rest() { this.notes = []; this.waiting = []; this.keys = [] }
  end() { this.rest(); this.pedal = this.middle = false; this.wheel = 0; this.poly = {}; for (const c of this.ch) Object.assign(c, { press: 0, slide: 0, bend: 0 }) }
  go(ms) {
    const until = this.t + ms
    for (;;) {
      const w = this.waiting.filter(x => x.at <= until).sort((a, b) => a.at - b.at)[0]
      if (!w) break
      this.waiting = this.waiting.filter(x => x !== w); this.t = w.at
      const n = this.start(w.c, w.k, w.pitch, w.vel)
      if (!w.down) { n.own = w.own; this.leave(n) }
    }
    this.t = until
  }
}

/** Plays the device and the model together, and compares them after every message. */
class Hands {
  constructor(voices, o) { this.p = make(voices, o); this.m = new Model(this.p); this.few = voices < 64 }
  say(what, bytes, f) { if (this.p.on) f?.(); this.p.send(...bytes); count.events++; if (!this.few) same(this.p, this.m, what); return this }
  on(c, k, v = 100) { return this.say(`key ${k} down on channel ${c + 1}`, [0x90 | c, k, v], () => this.m.on(c, k, v)) }
  off(c, k, v = 64) { return this.say(`key ${k} up on channel ${c + 1}`, v ? [0x80 | c, k, v] : [0x90 | c, k, 0], () => this.m.off(c, k)) }
  touch(f) { const { m } = this; f(); for (const n of m.notes) if (n.finger) m.read(n) }
  press(c, x) { return this.say(`pressure ${x} on channel ${c + 1}`, [0xd0 | c, x], () => this.touch(() => { this.m.ch[c].press = x / 127 })) }
  poly(c, k, x) { return this.say(`pressure ${x} on key ${k}, channel ${c + 1}`, [0xa0 | c, k, x], () => { this.m.poly[c * 128 + k] = x / 127 }) }
  slide(c, x) { return this.say(`slide ${x} on channel ${c + 1}`, [0xb0 | c, 74, x], () => this.touch(() => { this.m.ch[c].slide = x / 127 })) }
  bend(c, x) { return this.say(`bend ${x} on channel ${c + 1}`, [0xe0 | c, x + 8192 & 127, x + 8192 >> 7], () => this.touch(() => { this.m.ch[c].bend = x > 0 ? x / 8191 : x / 8192 })) }
  wheel(x) { return this.say(`wheel ${x}`, [0xb0, 1, x], () => { this.m.wheel = x / 127 }) }
  sustain(on) { return this.say(`sustain ${on}`, [0xb0, 64, on ? 127 : 0], () => this.m.sustain(on)) }
  sostenuto(on) { return this.say(`sostenuto ${on}`, [0xb0, 66, on ? 127 : 0], () => this.m.sostenuto(on)) }
  reach(c, st) { return this.say(`range ${st} on channel ${c + 1}`, [0xb0 | c, 101, 0, 100, 0, 6, st, 101, 127, 100, 127], () => this.touch(() => { for (let i = 0; i < 16; i++) if (i === c || (this.m.lead(c) !== c && this.m.lead(i) === 0 && i)) this.m.reach[i] = st })) }
  zone(n) { return this.say(`MPE with ${n} channels`, [0xb0, 101, 0, 100, 6, 6, n], () => { this.m.end(); this.m.lower = n; this.m.reach = range(16, c => this.m.lead(c) === c ? 2 : 48) }) }
  silence() { return this.say('all notes off', [0xb0, 123, 0], () => this.m.end()) }
  set(id, x) { this.p.set(id, x); if (id === 'mode' && this.was !== x) { this.was = x; this.m.rest() } if (id === 'chord') { if (x === 18 && this.chord !== 18 && this.m.together) this.m.last = this.m.together; this.chord = x } if (!this.few) same(this.p, this.m, `${id} ${x}`); return this }
  power(on) { this.p.power(on); this.m.end(); if (!this.few) same(this.p, this.m, `power ${on}`); return this }
  wait(ms) { this.p.clock.advance(ms); this.m.go(ms); if (!this.few) same(this.p, this.m, `${ms} ms later`); return this }
}

/** Presses n keys, moves every finger in every way, and lets go. After each message every voice is compared. */
function hold(n, channels, voices, o) {
  const h = new Hands(voices, o), at = i => channels[i % channels.length], keys = range(n, i => [at(i), 30 + i]), before = count.checks
  keys.forEach(([c, k], i) => h.on(c, k, 60 + i))
  const now = () => sounding(h.p).map(x => x.pitch)
  if (n > voices) { count.stolen += n - voices; assert.equal(now().length, voices); assert.ok(now().includes(30) || voices < 2, 'the lowest note was taken'); assert.deepEqual([...now()].sort((a, b) => a - b), [30, ...range(voices - 1, i => 30 + n - voices + 1 + i)], 'the quietest must go') }
  else assert.equal(now().length, n)
  if (voices >= n && !h.few) {
    for (const c of new Set(channels)) { h.press(c, 40 + c).slide(c, 90 - c).bend(c, 300 * (c + 1)); h.bend(c, -200 * (c + 1)) }
    for (const [c, k] of keys) h.poly(c, k, 50 + (k % 70))
    h.bend(0, 4000).press(0, 100).slide(0, 77).wheel(60)
    const struck = h.p.heard.map(x => x.strikes); h.bend(0, 0).press(0, 0).slide(0, 0); assert.deepEqual(h.p.heard.map(x => x.strikes), struck, 'a finger that moves strikes nothing')
  }
  for (const [c, k] of keys) h.off(c, k)
  assert.equal(sounding(h.p).length, 0, 'something hangs'); assert.deepEqual(h.p.errors(), [])
  return count.checks - before
}
const SIZES = [1, 5, 10, 16, 20, 32, 64], CHANNELS = { 'channel 1 without MPE': [0], '1 channel': [1], '5 channels': [1, 2, 3, 4, 5], '15 channels': range(15, i => i + 1) }
for (const [name, channels] of Object.entries(CHANNELS)) test(`chords of ${SIZES.join(', ')} notes on ${name}: every gesture reaches its own notes and no other`, () => {
  let n = 0; for (const size of SIZES) { n += hold(size, channels, 64); hold(size, channels, 16) }
  console.log(`# ${name}: ${n} comparisons of all voices`)
})

test('added notes follow the finger of the key that made them, and end with it', () => {
  let n = 0
  for (let chord = 0; chord < CHORD.length; chord++) for (const spread of [0, 1, 2]) {
    const h = new Hands(64, { params: { chord, spread } })
    h.on(1, 48).on(2, 55).press(1, 80).bend(1, 170).slide(2, 100).bend(2, -340).poly(2, 55, 90)
    assert.equal(sounding(h.p).length, 2 * CHORD[chord].length); n += sounding(h.p).length
    h.off(1, 48); assert.equal(sounding(h.p).length, CHORD[chord].length); h.off(2, 55); assert.equal(sounding(h.p).length, 0)
  }
  console.log(`# ${n} notes from 108 keys`)
  const top = new Hands(64, { params: { chord: 15 } }); top.on(0, 120); assert.deepEqual(sounding(top.p).map(x => x.pitch).sort((a, b) => a - b), [120, 124, 127], 'above key 127 there is nothing')
})
test('Last Held plays the keys that were last down together, and Live keeps them in the Set', () => {
  const h = new Hands(64); for (const k of [52, 57, 60, 67]) h.on(0, k); for (const k of [52, 57, 60, 67]) h.off(0, k)
  h.set('chord', 18).on(0, 40); assert.deepEqual(sounding(h.p).map(x => x.pitch).sort(), [40, 45, 48, 55]); h.off(0, 40)
  const script = h.p.find('v8.codebox').find(x => x.box.varname === 'script'), kept = script.script.g.getvalueof(); assert.deepEqual([...kept], [0, 5, 8, 15]); assert.equal(script.box.parameter_enable ?? script.box.saved_object_attributes.parameter_enable, 1)
  const again = make(64, { params: { chord: 18 } }), g = again.find('v8.codebox').find(x => x.box.varname === 'script').script; g.receive(['setvalueof', ...kept]); again.send(0x90, 50, 90); assert.equal(sounding(again).length, 4)
  g.receive(['setvalueof', 3, 'x']); g.receive(['setvalueof', 0, 200]); again.send(0x80, 50, 0, 0x90, 51, 90); assert.equal(sounding(again).length, 4, 'nonsense in a Set changes nothing')
})
function strummed(o) {
  for (const strum of [40, -40]) {
    const h = new Hands(64, { ...o, params: { chord: 15, strum } }), seen = []; h.on(0, 48); for (let i = 0; i < 6; i++) { seen.push(sounding(h.p).map(x => x.pitch)); h.wait(40) }
    assert.deepEqual(seen.map(x => x.length), [1, 2, 3, 4, 5, 5]); assert.equal(seen[0][0], strum > 0 ? 48 : 62); h.off(0, 48); assert.equal(sounding(h.p).length, 0)
    h.on(0, 48).wait(50).off(0, 48).wait(500); assert.equal(sounding(h.p).length, 0, 'let go early')
    h.sustain(true).on(0, 48).off(0, 48).wait(500); assert.equal(sounding(h.p).length, 5, 'the pedal is down'); h.sustain(false); assert.equal(sounding(h.p).length, 0)
    h.sustain(true).on(1, 48).bend(1, 200).slide(1, 42).off(1, 48).bend(1, -200).slide(1, 90).wait(500).sustain(false)
    h.sustain(true).on(0, 48).off(0, 48).wait(60).sustain(false).wait(500); assert.equal(sounding(h.p).length, 0, 'the pedal goes up too early')
    h.on(0, 48).wait(50).silence().wait(500); assert.equal(sounding(h.p).length, 0, 'panic'); h.on(0, 48).wait(50).power(false).wait(500); assert.equal(sounding(h.p).length, 0, 'power off')
  }
}
test('strum: notes come one after another, up or down; let go early and the rest stays away; the pedal keeps it', () => strummed())
test('order within one instant: what a finger says before its note counts from the start, what follows counts at once', () => {
  const h = new Hands(64), t = h.p.clock.now
  h.bend(3, 1000).slide(3, 90).press(3, 20).on(3, 60).press(3, 60).off(3, 60).on(3, 60).off(3, 60, 0).on(3, 60, 10).on(3, 60, 20); assert.equal(sounding(h.p).length, 1); h.off(3, 60); assert.equal(sounding(h.p).length, 0)
  // The voice must hear the gesture before the blow, or the note begins with the finger of the note before.
  const v = h.p.poly.voices.map(x => x.dsp), log = []; v.forEach((d, i) => { const { set } = d; d.set = (k, x) => { log.push([i, k, x]); return set(k, x) } })
  h.slide(3, 10); assert.equal(log.length, 0, 'nobody holds it'); h.on(3, 60); const names = log.map(l => l[1]); assert.ok(names.indexOf('bright') < names.indexOf('strike') && names.includes('bright')); assert.equal(h.p.clock.now, t)
  // The pressure of a note that has ended, and the bend of the next finger on its channel, do not reach what still rings.
  h.off(3, 60); log.length = 0; h.press(3, 0).bend(3, -4000); assert.equal(log.length, 0)
})
/** The chord changes while a key is down, and the key is struck again. */
function changing(o) { const h = new Hands(64, o); h.set('chord', 5).on(0, 48).set('chord', 4).on(0, 48).set('chord', 0).on(0, 48); assert.equal(sounding(h.p).length, 1); h.off(0, 48) }
test('repeated notes: one key keeps one voice, two fingers on one pitch are two notes', () => {
  const h = new Hands(16); for (let i = 0; i < 100; i++) { h.p.send(0x90, 60, 1 + i, ...(i % 3 ? [0x80, 60, 64] : [])) } h.p.send(0x80, 60, 64)
  assert.deepEqual(h.p.heard.map(x => x.strikes), [100, ...Array(15).fill(0)]); assert.equal(sounding(h.p).length, 0)
  changing(); const two = new Hands(64); two.on(1, 60, 50).on(2, 60, 90).press(1, 100).press(2, 5); assert.equal(sounding(two.p).length, 2); two.off(1, 60); assert.equal(sounding(two.p).length, 1); two.off(2, 60)
})
test('more notes than voices: first the one let go longest ago, then the quietest under the pedal, then the quietest; the bass stays', () => {
  const s = (...l) => { const p = make(4); p.set('press_amt', 100); for (const b of l) typeof b === 'number' ? p.clock.advance(b) : p.send(...b); return sounding(p).map(x => x.pitch).sort((a, b) => a - b) }, on = (k, v) => [0x90, k, v], off = k => [0x80, k, 64], pedal = [0xb0, 64, 127]
  assert.deepEqual(s(on(40, 10), on(50, 90), on(60, 30), on(70, 90), on(80, 90)), [40, 50, 70, 80], 'the quietest but the bass')
  assert.deepEqual(s(on(40, 90), on(50, 90), on(60, 90), on(70, 90), on(80, 90)), [40, 60, 70, 80], 'alike: the oldest')
  assert.deepEqual(s(on(40, 90), 6000, on(50, 60), on(60, 50), on(70, 55), on(80, 90)), [40, 50, 70, 80]); assert.deepEqual(s(on(30, 90), on(50, 100), 9000, on(60, 40), on(70, 40), on(80, 90)), [30, 60, 70, 80], 'loud long ago is quiet now')
  assert.deepEqual(s(pedal, on(40, 90), on(50, 90), on(60, 80), off(60), on(70, 20), on(80, 90)), [40, 50, 70, 80], 'the pedal note goes before a held one, though louder')
  const p = make(4); for (const k of [40, 50, 60, 70]) p.send(...on(k, 90)); p.send(...off(60)); p.send(...off(50)); p.send(...on(80, 90)); assert.equal(p.heard[2].pitch, 80, 'let go first, taken first'); p.send(...on(50, 90)); assert.equal(p.heard[1].strikes, 2, 'a key comes back to the voice where it still rings')
})
test('pedals: sustain keeps all, sostenuto only what was down; both together; a key struck again under the pedal', () => {
  const h = new Hands(64); h.on(0, 48).sostenuto(true).on(0, 60).off(0, 48).off(0, 60); assert.deepEqual(sounding(h.p).map(x => x.pitch), [48]); h.sustain(true).on(0, 62).off(0, 62).sostenuto(false); assert.equal(sounding(h.p).length, 2)
  h.on(0, 62).off(0, 62).on(0, 48); assert.equal(sounding(h.p).length, 2); h.sustain(false); assert.deepEqual(sounding(h.p).map(x => x.pitch), [48]); h.off(0, 48); assert.equal(sounding(h.p).length, 0)
  h.press(1, 90).sustain(true).on(1, 50).press(1, 100).bend(1, 900).off(1, 50).press(1, 0).bend(1, -5000).bend(0, 2000); assert.ok(near(sounding(h.p)[0].bend, 900 / 8191 * 48 + 2000 / 8191 * 2), 'the finger is gone, the touch strip is not'); assert.equal(sounding(h.p)[0].swell, 0)
})
test('release velocity: soft, usual and hard; 64 and keyboards that send none change nothing; it counts when the note ends', () => {
  const h = new Hands(16), end = v => { h.p.send(0x90, 60, 90, ...(v === null ? [0x90, 60, 0] : [0x80, 60, v])); return h.p.heard[0].flick }; assert.deepEqual([end(64), end(127), end(1), end(0), end(null)], [0, 1, -1, 0, 0])
  h.p.send(0xb0, 64, 127, 0x90, 60, 90, 0x80, 60, 127); assert.equal(h.p.heard[0].flick, 0); h.p.send(0xb0, 64, 0); assert.equal(h.p.heard[0].flick, 1); h.set('lift_to', 2).set('lift_amt', 50); end(127); assert.equal(h.p.heard[0].bright, 0.5)
})
test('every source reaches every goal, with amount and curve; a goal for all notes takes the strongest finger; the touch strip bends or modulates', () => {
  const src = ['press', 'slide', 'side', 'strip', 'wheel'], half = { press: h => h.press(1, 64), slide: h => h.slide(1, 64), side: h => h.bend(1, 171), strip: h => h.bend(0, 4096), wheel: h => h.wheel(64) }
  for (const s of src) for (const to of [0, 1, 2, 3, 4]) for (const curve of [-100, 0, 100]) {
    const h = new Hands(64); for (const x of src) h.set(`${x}_to`, 0); h.set(`${s}_to`, to).set(`${s}_amt`, -50).set(`${s}_curve`, curve); h.on(1, 60).on(2, 64); half[s](h)
    const x = { side: 171 / 8191 * 48 / 2, strip: 4096 / 8191 }[s] ?? 64 / 127, y = -0.5 * x ** (4 ** (curve / 100)); if (to === 4) for (const g of ['bus', 'shared']) assert.ok(near(h.p.common[g].shake, y), `${s} ${h.p.common[g].shake} ${y}`)
    if (to > 1 && to < 4) assert.ok(near(h.p.heard[0][['bright', 'swell'][to - 2]], y)); assert.equal(near(h.p.heard[1].bend, 0) && near(h.p.heard[1].bright, 0) && near(h.p.heard[1].swell, 0), to === 0 || to === 4 || ['press', 'slide', 'side'].includes(s))
  }
  const h = new Hands(64, { params: { press_to: 4 } }); h.on(1, 60).on(2, 64).press(1, 30).press(2, 90).wheel(20); assert.ok(near(h.p.common.bus.shake, 90 / 127 + 20 / 127)); h.off(2, 64); assert.ok(near(h.p.common.bus.shake, 50 / 127)); h.off(1, 60).wheel(0); assert.equal(h.p.common.shared.shake, 0)
})
test('bend range: 48 and 2 semitones, else what MPE setting and range messages say; an upper zone; nothing for a wrong channel', () => {
  const bend = (...l) => { const p = make(16); for (const b of l) p.send(...b); return p.heard[0].bend }, full = c => [0xe0 | c, 127, 127], on = c => [0x90 | c, 60, 90], rpn = (c, n, ...v) => [0xb0 | c, 101, 0, 100, n, 6, v[0], ...(v.length > 1 ? [38, v[1]] : [])]
  for (const [want, ...l] of [[48, on(1), full(1)], [2, on(0), full(0)], [2, on(1), full(0)], [50, on(1), full(0), full(1)], [24, rpn(5, 0, 24), on(1), full(1)], [12.5, rpn(0, 0, 12, 50), on(0), full(0)], [0, on(1), full(2)],
    [2, rpn(0, 6, 0), on(1), full(1)], [48, rpn(0, 6, 5), on(5), full(5)], [2, rpn(0, 6, 5), on(6), full(6)], [48, rpn(15, 6, 4), on(12), full(12)], [2, rpn(15, 6, 4), on(12), full(15)], [48, rpn(15, 6, 4), on(9), full(9)], [48, rpn(3, 6, 0), on(1), full(1)], [48, rpn(5, 0, 24), rpn(0, 6, 15), on(1), full(1)], [30, on(1), full(1), rpn(2, 0, 30)]]) assert.ok(near(bend(...l), want), `${bend(...l)} instead of ${want}: ${JSON.stringify(l)}`)
})
test('one voice: last, low and high; Mono strikes each key, Legato only the first; letting go returns to a key that is down', () => {
  for (const mode of [1, 2]) for (const [priority, seen] of [[0, [50, 60, 40, 60, 50]], [1, [50, 50, 40, 50, 50]], [2, [50, 60, 60, 60, 50]]]) {
    const h = new Hands(64, { params: { mode, priority } }); h.was = mode; const got = [], now = () => got.push(sounding(h.p)[0]?.pitch)
    h.on(1, 50); now(); h.on(2, 60); now(); h.on(3, 40); now(); h.off(3, 40); now(); h.off(2, 60); now(); assert.deepEqual(got, seen, `priority ${priority}`)
    assert.equal(h.p.heard[0].strikes, mode === 2 ? 1 : { 0: 3, 1: 2, 2: 2 }[priority]); h.off(1, 50); assert.equal(sounding(h.p).length, 0); assert.ok(h.p.heard.slice(1).every(x => !x.strikes), 'one voice')
  }
  const h = new Hands(64, { params: { mode: 2 } }); h.was = 2; h.on(1, 50).press(1, 90).on(2, 57).press(2, 10); assert.ok(near(h.p.heard[0].swell, 10 / 127)); h.off(2, 57); assert.ok(near(h.p.heard[0].swell, 90 / 127), 'back to the first finger')
  h.sustain(true).off(1, 50); assert.equal(sounding(h.p).length, 1); h.on(1, 52); assert.equal(h.p.heard[0].strikes, 2); h.off(1, 52).sustain(false); assert.equal(sounding(h.p).length, 0); h.on(1, 50).set('mode', 0); assert.equal(sounding(h.p).length, 0, 'changing the mode lets go')
  h.set('mode', 2).on(1, 54).on(2, 46).sostenuto(true).off(2, 46).off(1, 54); assert.equal(sounding(h.p).length, 0, 'the pedal caught another note'); h.sostenuto(false)
})
test('power off, delete and all notes off end every note, whatever a finger or pedal does; on again, nothing comes back', () => {
  for (const stop of [h => h.p.power(0), h => h.p.free(), h => h.p.send(0xb0, 123, 0), h => h.p.send(0xb0, 120, 0), h => h.p.send(0xb3, 64, 0, 0xb0, 123, 0)]) {
    const h = new Hands(16, { params: { chord: 15, strum: 30 } }); h.p.send(0xb0, 64, 127, 0xb0, 66, 127); for (let k = 0; k < 12; k++) h.p.send(0x90 | k, 40 + k, 90, 0xd0 | k, 100); h.p.clock.advance(70); assert.equal(sounding(h.p).length, 16)
    stop(h); assert.equal(sounding(h.p).length, 0); h.p.clock.advance(1000); assert.equal(sounding(h.p).length, 0); if (!h.p.on) h.p.power(1); assert.equal(sounding(h.p).length, 0); h.p.send(0x90, 70, 90); h.p.clock.advance(200); assert.deepEqual(sounding(h.p).map(x => x.swell), Array(5).fill(0)); h.p.send(0x80, 70, 0); assert.equal(sounding(h.p).length, 0)
  }
})

/** A minute of a careless player: keys, fingers, pedals, controls, settings, power. `wild` counts steps. */
function storm(seed, voices, o) {
  const r = random(seed * 7919), h = new Hands(voices, o), pick = l => l[Math.floor(r() * l.length)], int = n => Math.floor(r() * n), down = []
  h.chord = 0; h.was = 0
  // Without stealing the model knows every note, so chords stay small enough for 64 voices.
  for (let i = 0; i < 150; i++) {
    const q = r(), c = pick([0, 0, 1, 2, 3, 4, 9, 15])
    if (q < 0.3 && (h.few || down.length < 8)) { const k = 40 + int(24); if (h.few || h.m.notes.length < 40) { down.push([c, k]); h.on(c, k, 1 + int(127)) } }
    else if (q < 0.5 && down.length) h.off(...down.splice(int(down.length), 1)[0], pick([0, 1, 64, 127]))
    else if (q < 0.56) h.press(c, int(128)); else if (q < 0.62) h.bend(c, int(16384) - 8192); else if (q < 0.67) h.slide(c, int(128)); else if (q < 0.71) h.poly(c, down.length ? pick(down)[1] : 60, int(128)); else if (q < 0.73) h.wheel(int(128))
    else if (q < 0.76) h.sustain(r() < 0.5); else if (q < 0.78) h.sostenuto(r() < 0.5); else if (q < 0.79) h.silence(); else if (q < 0.795) h.zone(pick([0, 5, 15])); else if (q < 0.805) h.reach(c, pick([2, 12, 48, 96]))
    else if (q < 0.82) { h.power(false); if (r() < 0.5) h.wait(20); h.power(true); if (r() < 0.5) down.length = 0 }
    else if (q < 0.9) { const id = pick(['chord', 'spread', 'strum', 'mode', 'priority', ...['press', 'slide', 'side', 'strip', 'wheel'].flatMap(s => [`${s}_to`, `${s}_amt`, `${s}_curve`])]), v = h.p.params[id].spec; h.set(id, v.parameter_enum ? int(v.parameter_enum.length) : Math.round(v.parameter_mmin + r() * (v.parameter_mmax - v.parameter_mmin))) }
    else h.wait(r() * 60)
    if (h.few) {                                                      // which notes were taken is not modelled here, but nothing may sound without a reason
      const keys = new Set(h.m.notes.map(n => n.pitch)); for (const w of h.m.waiting) keys.add(w.pitch); for (const x of sounding(h.p)) if (!keys.has(x.pitch)) assert.fail(`${x.pitch} sounds without a finger or pedal`); count.checks++
    }
  }
  for (const [c, k] of down) h.off(c, k)
  h.sustain(false).sostenuto(false).wait(2000)
  const left = sounding(h.p); if (left.length) assert.fail(`${left.map(x => x.pitch)} hang after storm ${seed}`); if (h.p.errors().length) assert.fail(h.p.errors().join())
  return h
}
test('200 random storms: 100 where the model knows every note after every message, 100 with 1 to 16 voices; nothing hangs', () => {
  const from = { ...count }; for (let s = 1; s <= 100; s++) storm(s, 64); for (let s = 101; s <= 200; s++) storm(s, [1, 2, 4, 8, 16][s % 5])
  console.log(`# ${count.events - from.events} messages, ${count.notes - from.notes} notes, ${count.checks - from.checks} comparisons`)
})

const FAULTS = [
  ['Math.max(keyPress_[c * 128 + keyOf[i]]', 'Math.max(keyPress_[c * 128 + 48]', 'pressure of one key reaches the whole channel'],
  ['ownBend_[i] = alone ? chBend_[c] * range_[c] : 0', 'ownBend_[i] = alone ? chBend_[1] * range_[c] : 0', 'the wrong channel bends'], ['else if (stateOf[i] === 1 && channelOf[i] === c) own_(i);', 'else if (channelOf[i] === c) own_(i);', 'a new finger bends what the pedal holds'],
  ['finger_(i);\n  outlet(0, "target", i + 1); outlet(0, p, v);', 'outlet(0, "target", i + 1); outlet(0, p, v);', 'a note begins with the finger before'], ['if (pedal || caughtOf[i])', 'if (pedal)', 'sostenuto does nothing'],
  ['stateOf[i] === 2 && !pedal && !caughtOf[i]', 'stateOf[i] === 2 && !pedal', 'sustain up ends what sostenuto holds'], ['caughtOf[i] = on && stateOf[i] === 1 ? 1 : 0;', 'caughtOf[i] = on && stateOf[i] ? 1 : 0;', 'sostenuto catches pedal notes'],
  ['drop_(c, k, pedal ? 2 : 0);', '', 'a strum goes on after the key'], ['if (waitLive_[i] === 2) waitLive_[i] = 0;', '', 'a strum goes on after the pedal'], ['fill_(waitLive_, 0); for (i = 0; i < VOICES; i++) if (stateOf[i]) end_(i);', 'for (i = 0; i < VOICES; i++) if (stateOf[i]) end_(i);', 'a strum goes on after power off'],
  ['slot >= 0 ? waitLive_[slot] : 1', '1', 'a strummed pedal note hangs'], ['waitBend_[slot]', 'chBend_[c] * range_[c]', 'a new finger bends the rest of a strum'],
  ['waitMark_[i] !== mark', 'false', 'an old strum plays a new note'], ['&& !within_(pitchOf[j], n)) end_(j);', '&& false) end_(j);', 'notes of the old chord hang'], ['status_ = 0; first_ = -1; panic(); }', 'status_ = 0; first_ = -1; }', 'power off leaves notes'],
  ['if (held) slide_(chosen_()); else leave_(0, x);', 'leave_(0, x);', 'one voice forgets the other keys'], ['P.priority === 1 ? heldKey[i] < heldKey[best]', 'P.priority === 1 ? heldKey[i] > heldKey[best]', 'low plays high'], ['if (other) { caughtOf[0] = 0;', 'if (false) { caughtOf[0] = 0;', 'one voice keeps the old pitch'],
  ['if (id === "mode" && value !== mode_) { finish_();', 'if (id === "mode" && value !== mode_) {', 'a change of mode leaves notes'], ['range_[i] = master_[i] === i ? 2 : 48;', 'range_[i] = 48;', 'the touch strip bends 48 semitones'], ['master_[i] === master_[c] && master_[i] !== i)) range_[i]', 'false)) range_[i]', 'the range counts for one channel only'],
  ['stateOf[i] === 1 ? Math.max(keyPress_', 'true ? Math.max(keyPress_', 'pressure stays on a pedal note'], ['if (told_[n][i] === value) return;', 'if (Math.abs(told_[n][i] - value) < 0.02) return;', 'small movements are lost'],
  ['if (aimed_ !== i) { aimed_ = i; outlet(0, "target", i + 1); }', 'if (aimed_ !== i) { aimed_ = i; outlet(0, "target", i || 1); }', 'the neighbour hears it'], ['aimed_ = -1;\n  now_', 'now_', 'the voice is not named again'], ['if (s !== 1 && (best < 0', 'if (best < 0 && (best < 0', 'a finger takes the note of another'],
  ['p = k + shape[i]', 'p = 60 + shape[i]', 'a chord stays on one key'], ['x < 0 ? -Math.pow(-x, bent_[s])', 'x < 0 ? Math.pow(-x, bent_[s])', 'half of the way is turned round'], ['else if (all) { if (master_[channelOf[i]] !== c) continue; }', 'else if (all) { if (channelOf[i] !== c) continue; }', 'the touch strip misses the fingers'],
]
test(`${FAULTS.length} faults put into the module: each is noticed`, () => {
  const missed = [], when = []
  for (const [a, b, what] of FAULTS) {
    let seen = 0, tries = 0
    for (const go of [o => hold(10, [1, 2, 3], 64, o), strummed, changing, ...range(58, s => o => storm(s + 1, 64, o))]) { tries++; try { go({ fault: [a, b] }) } catch (e) { if (/any more/.test(e.message)) throw e; seen = tries; break } }
    seen ? when.push(seen) : missed.push(what)
  }
  assert.deepEqual(missed, []); console.log(`# noticed after ${Math.min(...when)} to ${Math.max(...when)} runs of 61`)
})

const source = fs.readFileSync(`${ROOT}/builder/voices.js`, 'utf8')
test('playing makes no objects: no list, object, function or text is made in the note path, and the engine confirms it', () => {
  const rare = 'route_ list_ fill_ reals_ getvalueof setvalueof capture_ param send recall_ bang show'.split(' '), bodies = source.split(/^(?=function )/m).slice(1).map(x => [x.match(/^function (\w+)/)[1], x.split(/\n(?=\/\/ ----|\/\*\*|var |\/\/ |\w+\.)/)[0].replace(/"[^"]*"/g, '""').replace(/\/\/.*/g, '')])
  const path = bodies.filter(([n]) => !rare.includes(n)); assert.ok(path.length >= 40, `${path.length}`)
  for (const [n, b] of path) { const m = b.replace(/^function \w+/, '').match(/\bnew\b|[=(,:?]\s*[[{]|\bfunction\b|\.(concat|slice|map|filter|push|splice|forEach|join|split)\(|arguments|"" \+|\+ ""/); if (m) assert.fail(`${n} makes something: ${m[0]}`) }
  // The engine itself: how much memory 2000 messages take, with a chord on every key and 16 voices. For comparison, one small list more in every fifth message.
  const code = boxes(built.doc.patcher).find(b => b.varname === 'script').code, heap = () => process.memoryUsage().heapUsed, run = more => {
    const play = new Function('max', 'outlet', 'notifyclients', `var inlets, outlets, junk_; ${code}; param("chord", 4); bang();
      return function (n) { for (var i = 0, k = 7; i < n; i++) { k = (k * 5 + 3) % 97; heard_(144, i % 15 + 1, 30 + k % 60, 90); heard_(208, i % 15 + 1, k, 0); heard_(224, i % 15 + 1, k, 60); heard_(176, i % 15 + 1, 74, k); heard_(128, i % 15 + 1, 30 + k % 60, 64); ${more} } };`)({ time: 0 }, () => {}, () => {})
    play(20000); let least = Infinity; for (let t = 0; t < 40; t++) { const a = heap(); play(400); const b = heap(); if (b >= a) least = Math.min(least, (b - a) / 2000) }
    const t = process.hrtime.bigint(); play(40000); return [least, Number(process.hrtime.bigint() - t) / 2e8]
  }
  const [bytes, us] = run(''), [list] = run('junk_ = [k, i];'); console.log(`# ${bytes.toFixed(1)} bytes and ${us.toFixed(1)} us for each message in Node; with the list ${list.toFixed(1)} bytes`); assert.ok(bytes < 4 && list > 8, `${bytes} ${list}`)
})
