import { test } from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { Song, Stage, IDS } from './stage.mjs'

const near = (a, b, e = 0.003, m = '') => assert.ok(Math.abs(a - b) <= e, `${m} ${a}, expected ${b}`)
/** Lens on track 1, a synth on track 2 (selected), a rack inside a rack on track 3. */
function set(first = 1, { swap = false } = {}) {
  const s = new Song(first), lens = s.me = s.device('Lens', [s.param('Slot 1 Map')]), cut = s.param('Cutoff Freq', 40, 20, 220), reso = s.param('Resonance', 0.25), mode = s.param('Mode', 0, 0, 4, { is_quantized: 1 }), deep = s.param('Drive', 0.5), macro = s.param('Macro 1', 10, 0, 127)
  const synth = s.device('Bass Synth', [cut, reso, mode]), rack = s.rack('Outer', [macro], [[s.rack('Inner', [], [[s.device('Fuzz', [deep])]])]])
  const add = [() => s.track('1-MIDI', [lens]), () => s.track('2-Bass', [synth]), () => s.track('3-Drums', [rack])]; if (swap === 'reverse') add.reverse(); if (swap === 'rotate') add.push(add.shift()); add.forEach(f => f())
  s.view = { track: s.root.tracks.find(t => t.name === '2-Bass'), device: synth, parameter: lens.parameters[0] }
  return { s, lens, synth, cut, reso, mode, deep, macro }
}
/** Click a parameter with the mouse, then switch Map on. */
const map = (st, i, q) => { st.song.view.parameter = q; st.wait(150); st.set(`map_${i}`, 1).wait(150); assert.equal(st.slot(i).state, 'mapped') }

