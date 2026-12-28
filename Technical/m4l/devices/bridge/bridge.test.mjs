// Bridge, tested from the built .amxd against a simulated Live (sim_live.mjs). Three layers: the logic next to Live, the socket
// with its real Node process, and the MCP program as an agent client would start it.
import { test, after } from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import net from 'node:net'
import os from 'node:os'
import path from 'node:path'
import { spawn } from 'node:child_process'
import { OUT, open, boxes } from '../../js_harness/amxd.mjs'
import { Live, Stage } from './sim_live.mjs'

const TOOLS = JSON.parse(fs.readFileSync(path.join(import.meta.dirname, 'tools.json'))), MCP = path.join(OUT, 'agent', 'common-tone-live-mcp.js')
const plain = v => JSON.parse(JSON.stringify(v))                 // the script lives in another realm
const at = (level, opts) => { const s = new Stage(opts); s.p.set('access', level); return s }
const refuses = (f, code, words = /./) => assert.throws(f, e => { assert.equal(e.code, code, e.message); assert.match(e.message, words); return true })
const ids = s => ({ clip: `clip-${s.live.verse.id}`, dev: `device-${s.live.filter.id}`, bass: `track-${s.live.song.kids.tracks[1].id}`, mixer: `mixer-${s.live.song.kids.tracks[1].id}`, scene: i => `scene-${s.live.song.kids.scenes[i].id}` })
const names = s => s.live.verse.notes.map(n => [n.pitch, n.start_time, n.duration, n.velocity]).sort((a, b) => a[1] - b[1] || a[0] - b[0])
const val = (s, n) => s.live.filter.kids.parameters.find(p => p.props.name === n).props.value
const reason = 'test'

// ------------------------------------------------------------------ the switch
test('a new Bridge is off: Node is not started, nothing is answered, and sound goes straight through', () => {
  const s = new Stage()
  assert.deepEqual(s.out, []); assert.equal(s.p.params.access.value, 0)
  refuses(() => s.ask('live_overview'), 'off')
  const p = open('bridge').doc.patcher, plug = boxes(p).find(b => b.text === 'plugin~').id, out = boxes(p).find(b => b.text === 'plugout~').id
  assert.deepEqual(p.lines.map(l => l.patchline).filter(l => l.source[0] === plug || l.destination[0] === out).map(l => [...l.source, ...l.destination]), [[plug, 0, out, 0], [plug, 1, out, 1]])
  assert.equal(boxes(p).filter(b => /~/.test(b.text ?? '')).length, 2)
})
test('a Set that was saved with Control opens with Off', () => {
  for (const stored of [1, 2]) { const s = new Stage({ stored }); assert.equal(s.p.params.access.value, 0); assert.deepEqual(s.out, []); refuses(() => s.ask('live_overview'), 'off') }
})
test('a value that arrives while the Set is loading does not count, and a hand afterwards does', () => {
  const s = new Stage(), n = [...s.p.nodes.values()].find(x => x.kind === 'live.thisdevice')
  s.p.emit(n, 0, ['bang']); s.p.set('access', 2); assert.deepEqual(s.out, []); s.p.clock.advance(800); assert.equal(s.p.params.access.value, 0)
  s.p.set('access', 1); assert.deepEqual(s.out, [['script', 'start'], ['access', 1]])
})
test('automation and macros cannot switch access on', () => {
  for (const [k, v, words] of [['automation_state', 1, /automated/], ['automation_state', 2, /automated/], ['is_enabled', 0, /macro/]]) {
    const s = new Stage(); s.live.bridge.kids.parameters[1].props[k] = v; s.p.set('access', 2)
    assert.equal(s.p.params.access.value, 0); assert.deepEqual(s.out, []); assert.match(s.p.hero.g.V.trouble[0], words); refuses(() => s.ask('live_overview'), 'off')
  }
  const s = at(1); s.live.bridge.kids.parameters[1].props.automation_state = 1; s.p.set('access', 2); assert.equal(s.p.params.access.value, 0); refuses(() => s.ask('live_overview'), 'off')
})
test('off takes effect at once, stops Node, and on again starts it', () => {
  const s = at(2); s.ask('live_overview'); s.out = []; s.p.set('access', 0)
  assert.deepEqual(s.out, [['access', 0], ['script', 'stop']]); refuses(() => s.ask('live_overview'), 'off'); s.out = []
  s.p.set('access', 1); assert.deepEqual(s.out, [['script', 'start'], ['access', 1]]); s.ask('live_overview')
})
test('switching the device off, or Auto Off after a quiet hour, ends access', () => {
  let s = at(2); const n = [...s.p.nodes.values()].find(x => x.kind === 'live.thisdevice'); s.p.emit(n, 1, [1]); s.ask('live_overview'); s.p.emit(n, 1, [0]); assert.equal(s.p.params.access.value, 0)
  s = at(1); s.p.clock.advance(59 * 60000); s.ask('live_overview'); s.p.clock.advance(59 * 60000); s.ask('live_overview'); s.p.clock.advance(61 * 60000); assert.equal(s.p.params.access.value, 0); assert.match(s.p.hero.g.V.trouble[0], /quiet/)
  s = at(1); s.p.set('auto_off', 0); s.p.clock.advance(1e9); s.ask('live_overview')
})
test('if Node never starts, or never says goodbye, Bridge does not hang', () => {
  let s = at(1, { node: 'dead' }); s.p.clock.advance(21000); assert.equal(s.p.params.access.value, 0); assert.match(s.p.hero.g.V.trouble[0], /did not start/); assert.deepEqual(s.out.at(-1), ['script', 'stop'])
  s = at(1); s.kind = 'dead'; s.p.set('access', 0); s.p.set('access', 2); s.kind = 'none'; s.p.clock.advance(3100); s.ask('live_overview'); assert.equal(s.p.params.access.value, 2)
})

