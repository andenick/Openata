// A small Live Set around Lens: tracks, racks, mixers, parameters with ids that survive a move and paths that do not, a LiveAPI that
// walks them, and a camera that sends OSC. Written from the documentation of the Live Object Model, not observed in Live.
import { Patch } from '../../js_harness/patch.mjs'

export const IDS = ['right_height', 'right_side', 'right_open', 'right_pinch', 'right_tilt', 'right_near', 'left_height', 'left_side', 'left_open', 'left_pinch', 'left_tilt', 'left_near', 'spread', 'motion', 'motion_side', 'motion_height', 'light', 'warmth']
export class Song {
  /** ids start somewhere else each time a Set is opened, as in Live. */
  constructor(first = 1) { this.n = first; this.view = {}; this.root = this.node({ tracks: [], return_tracks: [], root_note: 0, scale_intervals: [0, 2, 4, 5, 7, 9, 11] }); this.root.master_track = this.track('Main', null); this.log = [] }
  node(o) { return { id: this.n++, ...o } }
  param(name, value = 0, min = 0, max = 1, more = {}) { return this.node({ name, value, min, max, is_enabled: 1, is_quantized: 0, automation_state: 0, ...more }) }
  device(name, params, more = {}) { return this.node({ name, parameters: params, can_have_chains: 0, ...more }) }
  rack(name, params, chains) { return this.device(name, params, { can_have_chains: 1, chains: chains.map(d => this.node({ name: 'Chain', devices: d })) }) }
  track(name, devices = [], list = this.root.tracks) {
    const t = this.node({ name, devices: devices ?? [] }); t.mixer_device = this.node({ volume: this.param('Track Volume', 0.85), panning: this.param('Track Panning', 0, -1, 1), sends: [this.param('A-Reverb')] })
    if (devices) list.push(t); return t
  }
  /** Every object with its path of the moment. */
  *walk(o = this.root, path = 'live_set') {
    yield [o, path]
    for (const k of ['tracks', 'return_tracks', 'devices', 'chains', 'parameters', 'sends']) for (const [i, c] of (o[k] ?? []).entries()) yield* this.walk(c, `${path} ${k} ${i}`)
    for (const k of ['master_track', 'mixer_device', 'volume', 'panning']) if (o[k]) yield* this.walk(o[k], `${path} ${k}`)
  }
  at(path) {
    const v = this.view, special = { 'live_set view': v.mapping === undefined ? { id: 9e5, info: 'type View child selected_parameter DeviceParameter' } : { id: 9e5, info: 'type View child mod_mapping_device Device', view: true }, 'live_set view selected_parameter': v.parameter, 'live_set view selected_track': v.track, 'live_set view selected_track view selected_device': v.device, 'live_set view mod_mapping_parameter': v.pointed, 'this_device': this.me, 'live_set view selected_track mixer_device': v.track?.mixer_device }
    if (path in special) return special[path]
    for (const [o, p] of this.walk()) if (p === path) return o
  }
  path(id) { for (const [o, p] of this.walk()) if (o.id === id) return p }
  api() {
    const song = this
    return class {
      constructor(cb, path) { this.path = path }
      set path(p) { this.o = song.at(p); this.p = p } get path() { return `"${this.o ? song.path(this.o.id) ?? this.p : ''}"` }
      set id(n) { this.o = [...song.walk()].find(([o]) => o.id === n)?.[0] } get id() { return String(this.o?.id ?? 0) }
      get info() { return this.o?.info ?? '' }
      get(k) { const v = this.o?.[k]; if (v === undefined) { song.log.push(`get ${k}: no such property`); return [] } return Array.isArray(v) ? v.flatMap(x => x?.id ? ['id', x.id] : [x]) : v.id ? ['id', v.id] : typeof v === 'string' ? v.split(' ') : [v] }
      set(k, ...a) { if (k !== 'mod_mapping_device' || !this.o?.view) throw new Error(`the device must not set ${k}`); song.view.mapping = a[1] }
    }
  }
}
export class Stage {
  constructor(song, { saved, bus, camera = true } = {}) {
    const p = this.p = new Patch('lens', { load: false, bus }); this.song = song
    this.g = p.logic = [...p.nodes.values()].find(n => n.box.varname === 'script').script.g
    this.g.LiveAPI = song.api(); Object.defineProperty(this.g.max, 'time', { get: () => p.clock.now, configurable: true })
    for (const [k, q] of Object.entries(p.params)) { if (saved) q.value = saved.params[k]; p.emit(q.node, 0, [q.value]) }
    for (const n of p.nodes.values()) if (n.kind === 'pattr' && saved) n.value = saved.targets[n.box.varname]
    p.emit(p.find('live.thisdevice')[0], 0, ['bang']); this.wait(1200)
    if (camera) this.cam({}, 100)
  }
  set(id, v) { this.p.set(id, v); return this }
  wait(ms) { this.p.clock.advance(ms); return this }
  /** Thirty pictures a second for `ms`. A value may be a function of the time in ms. Channels that are not named rest at 0. */
  cam(values, ms = 33) {
    for (let t = 0; t < ms; t += 33) { for (const id of IDS) { const v = values[id] ?? 0; this.osc(id, typeof v === 'function' ? v(t) : v) } this.wait(33) }
    return this
  }
  osc(id, v) { const holder = this.p.bus.ports[9010]; holder?.emit(holder.udp, 0, [`/ct/${id}`, v]) }
  /** What output i does to Live: the id it has taken and the 0 to 1 it sends now. */
  out(i) { const { p } = this, remote = [...p.nodes.values()].find(n => n.box.varname === `remote_${i}`), ramp = p.find('line~').find(n => n.out[0].some(([to]) => to === remote)); return { id: remote.id, value: ramp.at() } }
  slot(i) { const s = this.p.hero.g.V.slots; return { state: s[2 * i - 2], label: s[2 * i - 1] } }
  /** The song's parameters follow the outputs that have taken them. */
  apply() { for (let i = 1; i <= 8; i++) { const o = this.out(i); if (o.id) { const q = [...this.song.walk()].find(([x]) => x.id === o.id)?.[0]; if (q) { q.value = q.min + o.value * (q.max - q.min); q.is_enabled = 0 } } } }
  notes() { return this.p.midi.splice(0).filter(m => m.port === 0).map(m => m.data) }
  bytes() { return this.p.bytes.splice(0).map(b => b.data[0]) }
  save() { return { params: Object.fromEntries(Object.entries(this.p.params).map(([k, q]) => [k, q.value])), targets: Object.fromEntries(this.p.find('pattr').map(n => [n.box.varname, [...n.value]])) } }
  remove() { delete this.p.bus.ports[9010]; this.p.clock.q = []; for (const [k, l] of this.p.bus.names) this.p.bus.names.set(k, l.filter(([p]) => p !== this.p)) }
}