test('the channels are those of ct-core, in the same order', () => {
  const rs = fs.readFileSync(new URL('../../../crates/ct-core/src/camera.rs', import.meta.url), 'utf8').split('CHANNELS: &')[1].split('];')[0]
  assert.deepEqual([...rs.matchAll(/\("(\w+)",/g)].map(m => m[1]), IDS); const st = new Stage(set().s, { camera: false })
  assert.deepEqual([...st.g.IDS], IDS); IDS.forEach((id, i) => { st.osc(id, (i + 1) / 20); st.wait(60); near(st.p.hero.g.V.seen[i], (i + 1) / 20, 0.0026) })
})
test('at default settings a pinch plays, higher hands play higher notes of the scale, opening ends the note', () => {
  const st = new Stage(set().s); assert.deepEqual(st.notes(), [])
  for (const [h, pitch] of [[0, 60], [0.5, 67], [1, 72], [0.13, 62]]) { st.cam({ right_height: h, right_pinch: 1 }); const [on, ...more] = st.notes(); assert.equal(on[0], pitch); assert.ok(on[1] > 100); assert.equal(more.length, 0); st.cam({ right_height: h }); assert.deepEqual(st.notes(), [[pitch, 0]]) }
  st.song.root.scale_intervals = [0, 3, 5, 7, 10]; st.song.root.root_note = 2; st.wait(300); st.cam({}, 900); const got = new Set()
  for (let h = 0; h <= 1; h += 0.05) { st.cam({ right_height: h, right_pinch: 1 }).cam({}); for (const [n, v] of st.notes()) if (v) got.add(n % 12) }
  assert.deepEqual([...got].sort((a, b) => a - b), [0, 2, 5, 7, 9])                                                                  // D minor pentatonic
})
test('a hand that leaves the picture ends its note without running down the scale; a lighter pinch can still move', () => {
  const st = new Stage(set().s); st.cam({ right_pinch: 1, right_height: 0.95 }, 500); st.notes(); st.cam({ right_pinch: t => 1 - t / 600, right_height: t => 0.95 * (1 - t / 600) }, 600).cam({}); assert.deepEqual(st.notes(), [[72, 0]])
  st.cam({ right_pinch: 1 }, 200).cam({ right_pinch: 0.75 }, 2500); st.notes(); st.cam({ right_pinch: 0.75, right_height: 0.95 }, 200); assert.deepEqual(st.notes(), [[72, 127], [60, 0]].map(([n, v]) => [n, v && st.g.held.velocity]))
})
test('velocity follows the speed of the pinch; Touch 0 gives 100', () => {
  const hit = (ms, touch) => { const st = new Stage(set().s); st.set('touch', touch); st.cam({ right_pinch: t => Math.min(1, t / ms) }, ms + 99); return st.notes()[0][1] }
  assert.ok(hit(100, 100) > hit(400, 100) + 15 && hit(400, 100) > hit(1500, 100) + 10); assert.equal(hit(100, 0), 100); assert.equal(hit(1500, 0), 100)
})
test('a trembling pinch plays once, a trembling height does not trill, a moving one plays the scale without gaps', () => {
  const st = new Stage(set().s); st.cam({ right_pinch: t => 0.6 + 0.04 * Math.sin(t) }, 2000); assert.equal(st.notes().filter(n => n[1]).length, 1); st.cam({}); st.notes()
  st.cam({ right_pinch: 1, right_height: t => 0.5 + 0.02 * Math.sin(t) }, 2000); assert.equal(st.notes().length, 1); st.cam({}); st.notes()
  st.cam({ right_pinch: 1, right_height: t => t / 2000 }, 2000).cam({}); const all = st.notes(), down = new Set()
  assert.deepEqual(all.filter(n => n[1]).map(n => n[0]), [60, 62, 64, 65, 67, 69, 71, 72]); for (const [i, [n, v]] of all.entries()) { v ? down.add(n) : down.delete(n); if (i < all.length - 1) assert.ok(down.size > 0) } assert.equal(down.size, 0)
})
test('CC mode sends 127 and 0 as plain MIDI bytes; Off sends nothing; changing Play ends what sounds', () => {
  const st = new Stage(set().s); st.set('play', 2).set('cc', 74).cam({ right_pinch: 1 }); st.set('cc', 75).cam({}); assert.deepEqual(st.bytes(), [176, 74, 127, 176, 74, 0]); assert.deepEqual(st.notes(), [])
  st.set('play', 1).cam({ right_pinch: 1 }).set('play', 0).wait(1); assert.equal(st.notes().at(-1)[1], 0); st.cam({}).cam({ right_pinch: 1 }); assert.deepEqual([st.notes(), st.bytes()], [[], []])
})
test('notes of the track pass straight to the output and never enter the script', () => {
  const st = new Stage(set().s, { camera: false }); let calls = 0; const f = st.g.note; st.g.note = (...a) => { calls++; f(...a) }
  st.p.note(61, 99); st.p.note(61, 0); assert.deepEqual([st.notes(), calls], [[[61, 99], [61, 0]], 0])
})
test('Map takes the parameter clicked before; the parameter glides from where it stood, never jumps, and follows Low, High and Curve', () => {
  const { s, cut } = set(), st = new Stage(s); st.set('smooth_1', 100); map(st, 1, cut); assert.equal(st.slot(1).label, 'Cutoff Freq')
  let last = 0.1, seen = false; for (let t = 0; t < 1500; t += 5) { if (t % 35 === 0) st.osc('right_height', 1); st.wait(5); const o = st.out(1); if (o.id) { seen = true; assert.equal(o.id, cut.id); assert.ok(Math.abs(o.value - last) < 0.05, `jump ${last} to ${o.value}`); last = o.value } } assert.ok(seen); near(last, 1)
  for (const [low, high, curve, v, want] of [[20, 80, 0, 0.5, 0.5], [20, 80, 0, 0, 0.2], [80, 20, 0, 0.25, 0.65], [0, 100, 100, 0.5, 0.0625], [0, 100, -100, 0.5, 0.5 ** 0.25], [0, 100, 50, 0.5, 0.25]]) { st.set('low_1', low).set('high_1', high).set('curve_1', curve).cam({ right_height: v }, 1500); near(st.out(1).value, want, 0.001, `${[low, high, curve, v]}`) }
})
test('the output stands at the value of the parameter for a while before it takes over, so the signal has arrived', () => {
  const { s, reso } = set(), st = new Stage(s, { camera: false }); map(st, 1, reso); let stood = 0; st.osc('right_height', 1); for (let t = 0; t < 200 && !st.out(1).id; t++) { st.wait(1); if (st.out(1).value === 0.25) stood++ } assert.ok(stood >= 40, `${stood} ms`); assert.equal(st.out(1).id, reso.id)
})
test('Smooth is the time for two thirds of the way', () => {
  for (const ms of [0, 200, 1000]) { const { s, reso } = set(), st = new Stage(s); map(st, 1, reso); st.set('smooth_1', 0).cam({}, 400); st.set('smooth_1', ms); let t = 0; while (st.out(1).value < 1 - Math.exp(-1) && t < 3000) { if (t % 30 === 0) st.osc('right_height', 1); st.wait(1); t++ } assert.ok(t >= ms - 5 && t <= ms + 45, `${ms} took ${t}`) }
})
test('a menu parameter moves in whole steps', () => { const { s, mode } = set(), st = new Stage(s); map(st, 1, mode); st.set('smooth_1', 0); const got = new Set(); st.cam({}, 200); for (let v = 0; v <= 1; v += 0.02) { st.cam({ right_height: v }); st.wait(20); got.add(st.out(1).value * 4) } assert.deepEqual([...got], [0, 1, 2, 3, 4]) })
test('without a click, Map waits and takes the next control that is turned: the way on Push. Several slots fill in order', () => {
  const { s, lens, cut, reso, synth } = set(), st = new Stage(s); st.set('map_1', 1).set('map_2', 1).wait(400); assert.deepEqual([st.slot(1).state, st.slot(2).state], ['waiting', 'waiting']); assert.match(st.p.hero.paint(), /Slot 1: now turn/)
  lens.parameters[0].value = 1; st.wait(400); assert.equal(st.slot(1).state, 'waiting')
  reso.value = 0.3; st.wait(300); assert.equal(st.slot(1).label, 'Resonance'); cut.value = 90; st.wait(300); assert.equal(st.slot(2).label, 'Cutoff Freq')
  const volume = s.root.tracks[1].mixer_device.volume; st.set('map_3', 1).wait(400); volume.value = 0.5; st.wait(300); assert.equal(st.slot(3).label, 'Track Volume'); reso.value = 0.9; st.wait(500); assert.equal(st.slot(4).state, 'free')
})
test('Map ignores Lens itself, automation, and what another slot or a macro already moves', () => {
  const { s, lens, cut, reso, mode } = set(), st = new Stage(s); s.view.parameter = cut; st.wait(150); s.view.parameter = lens.parameters[0]; st.wait(150).set('map_1', 1).wait(150); assert.equal(st.slot(1).label, 'Cutoff Freq')
  st.set('map_2', 1).wait(300); assert.equal(st.slot(2).state, 'waiting'); cut.automation_state = reso.automation_state = 1; reso.value = 0.8; st.wait(300); assert.equal(st.slot(2).state, 'waiting')
  mode.is_enabled = 0; s.view.parameter = mode; st.wait(300); assert.equal(st.slot(2).state, 'busy'); assert.match(st.p.hero.paint(), /already moves this/); mode.is_enabled = 1; mode.value = 2; st.wait(300); assert.equal(st.slot(2).label, 'Mode')
})
test("Live's own mapping mode is used where it exists, and left again", () => {
  const { s, deep, macro, lens } = set(); s.view.mapping = 0; s.view.pointed = macro; const st = new Stage(s); st.set('map_1', 1).wait(300); assert.equal(s.view.mapping, lens.id); assert.equal(st.slot(1).state, 'waiting')
  s.view.pointed = lens.parameters[0]; st.wait(300); assert.equal(st.slot(1).state, 'waiting'); s.view.pointed = deep; st.wait(300); assert.deepEqual([st.slot(1).label, s.view.mapping], ['Drive', 0]); st.set('map_2', 1).wait(200); assert.equal(s.view.mapping, lens.id); st.set('map_2', 0).wait(200); assert.equal(s.view.mapping, 0)
})
test('Map off lets the parameter go and forgets it', () => { const { s, reso } = set(), st = new Stage(s); map(st, 1, reso); st.cam({}, 300); assert.equal(st.out(1).id, reso.id); st.set('map_1', 0).wait(100); assert.equal(st.out(1).id, 0); assert.deepEqual(st.save().targets.target_1, [0]); st.cam({ right_height: 1 }, 300); assert.equal(st.out(1).id, 0) })

test('mapping survives saving: same place, moved tracks, new ids, racks in racks, mixers and returns', () => {
  const a = set(), st = new Stage(a.s), ret = a.s.track('A-Reverb', [a.s.device('Hall é, "big"', [a.s.param('Decay $1; Time', 0.5)])], a.s.root.return_tracks)
  map(st, 1, a.cut); map(st, 2, a.deep); map(st, 3, a.s.root.tracks[1].mixer_device.panning); map(st, 4, ret.devices[0].parameters[0]); map(st, 5, a.s.root.master_track.mixer_device.volume); const saved = JSON.parse(JSON.stringify(st.save()))
  for (const v of Object.values(saved.targets)) assert.ok(v.length === 1 || /^[A-Za-z0-9_]+$/.test(v[1]), v[1])
  for (const swap of [false, 'reverse', 'rotate']) {
    const b = set(5000, { swap }), rt = b.s.track('A-Reverb', [b.s.device('Hall é, "big"', [b.s.param('Decay $1; Time', 0.5)])], b.s.root.return_tracks), next = new Stage(b.s, { saved }); next.cam({ left_height: 1 }, 600)
    const want = [b.cut, b.deep, b.s.root.tracks.find(t => t.name === '2-Bass').mixer_device.panning, rt.devices[0].parameters[0], b.s.root.master_track.mixer_device.volume].map(q => q.id)
    assert.deepEqual([1, 2, 3, 4, 5].map(i => next.out(i).id), want, `swap ${swap}`); assert.deepEqual([6, 7, 8].map(i => next.slot(i).state), ['free', 'free', 'free'])
  }
})
test('opening a Set takes nothing over until the camera speaks, and an empty Map does not grab the first control that moves', () => {
  const a = set(), st = new Stage(a.s); map(st, 1, a.cut); const saved = st.save(); saved.params.map_2 = 1; const b = set(300), next = new Stage(b.s, { saved, camera: false }); assert.equal(next.slot(1).state, 'mapped'); b.reso.value = 0.9; next.wait(2000); assert.deepEqual([next.out(1).id, next.slot(2).state], [0, 'free'])
})
test('a target that moves is followed, a deleted one is reported, undo brings it back', () => {
  const { s, synth, cut } = set(), st = new Stage(s); map(st, 1, cut); const before = st.save().targets.target_1[1]; s.root.tracks.reverse(); s.root.tracks.push(s.root.tracks.shift()); st.wait(1200); assert.notEqual(st.save().targets.target_1[1], before)
  const t = s.root.tracks.find(x => x.devices.includes(synth)); t.devices = []; st.cam({}, 1500); assert.equal(st.slot(1).state, 'gone'); assert.match(st.p.hero.paint(), /Lost: Cutoff/); t.devices = [synth]; st.cam({}, 2500); assert.deepEqual([st.slot(1).state, st.out(1).id], ['mapped', cut.id])
})
test('renamed tracks, devices and macros are found again, because the stored names stay up to date', () => {
  const a = set(), st = new Stage(a.s); map(st, 1, a.cut); map(st, 2, a.macro); const rename = x => { x.s.root.tracks[1].name = 'Low end'; x.synth.name = 'My Bass' }; rename(a); st.wait(1200); const saved = st.save()
  const b = set(700, { swap: 'rotate' }); b.s.root.tracks.find(t => t.name === '2-Bass').name = 'Low end'; b.synth.name = 'My Bass'; const next = new Stage(b.s, { saved }); next.cam({}, 300); assert.deepEqual([1, 2].map(i => next.out(i).id), [b.cut.id, b.macro.id])
  const c = set(900); rename(c); c.macro.name = 'Dirt'; const last = new Stage(c.s, { saved }); last.cam({}, 300); assert.deepEqual([last.out(2).id, last.slot(2).label], [c.macro.id, 'Dirt'])
})
test('a device with the same name on another track is not taken for a deleted one', () => {
  const a = set(), st = new Stage(a.s); map(st, 1, a.cut); const saved = st.save(), b = set(400); b.s.root.tracks[1].devices = []; b.s.track('9-Other', [b.s.device('Bass Synth', [b.s.param('Cutoff Freq', 40, 20, 220)])]); const next = new Stage(b.s, { saved }); next.cam({}, 1500); assert.deepEqual([next.slot(1).state, next.out(1).id], ['gone', 0])
})
test('undo of a mapping, seen as a changed stored target, lets go', () => { const { s, cut } = set(), st = new Stage(s); map(st, 1, cut); st.cam({}, 300); const n = st.p.find('pattr')[0]; n.in([0], 0); st.wait(100); assert.deepEqual([st.out(1).id, st.slot(1).state], [0, 'free']) })

test('camera lost: said after half a second; Hold keeps the value, Return glides back and frees the knob, both go on when it comes back', () => {
  for (const lost of [0, 1]) {
    const { s, reso } = set(), st = new Stage(s); st.set('lost', lost); map(st, 1, reso); st.cam({ right_height: 0.9 }, 1500); near(st.out(1).value, 0.9)
    st.wait(400); assert.match(st.p.hero.paint(), /Camera is live/); st.wait(180); assert.match(st.p.hero.paint(), lost ? /Camera lost, parameters return/ : /Camera lost, parameters hold/)
    let last = st.out(1).value; for (let i = 0; i < 200; i++) { st.wait(10); const v = st.out(1).value; assert.ok(Math.abs(v - last) < 0.09); last = v } near(last, lost ? 0.25 : 0.9); assert.equal(st.out(1).id, lost ? 0 : reso.id)
    st.cam({ right_height: 0.6 }, 1500); near(st.out(1).value, 0.6); assert.equal(st.out(1).id, reso.id)
  }
})
test('a note never hangs when the camera stops, and none starts by itself when it comes back', () => { const st = new Stage(set().s); st.cam({ right_pinch: 1 }); st.wait(700); assert.deepEqual(st.notes().map(n => n[1] > 0), [true, false]); st.cam({ right_pinch: 1 }, 300); assert.deepEqual(st.notes(), []); st.cam({}).cam({ right_pinch: 1 }); assert.equal(st.notes().length, 1) })
test('Freeze holds parameters and notes, also when the camera is gone, and lets go afterwards', () => {
  const { s, reso } = set(), st = new Stage(s); st.set('lost', 1); map(st, 1, reso); st.cam({ right_height: 0.7, right_pinch: 1 }, 1500); st.notes(); st.set('freeze', 1).cam({}, 600).wait(2000); near(st.out(1).value, 0.7); assert.deepEqual(st.notes(), []); st.cam({}, 99).cam({ right_pinch: 1 }, 99); assert.deepEqual(st.notes(), []); st.wait(900); st.set('freeze', 0).wait(1500); assert.equal(st.notes().length, 1); near(st.out(1).value, 0.25)
  st.cam({}, 99); st.set('freeze', 1).cam({ right_pinch: 1 }, 99).set('freeze', 0).cam({ right_pinch: 1 }, 99); assert.deepEqual(st.notes(), [])
})
test('two Lenses share the port; when the first is removed the second takes over', () => {
  const bus = { names: new Map(), ports: {} }, a = new Stage(set().s, { bus, camera: false }), b = new Stage(set().s, { bus, camera: false }); b.p.clock.advance(0)
  for (let i = 0; i < 10; i++) { a.osc('right_height', 0.5); a.wait(33); b.wait(33) } near(b.p.hero.g.V.seen[0], 0.5); near(a.p.hero.g.V.seen[0], 0.5); assert.equal(bus.ports[9010], a.p)
  a.remove(); b.wait(5000); assert.equal(bus.ports[9010], b.p); b.cam({ right_height: 0.8 }, 99); near(b.p.hero.g.V.seen[0], 0.8)
})
test('strange messages do nothing: unknown channels, text, NaN, values out of range', () => {
  const st = new Stage(set().s); const u = st.p.udp, say = (...a) => st.p.emit(u, 0, a); st.cam({ right_side: 0.4 }, 99); say('/ct/tail', 1); say('/other', 1); say('/ct/right_side'); say('/ct/right_side', 'x'); say('/ct/right_side', NaN); say('/ct/left_side', 7); say('/ct/left_open', -3); say('/ct/light', Infinity); st.wait(60); const v = st.p.hero.g.V.seen; assert.deepEqual([v[1], v[7], v[8], v[16]], [0.4, 1, 0, 1]); assert.deepEqual(st.p.errors(), [])
})
test('without the Live API the device stays quiet and still plays', () => { const s = new Song(); s.at = () => undefined; const st = new Stage(s); st.set('map_1', 1).cam({ right_pinch: 1 }, 99); assert.equal(st.notes().length, 1); assert.deepEqual(st.p.errors(), []) })
test('ten minutes at random: every parameter value legal, every note ended, no errors', () => {
  let r = 7; const rnd = () => (r = r * 48271 % 2147483647) / 2147483647, { s, cut, reso, mode, deep } = set(), st = new Stage(s), on = new Map(), ids = Object.keys(st.p.params); [cut, reso, mode, deep].forEach((q, i) => map(st, i + 1, q)); st.notes()
  const x = IDS.map(() => rnd()); for (let k = 0; k < 6000; k++) { IDS.forEach((id, i) => { x[i] = Math.min(1, Math.max(0, x[i] + (rnd() - 0.5) * 0.5)); if (rnd() < 0.98) st.osc(id, x[i]) }); if (rnd() < 0.05) { const id = ids[Math.floor(rnd() * ids.length)], q = st.p.params[id].spec, lo = q.parameter_mmin ?? 0; if (!id.startsWith('map')) st.set(id, lo + rnd() * ((q.parameter_mmax ?? 127) - lo)) } st.wait(rnd() < 0.01 ? 900 : 100); for (let i = 1; i <= 4; i++) { const v = st.out(i).value; assert.ok(v >= 0 && v <= 1) }
    for (const [n, v] of st.notes()) { assert.ok(Number.isInteger(n) && n >= 0 && n <= 127 && Number.isInteger(v) && v <= 127); if (v) { assert.ok(!on.has(n), `${n} twice`); on.set(n, v) } else assert.ok(on.delete(n)) } }
  st.set('freeze', 0).wait(5000); for (const [n, v] of st.notes()) v ? on.set(n, v) : on.delete(n); assert.equal(on.size, 0); assert.deepEqual([st.p.errors(), s.log], [[], []])
})
test('the patch holds what a saved Set needs: eight stored-only targets, eight outputs, one port, no unused Push slot', () => {
  const { p } = new Stage(set().s), keep = p.find('pattr'); assert.equal(keep.length, 8); assert.equal(new Set(keep.map(n => n.box.saved_attribute_attributes.valueof.parameter_longname)).size, 8)
  for (const n of keep) { const v = n.box.saved_attribute_attributes.valueof; assert.deepEqual([v.parameter_type, v.parameter_invisible, n.box.saved_object_attributes.parameter_enable], [3, 1, 1]) } assert.deepEqual([p.find('live.remote~').length, p.find('udpreceive').length], [8, 1])
})