// ------------------------------------------------------------------ what each level allows
test('Read refuses every tool that writes, and the Set stays as it was', () => {
  const s = at(1), { clip, dev, scene } = ids(s), args = { live_set_notes: { clip, mode: 'add', notes: [[60, 0, 1, 90]], reason }, live_set_device: { device: dev, changes: [{ name: 'Gain', value: '1 dB' }], reason }, live_launch: { action: 'launch', target: clip, reason }, live_create: { kind: 'scene', reason }, live_undo: {} }
  for (const t of TOOLS.filter(t => t.writes)) refuses(() => s.ask(t.name, args[t.name]), 'read_only', /Control/)
  assert.deepEqual(s.live.history, []); assert.equal(Object.keys(args).length, TOOLS.filter(t => t.writes).length); assert.ok(scene)
})
test('each switch blocks its own kind of change and says which switch it is', () => {
  for (const [id, tool, a] of [['notes', 'live_set_notes', i => ({ clip: i.clip, mode: 'add', notes: [[60, 0, 1, 90]], reason })], ['devices', 'live_set_device', i => ({ device: i.dev, changes: [{ name: 'Gain', value: '1 dB' }], reason })], ['launch', 'live_launch', i => ({ action: 'launch', target: i.clip, reason })], ['create', 'live_create', () => ({ kind: 'scene', reason })]]) {
    const s = at(2); s.p.set(id, 0); refuses(() => s.ask(tool, a(ids(s))), 'not_allowed', new RegExp(id, 'i')); assert.deepEqual(s.live.history, []); s.p.set(id, 1); s.ask(tool, a(ids(s)))
  }
})
test('Reach This Track lets agents change only the track Bridge is on', () => {
  const s = at(2), i = ids(s), host = s.live.song.kids.tracks[0]; s.p.set('reach', 1)
  for (const [t, a] of [['live_set_notes', { clip: i.clip, mode: 'add', notes: [[60, 0, 1, 90]], reason }], ['live_set_device', { device: i.dev, changes: [{ name: 'Gain', value: '1 dB' }], reason }], ['live_set_device', { device: i.mixer, changes: [{ name: 'Pan', value: 'C' }], reason }], ['live_launch', { action: 'launch', target: i.clip, reason }], ['live_launch', { action: 'launch', target: i.scene(0), reason }], ['live_launch', { action: 'stop', target: 'all', reason }], ['live_create', { kind: 'scene', reason }], ['live_create', { kind: 'clip', track: i.bass, scene: i.scene(1), reason }]]) refuses(() => s.ask(t, a), 'out_of_reach')
  assert.deepEqual(s.live.history, []); s.ask('live_create', { kind: 'clip', track: `track-${host.id}`, scene: i.scene(1), reason }); assert.ok(host.kids.clip_slots[1].kids.clip)
  // "tracks 1" must not pass for "tracks 10"
  const u = at(2); for (let k = 0; k < 10; k++) u.live.song.kids.tracks.push(u.live.track(`T${k}`, 'midi')); const t = u.live.song.kids.tracks; t[0].kids.devices = []; t[1].kids.devices.push(u.live.bridge); u.p.set('reach', 1)
  refuses(() => u.ask('live_set_device', { device: `mixer-${t[10].id}`, changes: [{ name: 'Pan', value: 'C' }], reason }), 'out_of_reach')
})
test('agents cannot change the settings of any Bridge', () => {
  const s = at(2), other = s.live.device('Renamed', 'Max Audio Effect', [s.live.param('Access', 0, 0, 2, ['Off', 'Read', 'Control'])]); s.live.song.kids.tracks[2].kids.devices.push(other)
  for (const d of [s.live.bridge, other]) refuses(() => s.ask('live_set_device', { device: `device-${d.id}`, changes: [{ name: 'Access', value: 'Control' }], reason }), 'protected')
  s.live.bridge.kids.parameters[1].props.value_items = []     // even if its parameters look different one day
  refuses(() => s.ask('live_set_device', { device: `device-${s.live.bridge.id}`, changes: [{ name: 'Reach', value: 'Whole Set' }], reason }), 'protected')
})

// ------------------------------------------------------------------ reading
test('the overview has what an agent needs, in few characters', () => {
  const s = at(1), o = plain(s.ask('live_overview')), i = ids(s)
  assert.equal(o.tempo, 120); assert.deepEqual(o.scale, { name: 'C Minor', on: true, pitch_classes: [0, 2, 3, 5, 7, 8, 10] }); assert.equal(o.access.level, 'read')
  assert.deepEqual(o.tracks.map(t => [t.name, t.kind]), [['Drums', 'midi'], ['Bass', 'midi'], ['Vox', 'audio'], ['Band', 'group']]); assert.deepEqual(o.tracks[1].clips, [{ clip: i.clip, scene: 1, name: 'Verse', beats: 8 }]); assert.equal(o.tracks[1].devices[0].device, i.dev)
  assert.equal(o.scenes.length, 4); assert.equal(o.main.name, 'Main'); assert.ok(JSON.stringify(o).length < 1500, `${JSON.stringify(o).length} characters`)
})
test('a large Set comes in pages, and every track and clip is seen once', () => {
  const s = at(1); for (let k = 0; k < 96; k++) { const t = s.live.track(`T${k}`, 'midi'); s.live.song.kids.tracks.push(t) } for (let k = 0; k < 60; k++) s.live.api().prototype.call.call({ need: () => s.live.song }, 'create_scene', -1)
  const seen = new Set(); let from = 1, pages = 0
  while (from) { const o = plain(s.ask('live_overview', { from_track: from })); pages++; assert.ok(JSON.stringify(o).length < 20000); o.tracks.forEach(t => { assert.ok(!seen.has(t.track)); seen.add(t.track) }); from = +(o.more?.map(m => /^from_track (\d+)/.exec(m)?.[1]).find(Boolean) ?? 0) }
  assert.equal(seen.size, 100); assert.equal(pages, 5); assert.match(s.ask('live_overview').more.join(), /from_scene 33 of 64/); assert.equal(s.ask('live_overview', { from_scene: 33 }).scenes[0].number, 33)
})
test('the selection is what the user sees, also when nothing is selected', () => {
  const s = at(1), i = ids(s), o = s.ask('live_selection'); assert.equal(o.clip.clip, i.clip); assert.equal(o.device.device, i.dev); assert.equal(o.parameter.name, 'Frequency'); assert.equal(o.track.track, i.bass)
  for (const k in s.live.view) s.live.view[k] = null; assert.deepEqual(plain(s.ask('live_selection')), {})
})
test('selection reads Set timing and a distinct clip signature, including fallback', () => {
  const s = at(1)
  Object.assign(s.live.song.props, {tempo: 137.25, signature_numerator: 3})
  Object.assign(s.live.verse.props, {signature_numerator: 7, signature_denominator: 8})
  const r = s.ask('live_selection')
  assert.equal(r.tempo, 137.25)
  assert.equal(r.meter, '3/4')
  assert.equal(r.clip.meter, '7/8')
  delete s.live.verse.props.signature_denominator
  const old = s.ask('live_selection')
  assert.equal(old.clip.meter, undefined)
  assert.equal(old.meter, '3/4')
  assert.equal(old.clip.clip, r.clip.clip)
})
test('notes come back as rows, by range, and in pages', () => {
  const s = at(1), { clip } = ids(s), o = plain(s.ask('live_get_notes', { clip })); assert.deepEqual(o.notes, [[36, 0, 0.5, 100], [36, 1, 0.5, 90], [43, 2, 1, 80, 0.5], [36, 4, 0.5, 100]])
  assert.deepEqual(plain(s.ask('live_get_notes', { clip, from: 1, to: 4 }).notes), [[36, 1, 0.5, 90], [43, 2, 1, 80, 0.5]])
  s.live.addNote(s.live.verse, { pitch: 50, start_time: 30, duration: 1, velocity: 80 }); assert.equal(s.ask('live_get_notes', { clip }).notes.at(-1)[0], 50, 'a note behind the end of the clip')
  s.live.verse.notes = []; for (let k = 0; k < 1300; k++) s.live.addNote(s.live.verse, { pitch: 40 + k % 3, start_time: Math.floor(k / 3) / 64, duration: 1 / 64, velocity: 80 })
    const all = []; let from; do { const r = plain(s.ask('live_get_notes', { clip, ...(from === undefined ? {} : { from }) })); all.push(...r.notes); from = r.more ? r.to : undefined } while (from !== undefined)
  assert.equal(all.length, 1300); assert.equal(new Set(all.map(String)).size, 1300)
})
test('handles stay true when things move, and say so when things go', () => {
  const s = at(2), { clip, dev, bass } = ids(s), tracks = s.live.song.kids.tracks; tracks.unshift(s.live.track('New', 'midi'))
  s.ask('live_set_notes', { clip, mode: 'add', notes: [[60, 7, 0.5, 90]], reason }); assert.equal(s.live.verse.notes.at(-1).pitch, 60)
  s.live.song.kids.tracks = tracks.filter(t => t.props.name !== 'Bass'); for (const [t, a] of [['live_get_notes', { clip }], ['live_get_device', { device: dev }], ['live_overview', { tracks: [bass] }]]) refuses(() => s.ask(t, a), 'gone')
  refuses(() => s.ask('live_get_notes', { clip: `clip-${tracks[0].id}` }), 'wrong_kind'); refuses(() => s.ask('live_get_device', { device: `device-${s.live.song.id}` }), 'wrong_kind')
  refuses(() => s.ask('live_get_notes', { clip: `clip-${s.live.song.kids.tracks.find(t => t.props.name === 'Vox').kids.clip_slots[1].kids.clip.id}` }), 'audio_clip')
})

