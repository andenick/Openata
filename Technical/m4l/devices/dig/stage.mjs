// A stage for devices that see raw MIDI: Live's transport, a Live Set with tracks, and a Push whose pads can be grabbed.
// Used by the tests of dig and gridwork. Written from documentation and from other people's measurements on a Push 3
// (MAX-FACTS.md of m4l-jweb, MIT); nothing here was observed by us.
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'

export const on = (p, v = 100, c = 0) => [0x90 | c, p, v], off = (p, c = 0) => [0x80 | c, p, 64], poly = (p, v, c = 0) => [0xA0 | c, p, v], touch = (v, c = 0) => [0xD0 | c, v], cc = (n, v, c = 0) => [0xB0 | c, n, v]

export class Push {
  /** The pads as Live hands them over: grabbed by name, painted only while grabbed, and the paint of the first moments is lost. */
  constructor(clock, { type = 'Push3' } = {}) { Object.assign(this, { clock, type, owner: null, at: 0, lit: new Map(), log: [], watchers: [] }) }
  grab(who) { this.owner = who; this.at = this.clock.now; this.lit.clear(); this.log.push('grab') }
  release(who) { if (this.owner === who) { this.owner = null; this.lit.clear(); this.log.push('release') } }
  paint(x, y, c) { assert.ok([x, y].every(v => Number.isInteger(v) && v >= 0 && v < 8) && Number.isInteger(c) && c >= 0 && c < 128, `paint ${x} ${y} ${c}`); if (this.owner && this.clock.now - this.at > 300) this.lit.set(`${x},${y}`, c) }
  pad(x, y, velocity) { if (this.owner) for (const w of [...this.watchers]) w.cb?.(['value', velocity, x, y, 1]) }
  colour(x, y) { return this.lit.get(`${x},${y}`) ?? 0 }
}

