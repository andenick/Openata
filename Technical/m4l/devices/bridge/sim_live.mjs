// A simulated Live Set behind the same LiveAPI calls that logic.js uses, and the built device wired to it.
// Written from the documentation of the Live Object Model, not from observing Live. It is strict: a property or function that it
// does not know throws, so a wrong name fails here. Notes on one pitch cut each other, as in Live.
import { spawn } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { Patch } from '../../js_harness/patch.mjs'

const HERE = import.meta.dirname
export class Live {
  constructor({ undoSteps = true } = {}) {
    Object.assign(this, { nextId: 1, byId: new Map(), undoSteps, history: [], open: null, calls: 0, view: {}, blocked: new Set() })
    const n = (type, props, kids = {}) => this.make(type, props, kids)
    this.make_ = n
    this.main = this.track('Main', 'main')
    this.song = n('Song', { tempo: 120, signature_numerator: 4, signature_denominator: 4, is_playing: 0, root_note: 0, scale_name: 'Minor', scale_mode: 1, scale_intervals: [0, 2, 3, 5, 7, 8, 10] }, { tracks: [], return_tracks: [this.track('A-Reverb', 'return')], scenes: [], cue_points: [] })
    for (let i = 0; i < 4; i++) this.song.kids.scenes.push(this.scene(i ? '' : 'Intro'))
    const host = this.track('Drums', 'midi'), bass = this.track('Bass', 'midi'), vox = this.track('Vox', 'audio'), group = this.track('Band', 'group')
    this.song.kids.tracks.push(host, bass, vox, group)
    this.bridge = this.device('Bridge', 'Max Audio Effect', [this.param('Device On', 1, 0, 1, ['Off', 'On']), this.param('Access', 0, 0, 2, ['Off', 'Read', 'Control']), this.param('Reach', 0, 0, 1, ['Whole Set', 'This Track'])])
    host.kids.devices.push(this.bridge)
    this.filter = this.device('Filter', 'Auto Filter', [
      this.param('Device On', 1, 0, 1, ['Off', 'On']), this.param('Frequency', 0.5, 0, 1, v => { const f = 20 * 1000 ** v; return f >= 1000 ? `${(f / 1000).toFixed(2)} kHz` : `${f.toFixed(1)} Hz` }),
      this.param('Type', 0, 0, 2, ['Lowpass', 'Highpass', 'Bandpass']), this.param('Gain', 0.5, 0, 1, v => `${(v * 72 - 36).toFixed(1)} dB`), this.param('Amount', 0, -1, 1, v => `${Math.round(v * 100)} %`),
      this.param('Decay', 0.3, 0, 1, v => { const ms = 1 * 10000 ** v; return ms >= 1000 ? `${(ms / 1000).toFixed(2)} s` : `${ms.toFixed(0)} ms` }), this.param('Shape', 0.2, 0, 1, () => 'odd one'), this.param('Amount', 0.1, -1, 1, v => `${Math.round(v * 100)} %`)])
    bass.kids.devices.push(this.filter)
    bass.kids.devices.push(this.device('Rack', 'Instrument Rack', [this.param('Macro 1', 0, 0, 127, v => String(Math.round(v)))], [n('Chain', { name: 'Low' }, { devices: [this.device('Operator', 'Operator', [this.param('Volume', 0.8, 0, 1, v => `${(v * 40 - 34).toFixed(1)} dB`)])] })]))
    this.verse = this.clip('Verse', 8, [[36, 0, 0.5, 100], [36, 1, 0.5, 90], [43, 2, 1, 80, 0.5], [36, 4, 0.5, 100]])
    bass.kids.clip_slots[0].kids.clip = this.verse
    vox.kids.clip_slots[1].kids.clip = this.clip('Take 3', 16, null)
    this.view = { selected_track: bass, selected_scene: this.song.kids.scenes[0], highlighted_clip_slot: bass.kids.clip_slots[0], detail_clip: this.verse, selected_parameter: this.filter.kids.parameters[1] }
    bass.selected = this.filter
    this.history = []
  }
  make(type, props, kids = {}) { const o = { id: this.nextId++, type, props, kids }; this.byId.set(o.id, o); return o }
  track(name, kind) {
    const session = kind === 'midi' || kind === 'audio' || kind === 'group', vol = v => v <= 0 ? '-inf dB' : `${(v >= 0.4 ? v * 40 - 34 : -18 - 60 * (0.4 - v)).toFixed(1)} dB`
    return this.make('Track', { name, mute: 0, solo: 0, is_foldable: +(kind === 'group'), has_midi_input: +(kind === 'midi'), can_be_armed: +(kind === 'midi' || kind === 'audio'), arm: 0, playing_slot_index: -2 }, {
      devices: [], clip_slots: session ? Array.from({ length: this.song?.kids.scenes.length ?? 4 }, () => this.make('ClipSlot', {}, { clip: null })) : [], arrangement_clips: [],
      mixer_device: this.make('MixerDevice', {}, { volume: this.param('Track Volume', 0.85, 0, 1, vol), panning: this.param('Track Panning', 0, -1, 1, v => { const p = Math.round(v * 50); return p ? `${Math.abs(p)}${p < 0 ? 'L' : 'R'}` : 'C' }), sends: session ? [this.param('A-Reverb', 0, 0, 1, vol)] : [] }) })
  }
  scene(name) { return this.make('Scene', { name, is_triggered: 0 }) }
  device(name, kind, parameters, chains) { return this.make('Device', { name, class_display_name: kind, is_active: 1, can_have_chains: +!!chains }, { parameters, ...(chains ? { chains, return_chains: [] } : {}) }) }
  param(name, value, min, max, show) { return this.make('DeviceParameter', { name, value, min, max, is_quantized: +Array.isArray(show), value_items: Array.isArray(show) ? show : [], automation_state: 0, is_enabled: 1, show: Array.isArray(show) ? v => show[Math.round(v)] : show }) }
  clip(name, length, notes) {
    const c = this.make('Clip', { name, length, signature_numerator: 4, signature_denominator: 4, is_midi_clip: +!!notes, is_audio_clip: +!notes, is_recording: 0, is_playing: 0, is_triggered: 0, looping: 1, loop_start: 0, loop_end: length, start_marker: 0, end_marker: length })
    c.notes = []; for (const [pitch, start_time, duration, velocity, probability = 1] of notes ?? []) this.addNote(c, { pitch, start_time, duration, velocity, probability })
    return c
  }
  addNote(c, n) {
    for (const m of [...c.notes]) if (m.pitch === n.pitch) {
      if (Math.abs(m.start_time - n.start_time) < 1e-9 || m.start_time > n.start_time && m.start_time < n.start_time + n.duration) c.notes.splice(c.notes.indexOf(m), 1)
      else if (m.start_time < n.start_time && m.start_time + m.duration > n.start_time) m.duration = n.start_time - m.start_time
    }
    c.notes.push({ note_id: this.nextId++, mute: 0, velocity_deviation: 0, release_velocity: 64, probability: 1, ...n })
  }
  /** Every living object with its canonical path. */
  *walk(o = this.song, p = 'live_set') {
    yield [o, p]
    if (o === this.song) yield* this.walk(this.main, 'live_set master_track')
    for (const [k, v] of Object.entries(o.kids)) {
      if (Array.isArray(v)) for (let i = 0; i < v.length; i++) yield* this.walk(v[i], `${p} ${k} ${i}`)
      else if (v) yield* this.walk(v, `${p} ${k}`)
    }
  }
  pathOf(o) {
    const known = this.paths?.get(o); if (known && this.at(known) === o) return known
    this.paths = new Map(this.walk()); return this.paths.get(o) ?? ''
  }
  at(p) {
    p = String(p).trim(); let m
    if (m = /^id (\d+)$/.exec(p)) { const o = this.byId.get(+m[1]); return o && this.pathOf(o) ? o : null }
    if (p === 'this_device') return this.bridge
    if (m = /^live_set view selected_track view selected_device$/.exec(p)) return this.view.selected_track?.selected ?? null
    if (m = /^live_set view (\w+)$/.exec(p)) { if (!(m[1] in this.view)) throw new Error(`no view property ${m[1]}`); return this.view[m[1]] }
    const w = p.split(' '); if (w.shift() !== 'live_set') return null
    let o = this.song
    if (w[0] === 'master_track') { o = this.main; w.shift() }
    while (o && w.length) { const k = w.shift(); if (!(k in o.kids)) throw new Error(`${o.type} has no child ${k}`); o = Array.isArray(o.kids[k]) ? o.kids[k][+w.shift()] : o.kids[k] }
    return o ?? null
  }
  changed(what) { this.open ? this.open.push(what) : this.history.push([what]) }
  api() {
    const live = this
    return class LiveAPI {
      constructor(cb, p) { live.calls++; this.o = live.at(p) }
      get id() { return String(this.o ? this.o.id : 0) }
      get path() { return `"${this.unquotedpath}"` } get unquotedpath() { return this.o ? live.pathOf(this.o) : '' }
      get info() { return live.undoSteps && this.o?.type === 'Song' ? 'id 1\ntype Song\nfunction begin_undo_step\nfunction end_undo_step\ndone' : 'type ' + this.o?.type }
      need() { if (!this.o || !live.pathOf(this.o)) throw new Error('LiveAPI used without an object'); return this.o }
      get(k) {
        const o = this.need()
        if (k in o.kids && Array.isArray(o.kids[k])) return o.kids[k].flatMap(x => ['id', x.id])
        if (o.type === 'ClipSlot' && k === 'has_clip') return [+!!o.kids.clip]
        if (o.type === 'Scene' && k === 'is_empty') { const i = live.song.kids.scenes.indexOf(o); return [+live.song.kids.tracks.every(t => !t.kids.clip_slots[i]?.kids.clip)] }
        if (k === 'arm' && !o.props.can_be_armed) throw new Error('arm on a track that cannot be armed')
        if (!(k in o.props) || k === 'show') throw new Error(`${o.type} has no property ${k}`)
        return [].concat(o.props[k])
      }
      set(k, v) {
        const o = this.need(); if (!(k in o.props)) throw new Error(`${o.type} has no property ${k}`)
        if (live.blocked.has(o)) return
        if (o.type === 'DeviceParameter') { if (k !== 'value' || typeof v !== 'number' || v < o.props.min || v > o.props.max || !o.props.is_enabled) throw new Error(`Live refuses ${o.props.name} = ${v}`); if (o.props.automation_state) o.props.automation_state = 2 }
        o.props[k] = v; live.changed(`${o.type}.${k}`)
      }
      call(f, ...a) {
        const o = this.need(), song = live.song
        switch (`${o.type}.${f}`) {
          case 'Song.begin_undo_step': if (!live.undoSteps || live.open) throw new Error('undo step'); live.open = []; return
          case 'Song.end_undo_step': if (live.open.length) live.history.push(live.open); live.open = null; return
          case 'Song.create_scene': { if (live.full) return; const i = a[0] < 0 ? song.kids.scenes.length : a[0]; song.kids.scenes.splice(i, 0, live.scene('')); for (const t of song.kids.tracks) t.kids.clip_slots.splice(i, 0, live.make('ClipSlot', {}, { clip: null })); return live.changed('create_scene') }
          case 'Song.delete_scene': song.kids.scenes.splice(a[0], 1); for (const t of song.kids.tracks) t.kids.clip_slots.splice(a[0], 1); return live.changed('delete_scene')
          case 'Song.stop_all_clips': case 'Track.stop_all_clips': for (const [c] of live.walk(o, 'x')) if (c.type === 'Clip') c.props.is_playing = 0; return
          case 'Scene.fire': o.props.is_triggered = 1; return
          case 'ClipSlot.create_clip': if (o.kids.clip || !(a[0] > 0)) throw new Error('create_clip refused'); o.kids.clip = live.clip('', a[0], []); return live.changed('create_clip')
          case 'ClipSlot.delete_clip': o.kids.clip = null; return live.changed('delete_clip')
          case 'Clip.fire': o.props.is_triggered = 1; song.props.is_playing = 1; return
          case 'Clip.stop': o.props.is_playing = o.props.is_triggered = 0; return
          case 'Clip.get_notes_extended': { const [p, ps, t, ts] = a; if (a.length !== 4 || !(ts > 0)) throw new Error('get_notes_extended needs four numbers'); return JSON.stringify({ notes: o.notes.filter(n => n.pitch >= p && n.pitch < p + ps && n.start_time >= t && n.start_time < t + ts) }) }
          case 'Clip.add_new_notes': { const l = JSON.parse(JSON.stringify(a[0])).notes; for (const n of l) { if (Object.keys(n).some(k => !['pitch', 'start_time', 'duration', 'velocity', 'mute', 'probability', 'velocity_deviation', 'release_velocity'].includes(k))) throw new Error('unknown note field'); if (live.dropNotes) continue; live.addNote(o, n) } return live.changed(`add ${l.length}`) }
          case 'Clip.remove_notes_by_id': if (a.some(x => typeof x !== 'number')) throw new Error('note ids'); if (!live.blocked.has(o)) o.notes = o.notes.filter(n => !a.includes(n.note_id)); return live.changed(`remove ${a.length}`)
          case 'DeviceParameter.str_for_value': return o.props.show(a[0])
        }
        throw new Error(`${o.type} has no function ${f}`)
      }
    }
  }
}