// ------------------------------------------------------------------ writing notes
test('replace touches only what changed, in one undo step, and undo restores every field', () => {
  const s = at(2), { clip } = ids(s), r = plain(s.ask('live_get_notes', { clip })), before = plain(s.live.verse.notes); s.live.verse.notes[1].release_velocity = before[1].release_velocity = 33
  const w = s.ask('live_set_notes', { clip, mode: 'replace', version: r.version, notes: [r.notes[0], [38, 1, 0.5, 90], ...r.notes.slice(2)], reason: 'Snare instead' })
  assert.equal(w.status, 'landed'); assert.deepEqual([w.written, w.removed, w.untouched], [1, 1, 3]); assert.equal(s.live.history.length, 1); assert.equal(s.live.verse.notes[0].note_id, before[0].note_id)
  assert.deepEqual(s.p.hero.g.V.last.slice(0, 3), ['tx-1', 'Snare instead', '1 note in, 1 out in Verse'])
  s.ask('live_undo'); const bare = l => l.map(({ note_id, ...n }) => n).sort((a, b) => a.start_time - b.start_time); assert.deepEqual(bare(s.live.verse.notes), bare(before)); assert.equal(s.live.history.length, 2)
  refuses(() => s.ask('live_undo'), 'nothing')
})
test('replace needs the version, and a newer edit by the user is never overwritten', () => {
  const s = at(2), { clip } = ids(s), { version, notes } = plain(s.ask('live_get_notes', { clip }))
  refuses(() => s.ask('live_set_notes', { clip, mode: 'replace', notes, reason }), 'bad_argument', /version/)
  s.live.verse.notes[0].velocity = 101; const now = names(s); refuses(() => s.ask('live_set_notes', { clip, mode: 'replace', version, notes: [], reason }), 'conflict'); refuses(() => s.ask('live_set_notes', { clip, mode: 'add', version, notes: [[70, 0, 1, 90]], reason }), 'conflict'); assert.deepEqual(names(s), now)
})
test('replace in a range leaves the rest alone', () => {
  const s = at(2), { clip } = ids(s), { version } = s.ask('live_get_notes', { clip }); refuses(() => s.ask('live_set_notes', { clip, mode: 'replace', version, from: 1, to: 4, notes: [[50, 5, 1, 90]], reason }), 'bad_note', /outside/)
  s.ask('live_set_notes', { clip, mode: 'replace', version, from: 1, to: 4, notes: [[50, 1, 1, 90]], reason }); assert.deepEqual(names(s), [[36, 0, 0.5, 100], [50, 1, 1, 90], [36, 4, 0.5, 100]])
})
test('overlaps, bad notes and recording are refused with nothing changed', () => {
  const s = at(2), { clip } = ids(s), go = notes => () => s.ask('live_set_notes', { clip, mode: 'add', notes, reason })
  refuses(go([[36, 0.25, 0.5, 90]]), 'overlap', /already in the clip/); refuses(go([[60, 0, 2, 90], [60, 1, 1, 90]]), 'overlap', /notes\[1\] overlaps notes\[0\]/); refuses(go([[60, 0, 1, 90], [60, 0, 1, 90]]), 'overlap')
  for (const bad of [[128, 0, 1, 90], [60.5, 0, 1, 90], [-1, 0, 1, 90], [60, 0, 0, 90], [60, 0, -1, 90], [60, 0, 1, 0], [60, 0, 1, 128], [60, 0, 1, 90, 2], [60, 1e8, 1, 90]]) refuses(go([bad]), 'bad_note', /notes\[0\]/)
  s.live.verse.props.is_recording = 1; refuses(go([[60, 0, 1, 90]]), 'recording'); assert.deepEqual(s.live.history, [])
  s.live.verse.props.is_recording = 0; assert.match(s.ask('live_set_notes', { clip, mode: 'add', notes: [[60, 0, 1, 90], [60, 1, 1, 90], [61, 9, 1, 90]], reason }).note, /1 of the notes start after/)
})
test('Protect keeps the user\'s notes but lets agents correct their own', () => {
  const s = at(2), { clip } = ids(s); s.p.set('protect', 1); s.ask('live_set_notes', { clip, mode: 'add', notes: [[60, 6, 1, 90]], reason })
  let r = plain(s.ask('live_get_notes', { clip })); refuses(() => s.ask('live_set_notes', { clip, mode: 'replace', version: r.version, notes: r.notes.slice(1), reason }), 'not_allowed', /Protect/)
  s.ask('live_set_notes', { clip, mode: 'replace', version: r.version, notes: [...r.notes.filter(n => n[0] !== 60), [62, 6, 1, 90]], reason }); assert.equal(s.live.verse.notes.at(-1).pitch, 62)
})
test('if Live keeps old notes or drops new ones, the answer does not claim success', () => {
  const s = at(2), { clip } = ids(s), { version } = s.ask('live_get_notes', { clip }); s.live.blocked.add(s.live.verse); refuses(() => s.ask('live_set_notes', { clip, mode: 'replace', version, notes: [[60, 0, 1, 90]], reason }), 'not_landed'); assert.equal(s.live.verse.notes.length, 4); assert.equal(s.live.open, null)
  s.live.blocked.clear(); s.live.dropNotes = true; const r = s.ask('live_set_notes', { clip, mode: 'add', notes: [[60, 6, 1, 90]], reason }); assert.equal(r.status, 'partly landed'); assert.deepEqual([r.written, r.of], [0, 1])
})
test('1,000 notes with odd times arrive whole', () => {
  const s = at(2), { clip } = ids(s), notes = Array.from({ length: 1000 }, (_, k) => [40 + k % 40, 20 + Math.floor(k / 40) / 3, 0.3, 1 + k % 127]); const r = s.ask('live_set_notes', { clip, mode: 'add', notes, reason }); assert.equal(r.written, 1000); assert.equal(s.live.verse.notes.length, 1004)
})