export class Stage {
  /** push: a Push, or null. track: the track that holds the device, selected: the one that is selected in Live. inRack: the device sits in a chain. lateTask: ms added to every Task.
   *  saved: values of the controls and restore: the script's stored value, as in a Set that is opened again. */
  constructor(slug, { tempo = 120, tick = 1 / 16, set = {}, push = null, track = 11, selected = track, inRack = false, live = true, lateTask = () => 0, clock, patch = {}, restore, saved = {} } = {}) {
    const p = this.p = new Patch(slug, { tempo, load: false, ...(clock ? { clock } : {}), ...patch }), g = this.g = p.find('v8.codebox').find(n => n.box.varname === 'script').script.g
    Object.assign(this, { tempo, tick, push, stored: null, stores: 0 })
    const song = this.song = { tempo, root_note: 0, scale_intervals: [0, 2, 4, 5, 7, 9, 11], ...set }, view = this.view = { selected_track: ['id', selected] }, device = this.device = { is_active: 1 }, stage = this
    const watchers = this.watchers = []
    Object.defineProperty(g.max, 'time', { get: () => p.clock.now })
    g.LiveAPI = class {
      constructor(cb, path) { if (typeof cb === 'string') path = cb; else this.cb = cb; if (path) this.path = path }
      set path(v) { this.p_ = v } get path() { return `"${this.p_ ?? ''}"` } get unquotedpath() { return this.p_ === 'this_device' ? `live_set tracks 0 ${inRack ? 'devices 0 chains 2 ' : ''}devices 0` : this.p_ ?? '' }
      get id() { return !live ? '0' : { live_set: '1', 'live_set view': '2', live_app: '3', this_device: '50', 'live_set tracks 0': String(track), 'id -3': '-3', 'id -1': stage.push ? '-1' : '0', 'id 9': '9' }[this.p_] ?? '0' }
      get type() { return { 'id -1': stage.push?.type, 'id 9': 'MackieControl' }[this.p_] ?? 'Object' }
      where() { return { live_set: song, 'live_set view': view, this_device: device, live_app: { control_surfaces: ['id', 0, 'id', 9, ...(stage.push ? ['id', -1] : [])] } }[this.p_] }
      get(k) { return [this.where()[k]].flat() }
      call(f, ...a) {
        if (this.p_ === 'id -1') {
          if (f === 'get_control') return ['get_control', 'id', a[0] === 'Button_Matrix' ? -3 : 0]
          assert.equal(a.length, 1); assert.equal(a[0], 'Button_Matrix'); return f === 'grab_control' ? stage.push.grab(stage) : f === 'release_control' ? stage.push.release(stage) : assert.fail(f)
        }
        assert.equal(this.p_, 'id -3', `call ${f} on ${this.p_}`); assert.equal(f, 'send_value'); if (stage.push.owner === stage) stage.push.paint(...a)
      }
      set property(k) {
        this.k = k; for (const l of [watchers, ...(stage.push ? [stage.push.watchers] : [])]) { const i = l.indexOf(this); if (i >= 0) l.splice(i, 1) }
        if (!k) return
        if (this.p_ === 'id -3') { stage.push.watchers.push(this); return this.cb(['value', 'bang']) }
        watchers.push(this); this.cb([k, ...this.get(k)])
      }
    }
    g.notifyclients = () => { const v = g.getvalueof(); assert.ok([].concat(v).every(x => typeof x === 'string' || Number.isFinite(x)), 'only text and numbers can be stored'); this.stored = JSON.parse(JSON.stringify(v)); this.stores++ }
    const Task = g.Task, at = Task.prototype.schedule; Task.prototype.schedule = function (ms) { at.call(this, ms + lateTask()) }
    if (restore) g.setvalueof(...[].concat(restore))
    for (const [id, v] of Object.entries(saved)) p.params[id].value = v
    for (const id of Object.keys(p.params)) p.emit(p.params[id].node, 0, [p.params[id].value])
    for (const n of p.find('live.thisdevice')) p.emit(n, 0, ['bang'])
    p.clock.advance(2000); this.start = p.clock.now; p.bytes.length = 0
  }
  live(k, v, o = this.song) { o[k] = v; if (k === 'tempo') this.tempo = v; for (const w of [...this.watchers]) if (w.k === k) w.cb([k, ...[v].flat()]) }
  select(track) { this.live('selected_track', ['id', track], this.view) }
  set(id, v) { this.p.set(id, v); return this }
  sets(o) { for (const [k, v] of Object.entries(o)) this.set(k, v); return this }
  send(...m) { for (const x of m) this.p.send(...x); return this }
  wait(ms) { this.p.clock.advance(ms); return this }
  /** Play the transport from beat to beat. events: [beat, message] or [beat, function]. A message at a tick's instant comes before it if first is 'keys'. */
  run(from, to, events = [], first = 'keys') {
    const { p, tick } = this, list = events.map(([b, a]) => ({ b, go: typeof a === 'function' ? a : () => this.send(a), k: first === 'keys' ? 0 : 2 }))
    for (let n = Math.ceil(from / tick - 1e-9); n * tick < to - 1e-9; n++) list.push({ b: n * tick, k: 1, go: () => { p.beats = n * tick; p.emit(p.metro, 0, ['bang']) } })
    list.sort((x, y) => x.b - y.b || x.k - y.k); let b = from
    for (const e of [...list, { b: to, go() {} }]) { if (e.b > b) { p.clock.advance((e.b - b) * 60000 / this.tempo); b = e.b } e.go() }
    return this
  }
  /** Every message since the last call: [ms since zero, status, a, b]. Fails if the bytes do not form whole messages. */
  out(zero = this.start) {
    const list = []; let m = null
    for (const { time, data: [byte] } of this.p.bytes.splice(0)) {
      if (byte >= 128) { assert.ok(!m, 'a message was cut off'); m = [time - zero, byte] } else { assert.ok(m && Number.isInteger(byte) && byte >= 0, `stray byte ${byte}`); assert.equal(time - zero, m[0]); m.push(byte) }
      const kind = m[1] & 240; if (m.length === (kind === 0xC0 || kind === 0xD0 ? 3 : 4)) { list.push(m); m = null }
    }
    assert.ok(!m, 'the last message is not whole'); return list
  }
  errors() { return this.p.errors() }
}
/** Pairs starts with ends, per channel. Fails on a note left hanging, or one that starts while it sounds. */
export function notes(list, { hanging = false, over = false } = {}) {
  const open = new Map(), all = []
  for (const [t, status, pitch, velocity] of list) {
    const kind = status & 240, c = status & 15, key = c * 128 + pitch; if (kind !== 0x90 && kind !== 0x80) continue
    const o = open.get(key)
    if (kind === 0x90 && velocity) { assert.ok(over || !o, `${pitch} starts at ${t} ms while it still sounds`); const n = { t, pitch, velocity, c }; open.set(key, n); all.push(n) } else if (o) { o.end = t; open.delete(key) }
  }
  if (!hanging) assert.equal(open.size, 0, `hanging: ${[...open.keys()].map(k => k % 128)}`)
  return all
}
export const values = (list, status, number) => list.filter(m => m[1] === status && (number === undefined || m[2] === number)).map(m => m.at(-1))
export function rng(s) { return () => { s = Math.imul(s ^ (s >>> 15), s | 1); s ^= s + Math.imul(s ^ (s >>> 7), s | 61); return ((s ^ (s >>> 14)) >>> 0) / 4294967296 } }