/** The built device in a simulated Set. node: "none" lets a test speak for Node; "real" starts server.js from inside the .amxd. */
export class Stage {
  constructor({ live = new Live(), node = 'none', stored = 0, env = {}, tmp } = {}) {
    Object.assign(this, { live, kind: node, env, tmp, rid: 0, out: [], noise: '' })
    const p = this.p = new Patch('bridge', { load: false }), script = p.find('v8.codebox')[0].script
    this.g = script.g; this.g.LiveAPI = live.api()
    const control = p.params.access; control.node.in = ([v]) => { p.set('access', v) }                // a Live control outputs what it receives
    const set = p.set.bind(p); p.set = (id, v) => { set(id, v); if (id === 'access') live.bridge.kids.parameters[1].props.value = p.params.access.value; return p }
    p.node.heard = a => this.toNode(a)
    if (stored) control.value = stored
    for (const id of Object.keys(p.params)) p.emit(p.params[id].node, 0, [p.params[id].value])
    for (const n of p.nodes.values()) if (n.kind === 'live.thisdevice') p.emit(n, 0, ['bang'])
    p.clock.advance(1000)
  }
  say(...a) { this.p.emit(this.p.node, 0, a) }
  toNode([word, ...a]) {
    this.out.push([word, ...a])
    if (this.kind === 'real') return word === 'script' ? this.script(a[0]) : this.child?.send([word, ...a])
    if (this.kind === 'dead') return
    if (word === 'script' && a[0] === 'start') this.say('n_up')
    if (word === 'access' && a[0] === 0) this.say('n_closed')
    if (word === 'answer') { const [id, i, n, piece] = a; this.parts = i ? this.parts + piece.slice(1) : piece.slice(1); if (i === n - 1) this.answer = { id, ...JSON.parse(this.parts) } }
  }
  /** One request straight to logic.js. Returns the result, or throws what an agent would read. */
  ask(tool, args = {}, client = 'Tester', size = 16000) {
    const text = JSON.stringify({ tool, args, client }), n = Math.ceil(text.length / size), id = ++this.rid; this.answer = null
    for (let i = 0; i < n; i++) this.say('n_ask', id, i, n, 'c' + text.slice(i * size, (i + 1) * size))
    if (this.answer?.id !== id) throw new Error('no answer')
    if (this.answer.error) throw Object.assign(new Error(this.answer.error.message), this.answer.error)
    return this.answer.result
  }
  script(word) {
    if (word === 'stop') { this.child?.kill(); this.child = null; return }
    const name = this.p.node.box.text.split(' ')[1], file = path.join(this.tmp, name)
    fs.writeFileSync(file, this.p.files[name])
    const c = this.child = spawn(process.execPath, ['--require', path.join(HERE, 'max_stub.cjs'), file], { env: { PATH: process.env.PATH, HOME: this.tmp, ...this.env }, stdio: ['ignore', 'pipe', 'pipe', 'ipc'] })
    c.stdout.on('data', d => { this.noise += d }); c.stderr.on('data', d => { this.noise += d })
    c.on('message', a => { if (this.child === c || a[0] === 'n_closed') { this.seen?.(a); try { this.say(...a) } catch (e) { this.broken = e } } })
    c.on('exit', () => { this.gone = true })
  }
  async until(f, ms = 20000) { for (const end = Date.now() + ms; Date.now() < end;) { const v = f(); if (v) return v; await new Promise(r => setTimeout(r, 5)) } throw new Error(`gave up waiting. ${this.noise}`) }
  end() { this.child?.kill('SIGTERM') }
}