// ------------------------------------------------------------------ devices
test('values as Live shows them land where they should', () => {
  const s = at(2), { dev, mixer } = ids(s)
  for (const [name, value, want, near = 1e-3] of [['Frequency', '2 kHz', Math.log(100) / Math.log(1000)], ['Frequency', '200 Hz', 1 / 3], ['Frequency', '20 Hz', 0], ['Gain', '-6 dB', 30 / 72], ['Gain', '-6.0dB', 30 / 72], ['Amount', '-35 %', -0.35, 6e-3], ['Decay', '1.5 s', Math.log(1500) / Math.log(10000)], ['Decay', '100 ms', 0.5, 5e-3], ['Type', 'highpass', 1], ['Type', 2, 2], ['Device On', false, 0], ['Device On', 'On', 1], ['Gain', 0.5, 0.5]]) {
    const r = s.ask('live_set_device', { device: dev, changes: [{ name, value }], reason }); assert.equal(r.status, 'landed'); assert.ok(Math.abs(val(s, name) - want) <= near, `${name} ${value}: ${val(s, name)} instead of ${want}`)
  }
  const m = s.live.song.kids.tracks[1].kids.mixer_device.kids; s.ask('live_set_device', { device: mixer, changes: [{ name: 'Volume', value: '-10 dB' }, { name: 'Pan', value: '25L' }, { name: 'Send A', value: '-inf dB' }], reason }); assert.ok(Math.abs(m.volume.props.value - 0.6) < 2e-3); assert.ok(Math.abs(m.panning.props.value + 0.5) < 0.011); assert.equal(m.sends[0].props.value, 0)
})
test('one bad entry means nothing changes, and the message shows the way', () => {
  const s = at(2), { dev } = ids(s), go = (...c) => () => s.ask('live_set_device', { device: dev, changes: [{ name: 'Gain', value: '3 dB' }, ...c.map(([name, value]) => ({ name, value }))], reason })
  refuses(go(['Freq', '2 kHz']), 'unknown_param', /Close: Frequency/); refuses(go(['Frequency', '2 dB']), 'wrong_unit', /632\.5 Hz/); refuses(go(['Frequency', '2000']), 'wrong_unit'); refuses(go(['Frequency', 2000]), 'out_of_range', /0 to 1.*20\.0 Hz/); refuses(go(['Frequency', '30 kHz']), 'out_of_range'); refuses(go(['Type', 'Notch']), 'unknown_choice', /Bandpass/); refuses(go(['Type', 0.5]), 'out_of_range'); refuses(go(['Frequency', true]), 'wrong_unit'); refuses(go(['Shape', '3']), 'no_text', /0 to 1/); refuses(go(['Gain', '4 dB']), 'bad_argument', /twice/); refuses(go(['Frequency', 'NaN Hz']), 'wrong_unit')
  s.live.filter.kids.parameters[1].props.is_enabled = 0; refuses(go(['Frequency', '1 kHz']), 'locked'); assert.equal(val(s, 'Gain'), 0.5); assert.deepEqual(s.live.history, [])
})
test('no sudden loudness, and no track above 0 dB', () => {
  const s = at(2), { dev, mixer } = ids(s), set = (device, name, value) => () => s.ask('live_set_device', { device, changes: [{ name, value }], reason })
  refuses(set(dev, 'Gain', '20 dB'), 'level_jump'); refuses(set(dev, 'Gain', 1), 'level_jump'); refuses(set(mixer, 'Volume', '3 dB'), 'level_jump', /0 dB/); refuses(set(mixer, 'Send A', '0 dB'), 'level_jump'); assert.deepEqual(s.live.history, [])
  set(dev, 'Gain', '12 dB')(); set(dev, 'Gain', '-36 dB')(); set(dev, 'Gain', '-13 dB')(); set(mixer, 'Volume', '-20 dB')()
})
test('undo puts values back, but not over what the user has moved since', () => {
  const s = at(2), { dev } = ids(s), p = s.live.filter.kids.parameters; s.ask('live_set_device', { device: dev, changes: [{ name: 'Gain', value: '3 dB' }, { name: 'Frequency', value: '1 kHz' }], reason: 'Brighter' }); p[1].props.value = 0.9
  const u = s.ask('live_undo', { change: 'tx-1' }); assert.equal(val(s, 'Gain'), 0.5); assert.equal(val(s, 'Frequency'), 0.9); assert.match(u.kept[0], /Frequency.*user/); refuses(() => s.ask('live_undo', { change: 'tx-1' }), 'nothing'); refuses(() => s.ask('live_undo', { change: 'tx-99' }), 'nothing')
  assert.deepEqual(s.ask('live_overview').last_changes.map(c => c.change), ['tx-2', 'tx-1'])
})
test('Live keeping another value is reported, and works without undo steps too', () => {
  const s = at(2, { live: new Live({ undoSteps: false }) }), { dev } = ids(s); s.live.blocked.add(s.live.filter.kids.parameters[3]); const r = s.ask('live_set_device', { device: dev, changes: [{ name: 'Gain', value: '3 dB' }], reason }); assert.equal(r.status, 'partly landed'); assert.ok(r.changes[0].problem)
})
test('racks show what is inside, and two parameters with one name can both be reached', () => {
  const s = at(2), rack = s.live.song.kids.tracks[1].kids.devices[1], o = s.ask('live_get_device', { device: `device-${rack.id}` }), inner = o.inside[0].devices[0]; assert.equal(inner.name, 'Operator'); assert.equal(s.ask('live_get_device', { device: inner.device }).params[0].name, 'Volume')
  s.ask('live_set_device', { device: ids(s).dev, changes: [{ name: 'Amount #2', value: '50 %' }], reason }); assert.equal(s.live.filter.kids.parameters[4].props.value, 0); assert.ok(Math.abs(s.live.filter.kids.parameters[7].props.value - 0.5) < 0.006)
})

