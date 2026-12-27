// A small stage for real-time MIDI effects: Live's transport, tempo and scale around a built device. Used by the tests of
// deja, condition, patternarp and echoes. The patch simulator has no scheduler time and no Live Set, so both are added here:
// max.time is the simulator's clock, and LiveAPI answers "live_set" with observers. Written from the documentation, not observed.
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'

export const TICK = 1 / 16
export class Stage {
  /** first: which comes first when a key and a clock tick share an instant, 'keys' or 'tick'. live: false hides the Live API. */
  constructor(slug, { tempo = 120, first = 'keys', live = true, set = {}, lateTask = () => 0 } = {}) {
    const p = this.p = new Patch(slug, { tempo }), g = this.g = [...p.nodes.values()].find(n => n.box.varname === 'script').script.g, watchers = this.watchers = []
    Object.assign(this, { tempo, first, song: { tempo, root_note: 0, scale_intervals: [0, 2, 4, 5, 7, 9, 11], ...set } }); const song = this.song
    if (live !== 'nothing') Object.defineProperty(g.max, 'time', { get: () => p.clock.now })
    g.LiveAPI = class { constructor(cb) { this.cb = cb; this.id = live === true ? '7' : '0' } set property(k) { this.k = k; watchers.push(this); this.cb([k, ...[song[k]].flat()]) } }
    const Task = g.Task, at = Task.prototype.schedule; Task.prototype.schedule = function (ms) { at.call(this, ms + lateTask()) }            // Tasks run late in a busy Live
    p.clock.advance(2000); this.start = p.clock.now
  }
  live(k, v) { this.song[k] = v; if (k === 'tempo') this.tempo = v; for (const w of this.watchers) if (w.k === k) w.cb([k, ...[v].flat()]) }
  set(id, v) { this.p.set(id, v); return this }
  ms(beats) { return beats * 60000 / this.tempo }
  /** Play the transport from beat to beat. events: [beat, pitch, velocity] or [beat, function]. */
  run(from, to, events = []) {
    const { p } = this, t0 = p.clock.now, list = events.map(([b, a, v]) => ({ b, go: typeof a === 'function' ? a : () => p.note(a, v), k: this.first === 'keys' ? 0 : 2 }))
    for (let n = Math.ceil(from / TICK - 1e-9); n * TICK < to - 1e-9; n++) list.push({ b: n * TICK, k: 1, go: () => { p.beats = n * TICK; p.emit(p.metro, 0, ['bang']) } })
    list.sort((x, y) => x.b - y.b || x.k - y.k); let b = from
    for (const e of [...list, { b: to, go() {} }]) { if (e.b > b) { p.clock.advance(this.ms(e.b - b)); b = e.b } e.go() }
    return this
  }
  /** Let time pass with the transport stopped. events: [ms, pitch, velocity] or [ms, function]. */
  still(length, events = []) { let t = 0; for (const [at, a, v] of [...events, [length, () => {}]]) { this.p.clock.advance(at - t); t = at; typeof a === 'function' ? a() : this.p.note(a, v) } return this }
  /** Everything that left the device since the last call, as [ms since `zero`, pitch, velocity]. */
  raw(zero = this.start) { return this.p.midi.splice(0).filter(m => m.port === 0).map(m => [m.time - zero, ...m.data]) }
  errors() { return this.p.errors() }
}
/** Pairs note-ons with note-offs. Fails on a stuck note, a note-on over a sounding note, or data MIDI cannot carry. */
export function notes(raw, { stuck = false, over = false } = {}) {
  const on = new Map(), out = []
  for (const [t, pitch, velocity] of raw) {
    assert.ok(Number.isInteger(pitch) && pitch >= 0 && pitch <= 127 && Number.isInteger(velocity) && velocity >= 0 && velocity <= 127, `illegal: ${pitch} ${velocity}`)
    const open = on.get(pitch)
    if (velocity) { assert.ok(over || !open, `${pitch} starts at ${t} ms while it still sounds`); if (open) open.end = t; const n = { t, pitch, velocity }; on.set(pitch, n); out.push(n) }
    else if (open) { open.end = t; on.delete(pitch) }
  }
  if (!stuck) assert.equal(on.size, 0, `stuck: ${[...on.keys()]}`)
  return out
}
/** A repeatable random source for tests. */
export function rng(s) { return () => { s = Math.imul(s ^ (s >>> 15), s | 1); s ^= s + Math.imul(s ^ (s >>> 7), s | 61); return ((s ^ (s >>> 14)) >>> 0) / 4294967296 } }
/** Random keys, controls, starts, stops, jumps and tempo changes. Then all keys go up; the longest note (8 beats at 20 BPM) gets time to end. */
export function storm(slug, seed, { params, keys = [48, 72] }) {
  const r = rng(seed * 7919 + 1), pick = a => a[Math.floor(r() * a.length)], s = new Stage(slug, { tempo: pick([20, 60, 120, 174, 300]), first: pick(['keys', 'tick']), lateTask: () => r() * 15 }), down = new Set()
  const act = () => { const k = keys[0] + Math.floor(r() * (keys[1] - keys[0])); const q = r()
    if (q < 0.45) { down.has(k) && r() < 0.7 ? (down.delete(k), s.p.note(k, 0)) : (down.add(k), s.p.note(k, 1 + Math.floor(r() * 126))) }
    else if (q < 0.7) { const d = pick([...down]); if (d !== undefined) { down.delete(d); s.p.note(d, 0) } }
    else if (q < 0.95) { const id = pick(params), v = s.p.params[id].spec; s.set(id, (v.parameter_mmin ?? 0) + r() * ((v.parameter_mmax ?? 127) - (v.parameter_mmin ?? 0))) }
    else s.live('tempo', pick([20, 90, 120, 200])) }
  for (let i = 0; i < 12; i++) {
    if (r() < 0.65) { const from = Math.floor(r() * 64) * pick([1, 0.25, TICK]), len = r() * 6; s.run(from, from + len, Array.from({ length: 14 }, () => [from + r() * len, act])) }
    else s.still(1500, Array.from({ length: 8 }, () => r() * 1500).sort((a, b) => a - b).map(t => [t, act]))
  }
  for (const k of down) s.p.note(k, 0)
  return s.still(25000)
}