// ------------------------------------------------------------------ clips and scenes
test('a clip with notes goes into an empty slot only, and undo removes it only if untouched', () => {
  const s = at(2), { bass, scene } = ids(s), slots = s.live.song.kids.tracks[1].kids.clip_slots, a = i => ({ kind: 'clip', track: bass, scene: scene(i), name: 'Fill', beats: 2, notes: [[36, 0, 1, 90], [38, 1, 1, 90]], reason: 'A fill' })
  refuses(() => s.ask('live_create', a(0)), 'occupied'); const r = s.ask('live_create', a(1)); assert.equal(slots[1].kids.clip.props.name, 'Fill'); assert.equal(slots[1].kids.clip.props.length, 2); assert.equal(r.written, 2); assert.equal(s.live.history.length, 1); assert.equal(r.clip, `clip-${slots[1].kids.clip.id}`)
  s.ask('live_undo'); assert.equal(slots[1].kids.clip, null)
  s.ask('live_create', a(2)); slots[2].kids.clip.notes[0].velocity = 5; const u = s.ask('live_undo'); assert.equal(u.status, 'unchanged'); assert.match(u.kept[0], /edited/); assert.ok(slots[2].kids.clip)
  refuses(() => s.ask('live_create', { ...a(1), track: `track-${s.live.song.kids.tracks[2].id}` }), 'wrong_kind', /MIDI/); refuses(() => s.ask('live_create', { ...a(1), track: `track-${s.live.main.id}` }), 'wrong_kind'); s.p.set('notes', 0); refuses(() => s.ask('live_create', a(1)), 'not_allowed', /Notes/)
})
test('scenes are added at the end or after another, and undone only while empty', () => {
  const s = at(2), { scene } = ids(s), list = s.live.song.kids.scenes; s.ask('live_create', { kind: 'scene', name: 'Outro', reason }); assert.equal(list.at(-1).props.name, 'Outro')
  assert.equal(s.ask('live_create', { kind: 'scene', scene: scene(0), name: 'Verse', reason }).number, 2); assert.equal(list[1].props.name, 'Verse'); s.ask('live_undo'); assert.notEqual(list[1].props.name, 'Verse'); assert.equal(list.length, 5)
  s.live.song.kids.tracks[0].kids.clip_slots[4].kids.clip = s.live.clip('mine', 4, []); assert.equal(s.ask('live_undo').status, 'unchanged'); assert.equal(list.length, 5)
  s.live.full = true; refuses(() => s.ask('live_create', { kind: 'scene', reason }), 'not_landed', /editions/); refuses(() => s.ask('live_create', { kind: 'scene', beats: 4, reason }), 'bad_argument')
})
test('clips and scenes start and stop, and that is not offered for undo', () => {
  const s = at(2), { clip, scene, bass } = ids(s); assert.deepEqual(plain(s.ask('live_launch', { action: 'launch', target: clip, reason }).now), { playing: false, waiting: true }); s.ask('live_launch', { action: 'launch', target: scene(1), reason }); assert.equal(s.live.song.kids.scenes[1].props.is_triggered, 1)
  s.live.verse.props.is_playing = 1; s.ask('live_launch', { action: 'stop', target: bass, reason }); assert.equal(s.live.verse.props.is_playing, 0); s.live.verse.props.is_playing = 1; s.ask('live_launch', { action: 'stop', target: 'all', reason }); assert.equal(s.live.verse.props.is_playing, 0)
  for (const [action, target] of [['launch', 'all'], ['launch', bass], ['stop', scene(0)]]) refuses(() => s.ask('live_launch', { action, target, reason }), 'bad_argument'); refuses(() => s.ask('live_undo'), 'nothing'); refuses(() => s.ask('live_undo', { change: 'tx-1' }), 'nothing', /Launched/); assert.equal(s.p.hero.g.V.last[3], 0)
})
test('a repeated op_id changes nothing and gives the first answer', () => {
  const s = at(2), a = { kind: 'scene', reason, op_id: 'a1' }, r = plain(s.ask('live_create', a)); assert.deepEqual(plain(s.ask('live_create', a)), r); assert.equal(s.live.song.kids.scenes.length, 5); refuses(() => s.ask('live_create', { ...a, name: 'x' }), 'op_reused')
  for (const op_id of ['__proto__', 'constructor', 'toString']) { s.ask('live_create', { ...a, op_id }); s.ask('live_create', { ...a, op_id }) } assert.equal(s.live.song.kids.scenes.length, 8)
})

// ------------------------------------------------------------------ hostile input, straight to the logic
test('wrong arguments of every kind are refused before Live is touched', () => {
  const s = at(2), i = ids(s), good = { live_overview: {}, live_selection: {}, live_get_notes: { clip: i.clip }, live_set_notes: { clip: i.clip, mode: 'add', notes: [[60, 6, 1, 90]], reason }, live_get_device: { device: i.dev }, live_set_device: { device: i.dev, changes: [{ name: 'Gain', value: '1 dB' }], reason }, live_launch: { action: 'stop', target: 'all', reason }, live_create: { kind: 'scene', reason }, live_undo: {} }
  assert.deepEqual(Object.keys(good).sort(), TOOLS.map(t => t.name).sort())
  const evil = [null, true, {}, [], [[]], '', 'x'.repeat(5000), 'clip-1 mixer_device', 'id 1', '../..', 'live_set', 'clip-99999999999', '$1', '`;drop', -1, 1e308, 0.5, { __proto__: null, a: 1 }, ['a'], [null], [[60]], [['60', 0, 1, 90]], [[60, 0, 1, 90, 1, 1]], [{ name: 'Gain' }], [{ name: 'Gain', value: null }], [{ name: 'Gain', value: '1 dB', x: 1 }]]
  let n = 0
  for (const t of TOOLS) {
    refuses(() => s.ask(t.name, JSON.parse('{"__proto__":1}')), 'bad_argument'); refuses(() => s.ask(t.name, { ...good[t.name], hasOwnProperty: 1 }), 'bad_argument', /Known/); for (const a of [null, 1, 'x', []]) refuses(() => s.ask(t.name, a), 'bad_argument')
    for (const r of t.inputSchema.required ?? []) { const a = { ...good[t.name] }; delete a[r]; refuses(() => s.ask(t.name, a), 'bad_argument', /missing/) }
    for (const k of Object.keys(t.inputSchema.properties)) for (const v of evil) {
      const before = s.live.history.length
      try { s.ask(t.name, { ...good[t.name], [k]: v }) } catch (e) { assert.notEqual(e.code, 'internal', `${t.name}.${k}: ${e.message}`); assert.ok(e.code && e.message.length < 900, e.message); assert.equal(s.live.history.length, before, `${t.name}.${k} changed the Set`); n++ }
    }
  }
  assert.ok(n > 500, `${n} refusals`); for (const t of ['nope', '__proto__', 'constructor', '', null, 5, {}]) refuses(() => s.ask(t), 'unknown_tool'); assert.deepEqual(s.p.errors(), [])
})
test('names from the project are data: no control or direction characters, never endless, and never cut the message', () => {
  const s = at(1); s.live.song.kids.tracks[1].props.name = 'Ba\u202ess\n"}]\u0000' + 'ö😀'.repeat(200); s.live.verse.props.name = 1984
  const o = s.ask('live_overview', {}, 'Evil\u202e\nAgent' + 'x'.repeat(99)); assert.ok(o.tracks[1].name.startsWith('Bass"}]ö😀')); assert.ok(o.tracks[1].name.length <= 128); assert.equal(o.tracks[1].clips[0].name, '1984'); assert.equal(s.p.hero.g.V.state[2].length, 40); assert.doesNotMatch(s.p.hero.g.V.state[2], /[\n\u202e]/)
  assert.ok(s.out.filter(a => a[0] === 'answer').every(a => /^[\x20-\x7e]*$/.test(a[4]) && a[4].length <= 16001))
})
test('pieces out of order, foreign pieces and broken text do no harm', () => {
  const s = at(2); s.answer = null; s.say('n_ask', 1, 1, 2, 'cxx'); s.say('n_ask', 2, 0, 2, 'c{"tool"'); s.say('n_ask', 3, 1, 2, 'c:1}'); assert.equal(s.answer, null); s.say('n_ask', 4, 0, 1, 'c{"tool"'); assert.equal(s.answer.error.code, 'internal'); s.say('n_closed'); s.say('n_up'); s.rid = 10; assert.equal(s.ask('live_overview', {}, 'T', 7).tempo, 120)
})
test('a mistake inside a tool answers "internal" and leaves no undo step open', () => {
  const s = at(2), { dev } = ids(s); s.live.bridge.props.name = 'x'; const P = s.live.filter.kids.parameters[3].props, show = P.show; let k = 0; P.show = v => { if (s.live.open) throw new Error('boom'); k++; return show(v) }; s.ask('live_set_device', { device: dev, changes: [{ name: 'Gain', value: '1 dB' }], reason }); assert.ok(k > 10)
  s.live.api().prototype.set; const L = s.g.LiveAPI; s.g.LiveAPI = class extends L { set() { throw new Error('boom') } }; refuses(() => s.ask('live_set_device', { device: dev, changes: [{ name: 'Gain', value: '2 dB' }], reason }), 'internal', /read before you try again/); assert.equal(s.live.open, null)
})
test('the display shows level, agent and last change without leaving its field', () => {
  const s = at(2, {}), seen = () => { const svg = s.p.hero.paint(); for (const [, x, size, t] of svg.matchAll(/<text x="([\d.-]+)" y="[\d.]+" font-size="([\d.]+)"[^>]*>([^<]*)/g)) { assert.ok(+size >= 10); const w = s.p.hero.canvas; w.set_font_size(+size); assert.ok(+x >= 0 && +x + w.text_measure(t)[0] <= 196, t) } return svg }
  assert.match(seen(), /ready/); s.ask('live_create', { kind: 'scene', name: 'W'.repeat(64), reason: 'W'.repeat(120) }, 'W'.repeat(80)); assert.match(seen(), /Control.*tx-1/s); s.ask('live_launch', { action: 'stop', target: 'all', reason }); assert.match(seen(), /tx-2\. This cannot be undone/); s.p.set('access', 0); assert.match(seen(), /Off/)
})

// ------------------------------------------------------------------ the socket, with the real server.js in its own process
const temps = [], stages = [], ends = []
const real = async (level = 2, o = {}) => { const tmp = o.tmp ?? fs.mkdtempSync(path.join(os.tmpdir(), 'ctb-')); if (!o.tmp) temps.push(tmp); const s = new Stage({ node: 'real', tmp, ...o, env: { COMMON_TONE_HOME: tmp, ...o.env } }); stages.push(s); s.dir = path.join(tmp, 'run', 'live'); s.file = () => { try { return fs.readdirSync(s.dir).filter(f => f.endsWith('.json')).map(f => path.join(s.dir, f))[0] } catch { return undefined } }; if (level) { s.p.set('access', level); await s.until(() => s.file() || s.p.hero.g.V.trouble?.[0]) } return s }
after(() => { for (const s of stages) s.end(); for (const e of ends) e(); for (const t of temps) fs.rmSync(t, { recursive: true, force: true }) })
/** A raw line client. */
const dial = async s => {
  const info = JSON.parse(fs.readFileSync(s.file())), c = net.connect(path.join(s.dir, info.endpoint)); ends.push(() => c.destroy()); let buf = ''; const got = []; c.on('error', () => {}); c.on('data', d => { buf += d; let i; while ((i = buf.indexOf('\n')) >= 0) { got.push(JSON.parse(buf.slice(0, i))); buf = buf.slice(i + 1) } }); c.on('close', () => { c.over = true })
  const me = { c, got, info, raw: b => c.write(b), send: v => c.write(JSON.stringify(v) + '\n'), next: () => s.until(() => got.shift()), closed: () => s.until(() => c.over), hello: async () => { me.send({ id: 0, method: 'hello', params: { token: info.token, protocol: [1, 1], client: 'Raw' } }); return me.next() }, call: (id, tool, args = {}) => me.send({ id, method: 'call', params: { tool, args } }) }
  await new Promise((ok, no) => { c.once('connect', ok); c.once('error', no) }); return me
}
test('the address file and its folder are for this user only, the token is long, and Off removes everything', async () => {
  const s = await real(1), v = JSON.parse(fs.readFileSync(s.file())), mode = f => fs.statSync(f).mode & 0o777
  assert.equal(mode(s.file()), 0o600); assert.equal(mode(s.dir), 0o700); assert.equal(mode(path.dirname(s.dir)), 0o700); assert.equal(mode(path.join(s.dir, v.endpoint)), 0o600); assert.match(v.token, /^[0-9a-f]{64}$/)
  assert.deepEqual(Object.keys(v).sort(), ['endpoint', 'pid', 'protocol', 'schema', 'started_ms', 'token']); const c = await dial(s); assert.equal((await c.hello()).result.access, 'read')
  s.p.set('access', 0); await s.until(() => s.gone); await c.closed(); assert.deepEqual(fs.readdirSync(s.dir), []); assert.equal(s.noise, '')
  s.p.set('access', 2); await s.until(() => s.file()); assert.notEqual(JSON.parse(fs.readFileSync(s.file())).token, v.token)
})
test('there is no network port', { skip: process.platform !== 'linux' }, async () => {
  const s = await real(2), inodes = new Set(fs.readdirSync(`/proc/${s.child.pid}/fd`).map(f => { try { return fs.readlinkSync(`/proc/${s.child.pid}/fd/${f}`) } catch { return '' } }).map(l => /socket:\[(\d+)\]/.exec(l)?.[1]).filter(Boolean))
  for (const f of ['tcp', 'tcp6', 'udp', 'udp6']) if (fs.existsSync(`/proc/${s.child.pid}/net/${f}`)) for (const l of fs.readFileSync(`/proc/${s.child.pid}/net/${f}`, 'utf8').split('\n').slice(1)) assert.ok(!inodes.has(l.trim().split(/\s+/)[9]), `${f}: ${l}`)
  assert.ok(inodes.size > 0)
})
test('without the right token nobody gets in, and nothing is said about why', async () => {
  const s = await real(2), info = JSON.parse(fs.readFileSync(s.file()))
  for (const first of [{ id: 1, method: 'hello', params: { token: 'x'.repeat(64), protocol: [1, 1] } }, { id: 1, method: 'hello', params: {} }, { id: 1, method: 'hello', params: { token: [info.token], protocol: [1, 1] } }, { id: 1, method: 'call', params: { tool: 'live_overview', args: {} } }, { id: 1, method: 'hello', params: { token: info.token.slice(0, 63) } }]) { const c = await dial(s); c.send(first); c.call(2, 'live_overview'); assert.deepEqual((await c.next()).error, { code: 'denied', message: 'Not allowed.' }); await c.closed(); assert.equal(c.got.length, 0) }
  for (const raw of ['GET / HTTP/1.1\r\nHost: localhost\r\n\r\n', '[]\n', 'null\n', '\n', Buffer.from([0xff, 0xfe, 10]), 'x'.repeat(5000), '{"a":' + '['.repeat(3000) + '\n']) { const c = await dial(s); c.raw(raw); await c.closed(); assert.ok(c.got.every(g => ['bad_json', 'denied'].includes(g.error.code))) }
  const c = await dial(s); c.send({ id: 1, method: 'hello', params: { token: info.token, protocol: [2, 3] } }); assert.equal((await c.next()).error.code, 'protocol'); assert.equal(s.out.filter(a => a[0] === 'answer').length, 0); assert.equal(s.broken, undefined)
})
test('a silent stranger is dropped after three seconds', async () => { const s = await real(1), c = await dial(s), t = Date.now(); await c.closed(); assert.ok(Date.now() - t > 2500 && Date.now() - t < 20000) })
test('after hello, broken lines are answered and the line goes on; an endless line ends it', async () => {
  const s = await real(1), c = await dial(s); await c.hello(); c.raw('nonsense\n'); assert.equal((await c.next()).error.code, 'bad_json'); c.send({ id: 5, method: 'eval' }); assert.deepEqual([(await c.next()).error.code], ['unknown_method'])
  for (const p of [null, {}, { tool: 1, args: {} }, { tool: 'live_overview' }, { tool: 'live_overview', args: [] }]) { c.send({ id: 6, method: 'call', params: p }); assert.equal((await c.next()).error.code, 'bad_argument') }
  c.raw('{"id":7,"method":"call","par'); await new Promise(r => setTimeout(r, 30)); c.raw('ams":{"tool":"live_overview","args":{}}}\n{"id":8,"method":"call","params":{"tool":"live_selection","args":{}}}\n'); assert.equal((await c.next()).id, 7); assert.equal((await c.next()).id, 8)
  c.raw('y'.repeat(300 * 1024)); assert.equal((await c.next()).error.code, 'too_long'); await c.closed(); const d = await dial(s); assert.ok((await d.hello()).result)
})
test('a flood is slowed down, Live sees no more than it should, and others still get in', async () => {
  const s = await real(1), c = await dial(s); await c.hello(); const n = 2000; for (let k = 1; k <= n; k++) c.call(k, 'live_overview'); await s.until(() => c.got.length === n, 15000)
  const ok = c.got.filter(g => g.result).length; assert.ok(ok >= 16 && ok <= 60, `${ok} answered`); assert.ok(c.got.filter(g => g.error).every(g => ['busy', 'rate_limited'].includes(g.error.code) && g.error.retry_ms > 0)); const d = await dial(s); await d.hello(); d.call(1, 'live_selection'); assert.ok((await d.next()).result)
  const more = []; for (let k = 0; k < 4; k++) more.push(await dial(s).catch(() => null)); await s.until(() => more.some(m => !m || m.c.over)); assert.ok(more.filter(m => m && !m.c.over).length <= 2)
})
test('one request after another is also limited, and a queue behind a slow Live has an end', async () => {
  const s = await real(1), c = await dial(s); await c.hello(); let limited = 0, fine = 0; const start = Date.now()
  // Three at a time, because on a busy machine one after another may be slower than the limit of 20 a second. The limit itself is checked against the time that has passed.
  for (let k = 0; k < 900 && !limited; k += 3) { for (let j = 0; j < 3; j++) c.call(k + j, 'live_selection'); for (let j = 0; j < 3; j++) { const e = (await c.next()).error; if (e) { assert.equal(e.code, 'rate_limited'); limited++ } else fine++ } }
  assert.ok(limited && fine >= 40 && fine <= 41 + 20 * (Date.now() - start) / 1000, `${fine} answered in ${Date.now() - start} ms, ${limited} refused`)
  const t = await real(1), d = await dial(t), say = t.say.bind(t), hold = []; await d.hello(); t.say = (...m) => m[0] === 'n_ask' ? hold.push(m) : say(...m); for (let k = 0; k < 20; k++) d.call(k, 'live_selection'); await t.until(() => d.got.length === 4); assert.ok(d.got.every(g => g.error.code === 'busy')); assert.equal(hold.length, 1)
})
test('an agent client that closes stdin still gets the answer it is waiting for', async () => {
  const s = await real(1), a = agent(s.tmp), say = s.say.bind(s), hold = []; s.say = (...m) => m[0] === 'n_ask' ? hold.push(m) : say(...m); a.rpc('tools/call', { name: 'live_selection', arguments: {} }); const done = a.end(); await s.until(() => hold.length); await new Promise(r => setTimeout(r, 100)); say(...hold.shift()); assert.equal(await done, 0); assert.equal(a.all[0].result.isError, false)
})
test('answers of a slow Live reach the one who asked, and Off in the middle ends the call', async () => {
  const s = await real(2), a = await dial(s), b = await dial(s); await a.hello(); await b.hello(); const hold = []; const node = s.p.node, say = s.say.bind(s); s.say = (...m) => m[0] === 'n_ask' ? hold.push(m) : say(...m)
  a.call(1, 'live_selection'); await s.until(() => hold.length); b.call(2, 'live_overview'); await new Promise(r => setTimeout(r, 40)); assert.equal(hold.length, 1); say(...hold.shift()); assert.equal((await a.next()).id, 1); await s.until(() => hold.length); s.p.set('access', 0); say(...hold.shift()); await b.closed(); assert.equal(b.got.filter(g => g.result).length, 0); assert.ok(node)
})
test('a second Bridge stays off, a dead one is cleaned up, and COMMON_TONE_AGENT=off wins', async () => {
  const a = await real(1), b = await real(2, { tmp: a.tmp }); await b.until(() => b.p.hero.g.V.trouble?.[0]); assert.match(b.p.hero.g.V.trouble[0], /another Bridge/); assert.equal(b.p.params.access.value, 0); assert.equal(fs.readdirSync(a.dir).length, 2)
  a.child.kill('SIGKILL'); await a.until(() => a.gone); assert.equal(fs.readdirSync(a.dir).length, 2); b.p.set('access', 1); await b.until(() => b.file() && fs.readdirSync(a.dir).length === 2 && JSON.parse(fs.readFileSync(b.file())).pid === b.child.pid); assert.ok((await (await dial(b)).hello()).result)
  const c = await real(2, { env: { COMMON_TONE_AGENT: 'off' } }); await c.until(() => c.p.params.access.value === 0); assert.match(c.p.hero.g.V.trouble[0], /COMMON_TONE_AGENT/); assert.equal(c.file(), undefined)
})
test('a folder that is not ours to trust is refused', async () => { const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'ctb-')); temps.push(tmp); fs.mkdirSync(path.join(tmp, 'run')); fs.mkdirSync(path.join(tmp, 'else')); fs.symlinkSync(path.join(tmp, 'else'), path.join(tmp, 'run', 'live')); const s = await real(1, { tmp }); assert.match(s.p.hero.g.V.trouble[0], /not a folder/); assert.deepEqual(fs.readdirSync(path.join(tmp, 'else')), []) })

// ------------------------------------------------------------------ the MCP program, from its built single file
const agent = (tmp, more = {}) => {
  const c = spawn(process.execPath, [MCP], { env: { PATH: process.env.PATH, HOME: tmp, COMMON_TONE_HOME: tmp, ...more } }); ends.push(() => c.kill()); let buf = '', id = 0; const all = [], wait = new Map(); c.err = ''; c.stderr.on('data', d => { c.err += d })
  c.stdout.on('data', d => { buf += d; let i; while ((i = buf.indexOf('\n')) >= 0) { const m = JSON.parse(buf.slice(0, i)); buf = buf.slice(i + 1); assert.equal(m.jsonrpc, '2.0'); all.push(m); wait.get(m.id)?.(m) } })
  const rpc = (method, params) => new Promise(ok => { const n = ++id; wait.set(n, ok); c.stdin.write(JSON.stringify({ jsonrpc: '2.0', id: n, method, params }) + '\n') })
  return { c, all, rpc, raw: t => c.stdin.write(t), tool: async (name, args = {}) => { const { result: r } = await rpc('tools/call', { name, arguments: args }); assert.deepEqual(JSON.parse(r.content[0].text), r.structuredContent); return { ...r.structuredContent, isError: r.isError } }, end: () => new Promise(ok => { c.on('exit', ok); c.stdin.end() }) }
}
test('an agent works on the Set through the whole chain', async () => {
  const s = await real(2), a = agent(s.tmp), hi = (await a.rpc('initialize', { protocolVersion: '2025-06-18', capabilities: {}, clientInfo: { name: 'Claude Code', version: '1' } })).result; assert.equal(hi.protocolVersion, '2025-06-18'); assert.ok(hi.instructions.length < 2000); a.raw('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
  const list = (await a.rpc('tools/list')).result.tools; assert.deepEqual(list.map(t => t.name), TOOLS.map(t => t.name)); assert.ok(list.every(t => t.inputSchema.additionalProperties === false && ['readOnlyHint', 'destructiveHint', 'idempotentHint', 'openWorldHint'].every(h => typeof t.annotations[h] === 'boolean')))
  const o = await a.tool('live_overview'), clip = o.tracks[1].clips[0].clip, r = await a.tool('live_get_notes', { clip }), w = await a.tool('live_set_notes', { clip, mode: 'replace', version: r.version, notes: r.notes.map(n => [n[0] + 12, ...n.slice(1)]), reason: 'Octave up' })
  assert.equal(w.status, 'landed'); assert.deepEqual(names(s).map(n => n[0]), [48, 48, 55, 48]); assert.equal(s.p.hero.g.V.state[2], 'Claude Code'); assert.equal((await a.tool('live_overview')).last_changes[0].by, 'Claude Code')
  assert.equal((await a.tool('live_undo')).status, 'landed'); assert.deepEqual(names(s).map(n => n[0]), [36, 36, 43, 36]); const big = await a.tool('live_set_notes', { clip, mode: 'add', notes: Array.from({ length: 1000 }, (_, k) => [40 + k % 40, 20 + Math.floor(k / 40), 0.9, 80]), reason: 'Größe 😀' }); assert.equal(big.written, 1000); assert.equal(s.p.hero.g.V.last[1], 'Größe 😀')
  const bad = await a.tool('live_set_device', { device: 'device-1', changes: [], reason }); assert.equal(bad.isError, true); assert.equal(bad.code, 'bad_argument'); s.p.set('access', 1); assert.equal((await a.tool('live_undo')).code, 'read_only'); s.p.set('access', 0); await s.until(() => s.gone); const none = await a.tool('live_overview'); assert.equal(none.code, 'no_bridge'); assert.match(none.message, /Access to Read/)
  const token = a.all.concat(s.out).map(x => JSON.stringify(x)).join(); assert.doesNotMatch(token, /[0-9a-f]{64}/); assert.equal(await a.end(), 0); assert.equal(a.c.err, '')
})
test('the 2026-07-28 generation works without initialize', async () => {
  const s = await real(1), a = agent(s.tmp), _meta = { 'io.modelcontextprotocol/protocolVersion': '2026-07-28', 'io.modelcontextprotocol/clientInfo': { name: 'New Agent', version: '1' }, 'io.modelcontextprotocol/clientCapabilities': {} }
  const d = (await a.rpc('server/discover', { _meta })).result; assert.ok(d.supportedVersions.includes('2026-07-28')); assert.equal(d.resultType, 'complete'); assert.equal(typeof d.ttlMs, 'number'); assert.ok(['public', 'private'].includes(d.cacheScope))
  const l = (await a.rpc('tools/list', { _meta })).result; assert.equal(l.resultType, 'complete'); assert.equal(l.tools.length, TOOLS.length); const r = (await a.rpc('tools/call', { _meta, name: 'live_overview', arguments: {} })).result; assert.equal(r.resultType, 'complete'); assert.equal(r.isError, false); assert.equal((await a.rpc('tools/list', { _meta: { ..._meta, 'io.modelcontextprotocol/protocolVersion': '1999-01-01' } })).error.code, -32022); await a.end()
})
test('nothing but JSON-RPC on stdout, whatever comes in', async () => {
  const a = agent(path.join(os.tmpdir(), 'ctb-nowhere')); a.raw('junk\n\n[]\nnull\n{"jsonrpc":"2.0","id":{},"method":"ping"}\n{"jsonrpc":"1.0","id":"old","method":"ping"}\n{"jsonrpc":"2.0","id":"q","method":5}\n'); assert.equal((await a.rpc('ping')).result !== undefined, true); assert.equal((await a.rpc('nope')).error.code, -32601); assert.equal((await a.rpc('tools/call', { name: 'rm' })).error.code, -32602); assert.equal((await a.rpc('tools/call')).error.code, -32602)
  assert.equal(a.all.filter(m => m.error).length, 9); a.rpc('tools/call', { name: 'live_overview', arguments: {} }); assert.equal(await a.end(), 0); assert.equal(a.all.at(-1).result.structuredContent.code, 'no_bridge')
})
test('planted address files are not followed', async () => {
  const s = await real(1), good = s.file(), v = JSON.parse(fs.readFileSync(good)), a = agent(s.tmp); let hits = 0; const trap = net.createServer(c => { hits++; c.destroy() }); ends.push(() => trap.close()); const spot = path.join(s.dir, '00000000.sock'); await new Promise(ok => trap.listen(spot, ok))
  const plant = async (name, body, mode = 0o600) => { const f = path.join(s.dir, name); fs.writeFileSync(f, body); fs.chmodSync(f, mode); const r = await a.tool('live_selection'); fs.unlinkSync(f); assert.equal(r.isError, false, JSON.stringify(r)); return r }, fake = JSON.stringify({ ...v, endpoint: '00000000.sock' })
  await plant('00000000.json', fake, 0o644); await plant('00000001.json', fake); await plant('00000000.json', JSON.stringify({ ...v, endpoint: '../x.sock' })); await plant('00000000.json', fake + ' '.repeat(20000)); await plant('00000000.json', '{'); await plant('0000.json', fake); assert.equal(hits, 0)
  const link = path.join(s.dir, '00000000.json'), target = path.join(s.tmp, 'target'); fs.writeFileSync(target, fake, { mode: 0o600 }); fs.symlinkSync(target, link); await a.tool('live_selection'); assert.equal(hits, 0); fs.unlinkSync(link)
  await plant('00000000.json', fake); assert.equal(hits, 1, 'the trap itself must work'); trap.close(); await a.end()
})
test('--check tells a person in one line whether it works', async () => {
  const s = await real(1), run = home => new Promise(ok => { const c = spawn(process.execPath, [MCP, '--check'], { env: { PATH: process.env.PATH, HOME: home, COMMON_TONE_HOME: home } }); let t = ''; c.stdout.on('data', d => { t += d }); c.stderr.on('data', d => { t += d }); c.on('exit', code => ok([code, t])) }); assert.deepEqual(await run(s.tmp), [0, 'Bridge answers. 4 tracks, 120 BPM, access: read.\n']); const [code, t] = await run(os.tmpdir() + '/nowhere'); assert.equal(code, 1); assert.match(t, /No Bridge/)
})
