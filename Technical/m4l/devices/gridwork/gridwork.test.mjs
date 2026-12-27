import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Stage, Push, notes, values, rng, on, off, poly, touch, cc } from '../dig/stage.mjs'
import { Patch } from '../../js_harness/patch.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'

const make = (set = {}, o) => new Stage('gridwork', o).sets(set), near = (a, b, e, m = '') => assert.ok(Math.abs(a - b) <= e, `${m} ${a}, expected ${b}`)
const play = (s, from, to, events = []) => { const zero = s.p.clock.now; s.out(); s.run(from, to, events).wait(1500); return s.out(zero) }
const empty = (set, o) => { const s = make({}, o); for (let i = 1; i <= 8; i++) { s.set('lane', i).set('clear', 1).set('clear', 0); s.g.stash = null; if (s.g.lanes[i - 1].length) { s.set('clear', 1); s.g.stash = null; s.set('clear', 0) } } s.g.lanes[8] = []; s.wait(400); s.sets({ lane: 1, ...set }).wait(400); return s }
const step = (s, lane, n, v = {}) => { s.g.lanes[lane][n] = { v: 100, c: 100, r: 1, l: 4, p: 60, k: null, skip: null, until: 0, ...v }; return s }
const grid = (list, ms = 125) => list.map(n => `${Math.round(n.t / ms)}:${n.pitch}`), text = l => JSON.stringify(l)

test('the defaults play a beat at once, in time, and never touch the Set', () => {
  const s = make(), n = notes(play(s, 0, 4)); assert.ok(n.length >= 13); assert.deepEqual(grid(n.filter(x => x.pitch === 36)), ['0:36', '6:36', '10:36']); assert.equal(s.stores, 0); assert.equal(s.p.params.vel.value, 112)
})
test('every Rate starts on its exact time, with swing, at any tempo; Loop Length turns the pattern round', () => {
  const beats = [1, 0.5, 1 / 3, 0.25, 1 / 6, 0.125]
  for (const tempo of [60, 120, 174]) for (let rate = 0; rate < 6; rate++) for (const swing of [50, 67]) {
    const s = empty({ rate, swing, steps: 5 }, { tempo }); for (let i = 0; i < 6; i++) step(s, 0, i, { v: 10 + i, l: 2 }); const n = notes(play(s, 0, 6)), size = beats[rate], ms = 60000 / tempo; assert.equal(n.length, Math.ceil(6 / size - 1e-9))
    n.forEach((x, i) => { near(x.t, (i + (i % 2) * (swing - 50) / 50) * size * ms, 0.01, `rate ${rate} step ${i}`); assert.equal(x.velocity, 10 + i % 5); near(x.end - x.t, size / 2 * ms, 0.01) })
  }
})
test('Ratchet divides a step evenly, also a swung one, and Note Length sets how long it sounds', () => {
  for (const r of [2, 3, 8]) { const n = notes(play(step(empty(), 0, 2, { r, l: 2 }), 0, 4)); assert.equal(n.length, r); n.forEach((x, i) => { near(x.t, 250 + 125 * i / r, 0.01); near(x.end - x.t, Math.max(1, 125 / r / 2), 0.01) }) }
  const w = notes(play(step(empty({ swing: 75 }), 0, 0, { r: 3 }), 0, 1)); near(w[1].t, 187.5 / 3, 0.01); const l = notes(play(step(empty(), 0, 0, { l: 40 }), 0, 4)); near(l[0].end, 1250, 0.01)
})
test('Chance keeps its share, repeats with the same Seed and place, and changes with another', () => {
  const go = (seed, c = 30) => { const s = empty({ seed, steps: 4 }); for (let i = 0; i < 4; i++) step(s, 1, i, { c }); return play(s, 0, 256) }, a = go(3)
  near(notes(a).length / 1024, 0.3, 0.05); assert.equal(text(a), text(go(3))); assert.notEqual(text(a), text(go(4))); assert.equal(notes(go(3, 0)).length, 0); assert.equal(notes(go(3, 100)).length, 1024)
})
test('Write while Live plays: notes land on the nearest step, keep their length, are heard once, and come back next round', () => {
  const s = make({ write: 1 }), first = notes(play(s, 0, 4, [[0.95, on(36, 90)], [1.2, off(36)], [2.3, on(38, 70)], [2.8, off(38)]]), { over: true }); assert.deepEqual(first.map(n => Math.round(n.t)), [0, 0, 250, 475, 1150], 'the starter pattern made way at the first note')
  const again = notes(play(s, 4, 8)); assert.deepEqual(again.map(n => [Math.round(n.t), n.pitch, n.velocity]), [[500, 36, 90], [1125, 38, 70]]); near(again[1].end - again[1].t, 250, 0.01); assert.equal(notes(play(make(), 0, 0.3, [[0.1, on(50)], [0.2, off(50)]])).filter(n => n.pitch === 50).length, 1)
  s.set('write', 0); play(s, 8, 10, [[8.5, on(40)], [9, off(40)]]); assert.equal(notes(play(s, 12, 16)).length, 2, 'Write is off')
})
test('a loop in the arrangement plays what was just written there', () => {
  const s = make({ write: 1 }), a = notes(play(s, 0, 1, [[0.5, on(36)], [0.6, off(36)]])), b = notes(play(s, 0, 1)); assert.ok(a.filter(x => x.pitch === 36).length === 2, 'the starter kick at 0, and your own'); assert.equal(b.length, 1); near(b[0].t, 250, 0.01)
})
test('pressure is recorded over the step and played back, in the form it came in, for all three forms', () => {
  for (const [name, c, press, status] of [['poly', 0, v => poly(36, v), 0xA0], ['channel', 0, v => touch(v), 0xD0], ['mpe', 5, v => touch(v, 5), null]]) {
    const s = make({ write: 1 }), rise = Array.from({ length: 16 }, (_, i) => [1 + (i + 0.5) / 16, press(8 * i)]); play(s, 0, 4, [[1, on(36, 90, c)], ...rise, [2, off(36, c)], [2.01, press(0)]])
    const m = play(s, 4, 8), n = notes(m); assert.equal(n.length, 1); const st = status ?? 0xD0 | n[0].c; if (name === 'mpe') assert.ok(n[0].c > 0)
    const v = m.filter(x => x[1] === st), num = v.map(x => x.at(-1)); assert.ok(num.length > 20, `${name} ${num.length}`); assert.ok(Math.max(...num) > 100 && Math.max(...num) <= 120); assert.equal(num.at(-1), 0, 'and ends at rest')
    for (const x of v.filter(x => x[0] > 560 && x[0] < 940)) near(x.at(-1), (x[0] - 500) / 500 * 120, 13, name)
    for (const [press, top] of [[0, 0], [50, 55], [200, 127]]) { s.set('press', press); const q = play(s, 8, 12).filter(x => (x[1] & 240) === 0xD0 || (x[1] & 240) === 0xA0).map(x => x.at(-1)); near(Math.max(0, ...q), top, 5, `${name} at ${press}`) }
  }
})
test('Send As changes the form; voices at the same time do not disturb each other', () => {
  const k = [0, 20, 40, 60, 80, 100, 120, 120], s = empty({ send: 3 }); step(s, 0, 0, { k, l: 16 }); step(s, 1, 2, { k: k.map(v => v / 4 | 0), l: 8 }); let m = play(s, 0, 4), n = notes(m); assert.notEqual(n[0].c, n[1].c); assert.ok(n.every(x => x.c > 0)); assert.equal(Math.max(...values(m, 0xD0 | n[1].c)), 30); assert.equal(Math.max(...values(m, 0xD0 | n[0].c)), 120)
  s.set('send', 4); m = play(s, 0, 4); const v = values(m, 0xB0, 1); assert.equal(Math.max(...v), 120); assert.equal(v.at(-1), 0); assert.ok(v.slice(0, -1).every((x, i) => !i || x >= v[i - 1]), 'the strongest leads'); assert.equal(notes(m)[0].c, 0)
  s.set('send', 1); m = play(s, 0, 4); assert.equal(Math.max(...values(m, 0xA0, 36)), 120); assert.equal(Math.max(...values(m, 0xA0, 37)), 30)
})
test('a note that sounds while the song jumps, back or forward, keeps its length', () => {
  for (const [from, to] of [[32, 0.25], [0, 32.25]]) { const s = step(empty({ steps: 64 }), 0, 0, { l: 16 }), z = s.p.clock.now; s.run(from, from + 0.5); s.run(to, to + 3).wait(1500); const n = notes(s.out(z)); assert.equal(n.length, 1); near(n[0].end - n[0].t, 500, 35, `${from} to ${to}`) }
})
test('changing Kind or Rate ends what sounds at once', () => {
  for (const id of ['kind', 'rate']) { const s = step(empty({ steps: 64 }), 0, 0, { l: 64 }), z = s.p.clock.now; s.run(0, 4, [[1, () => s.set(id, 1)]]).wait(1500); const n = notes(s.out(z)).filter(x => x.pitch === 36); near(n[0].end, 500, 35, id) }
})
test('in MPE the pattern keeps off the channels that your fingers hold, and off its own', () => {
  const s = empty({ send: 3, steps: 8 }); for (let i = 0; i < 8; i++) step(s, 0, i, { l: 2 }); for (let c = 1; c <= 13; c++) s.send(on(60 + c, 90, c)); const n = notes(play(s, 0, 4), { hanging: true }).filter(x => x.pitch === 36); assert.equal(n.length, 16); assert.ok(n.every(x => x.c > 13), n.map(x => x.c).join())
  for (let c = 1; c <= 13; c++) s.send(off(60 + c, c)); step(s, 1, 0, { l: 64 }); const m = notes(play(s, 0, 4)), long = m.find(x => x.pitch === 37); assert.ok(m.filter(x => x.pitch === 36 && x.t < long.end).every(x => x.c !== long.c))
})
test('Write while Live stands still fills step after step, with pressure and chords, and Step shows the next one', () => {
  const s = make({ write: 1, steps: 4 }); s.send(on(36, 80), poly(36, 60)).wait(200); s.send(poly(36, 100)).wait(200); s.send(on(38, 90)).wait(100); s.send(off(36), off(38)).wait(400); assert.equal(s.p.params.step.value, 2)
  s.send(on(42, 70)).wait(50); s.send(off(42)).wait(400); assert.equal(s.p.params.step.value, 3); s.wait(300); assert.equal(s.p.params.vel.value, 0, 'an empty step shows velocity 0'); s.set('write', 0); const n = notes(play(s, 0, 1)); assert.deepEqual(grid(n), ['0:36', '0:38', '1:42']); assert.ok(s.g.lanes[0][0].k[0] === 60 && s.g.lanes[0][0].k[7] === 100)
})
test('eight unknown pads find lanes of their own; a ninth is heard but not written', () => {
  const s = make({ write: 1 }), l = [51, 53, 55, 57, 59, 61, 63, 65, 67]; for (const p of l) { s.send(on(p)).wait(20); s.send(off(p)).wait(300) } const n = notes(play(s, 0, 4)); assert.deepEqual(n.map(x => x.pitch), l.slice(0, 8)); assert.equal(s.out().length, 0)
})
test('the dials follow Step, change it, fill it and empty it; Step 0 changes the whole lane but never empties it', () => {
  const s = make(); s.set('step', 7).wait(300); assert.equal(s.p.params.vel.value, 88); s.set('vel', 50).set('chance', 40).set('ratchet', 2).set('length', 2.5); assert.deepEqual((({ v, c, r, l }) => [v, c, r, l])(s.g.lanes[0][6]), [50, 40, 2, 10]); s.set('step', 1).wait(300)
  assert.deepEqual(['vel', 'chance', 'ratchet', 'length'].map(k => s.p.params[k].value), [112, 100, 1, 1]); assert.equal(s.g.lanes[0][0].v, 112, 'choosing a step changes nothing')
  s.set('step', 3).wait(300); assert.equal(s.p.params.vel.value, 0); s.set('chance', 70).set('vel', 60); assert.equal(s.g.lanes[0][2].c, 70); s.set('vel', 0); assert.equal(s.g.lanes[0][2], undefined)
  s.set('step', 0).wait(300); s.set('vel', 30).set('vel', 0); assert.equal(s.g.lanes[0].filter(Boolean).map(x => x.v).join(), '1,1,1'); s.set('lane', 7).wait(300); assert.equal(s.p.params.note.value, 42); s.set('note', 46); assert.ok(notes(play(s, 0, 4)).some(x => x.pitch === 46))
})
test('Clear Lane empties one lane, turning it off brings it back, but never over new steps', () => {
  const s = make({ lane: 3 }), of = p => notes(play(s, 0, 4)).filter(n => n.pitch === p).length, before = of(38); s.set('clear', 1); assert.equal(of(38), 0); assert.equal(of(36), 3); s.set('clear', 0); assert.equal(of(38), before); s.set('clear', 1).set('step', 2).wait(300); s.set('vel', 99).set('clear', 0); assert.equal(s.g.lanes[2].filter(Boolean).length, 1)
})
test('Melody: one lane in the key of the Set, follows a change of scale, and the notes you wrote are kept', () => {
  const s = make({ kind: 1, write: 1 }, { set: { root_note: 2, scale_intervals: [0, 2, 4, 5, 7, 9, 11] } }); s.run(0, 2, [[0, on(60, 90)], [0.4, off(60)], [1, on(62, 80)], [1.4, off(62)]]).wait(900); s.out(); const got = () => notes(play(s, 0, 4)).map(n => n.pitch)
  assert.deepEqual(got(), [59, 62]); s.live('root_note', 0); assert.deepEqual(got(), [60, 62]); s.live('scale_intervals', [0, 1, 5]); assert.deepEqual(got(), [60, 61]); s.set('inkey', 0); assert.deepEqual(got(), [60, 62])
  s.set('kind', 0); assert.equal(got().length, 0); s.set('kind', 1); assert.equal(got().length, 2)
})
test('the pattern is stored with the Set and comes back exactly, with nothing written just by opening it', () => {
  const s = make({ write: 1 }); play(s, 0, 4, [[0, on(36, 77)], [0.1, poly(36, 90)], [0.5, off(36)], [1.02, on(61, 100, 3)], [1.1, touch(50, 3)], [1.7, off(61, 3)]]); s.set('step', 1).wait(300); s.set('ratchet', 5).set('chance', 33).wait(500); assert.ok(s.stored); assert.ok(s.stored.every(t => typeof t === 'string' && t.length < 1100))
  const saved = Object.fromEntries(Object.entries(s.p.params).map(([k, v]) => [k, v.value])), t = make({}, { restore: s.stored, saved }); assert.equal(t.stores, 0); assert.equal(text(t.g.getvalueof()), text(s.stored)); s.set('write', 0); t.set('write', 0); const heard = q => text(play(q, 8, 40).map(m => [Math.round(m[0] * 100), m[1] & 240, ...m.slice(2)])); assert.equal(heard(t), heard(s))
  const full = make(); for (let l = 0; l < 9; l++) for (let i = 0; i < 64; i++) step(full, l, i, { v: 127 - i, c: i, r: i % 8 + 1, l: 64 - i, p: 127 - i, k: [0, 127, 5, 99, 64, 63, 1, i] }); full.g.touched = true; const v = full.g.getvalueof(), r = make({}, { restore: v }); assert.equal(text(r.g.getvalueof()), text(v)); assert.ok(v.every(x => x.length <= 1601)); assert.equal(r.g.lanes[8][63].k[7], 63)
  const box = boxes(open('gridwork').doc.patcher).find(b => b.varname === 'script'); assert.equal(box.saved_object_attributes.parameter_enable, 1); assert.deepEqual(box.saved_attribute_attributes.valueof, { parameter_invisible: 1, parameter_longname: 'Pattern', parameter_shortname: 'Pattern', parameter_type: 3 })
})
test('a damaged or foreign stored value is refused, and the pattern stays', () => {
  const s = make(), good = JSON.stringify(s.g.getvalueof()); for (const bad of [[], ['x'], ['gridwork1'], ['gridwork1', 'NA', 'L'], ['gridwork1', 'NA' + 'Ak'.repeat(8), 'L=??', ...Array(8).fill('L')], ['gridwork1', 'NA' + 'Ak'.repeat(8), ...Array(8).fill('L'), 'X'], ['gridwork1', 'NA' + 'Ak'.repeat(8), 'L' + '.'.repeat(70) + '=B', ...Array(8).fill('L')], ['gridwork1', 'NA' + 'Ak'.repeat(8), 'L=AFBlAAAk', ...Array(8).fill('L')], [0]]) { s.g.setvalueof(...bad); assert.equal(JSON.stringify(s.g.getvalueof()), good) }
  assert.ok(notes(play(s, 0, 4)).length > 10)
})
test('grid takeover is off by default and never asks for the pads', () => {
  const clock = new Patch('gridwork', { load: false }).clock, push = new Push(clock), s = make({}, { clock, push }); s.wait(5000); play(s, 0, 4); assert.deepEqual(push.log, []); assert.equal(s.p.params.grid.value, 0)
})
const taken = (o = {}, set = {}) => { const clock = new Patch('gridwork', { load: false }).clock, push = new Push(clock, o.surface); const s = make({ grid: 1, ...set }, { clock, push, ...o }); s.wait(1000); return { s, push, clock } }
test('Grid Pads takes the pads, paints them after Live has, and gives them back when turned off, on another track, switched off or deleted', () => {
  for (const type of ['Push', 'Push2', 'Push3']) assert.deepEqual(taken({ surface: { type } }).push.log, ['grab'], type); assert.deepEqual(taken({ surface: { type: 'APC40' } }).push.log, [])
  const { s, push } = taken(); assert.equal(push.colour(0, 0), 126, 'step 1 is on'); assert.equal(push.colour(4, 0), 123); assert.equal(push.colour(1, 0), 0); assert.equal(push.colour(4, 2), 0, 'beyond the loop')
  const last = () => push.log.at(-1); s.set('grid', 0).wait(20); assert.equal(last(), 'release'); assert.ok(push.owner === null); s.set('grid', 1).wait(1000); assert.equal(last(), 'grab'); s.select(12); s.wait(20); assert.equal(last(), 'release'); s.wait(3000); assert.ok(push.owner === null); s.select(11); s.wait(1000); assert.equal(last(), 'grab'); assert.equal(push.colour(0, 0), 126, 'painted again')
  s.live('is_active', 0, s.device); s.wait(20); assert.equal(last(), 'release'); s.live('is_active', 1, s.device); s.wait(1000); s.g.notifydeleted(); assert.equal(last(), 'release'); assert.equal(push.log.filter(x => x === 'grab').length, push.log.filter(x => x === 'release').length)
  s.wait(5000); assert.ok(push.owner === null, 'and nothing grabs again after deletion'); assert.deepEqual(s.errors(), [])
})
test('two devices on two tracks hand the pads over; inside a Rack the track still counts; a Set saved with Grid Pads on takes them again', () => {
  const clock = new Patch('gridwork', { load: false }).clock, push = new Push(clock), a = make({ grid: 1 }, { clock, push, track: 11 }), b = make({ grid: 1 }, { clock, push, track: 12, selected: 11 }); a.wait(1000); assert.ok(push.owner === a, 'the selected track'); a.select(12); b.select(12); a.wait(1000); assert.ok(push.owner === b, 'handed over')
  assert.deepEqual(taken({ inRack: true }).push.log, ['grab']); const c = taken({ saved: { grid: 1 } }, {}); assert.deepEqual(c.push.log, ['grab']); const none = make({ grid: 1 }); none.wait(1000); assert.match(none.p.hero.paint(), /no Push found/)
})
test('on the pads: a press fills a step at its loudness, a second one empties it, holding it lets the dials change it', () => {
  const { s, push } = taken({}, { steps: 64 }), tap = (x, y, v = 90, ms = 60) => { push.pad(x, y, v); s.wait(ms); push.pad(x, y, 0); s.wait(300) }
  const was = text(s.g.lanes); s.g.pad(['value', 'bang']); s.g.pad(['value', 64]); assert.equal(text(s.g.lanes), was);
  tap(1, 1); assert.equal(s.g.lanes[0][9].v, 90); tap(3, 7, 45); assert.equal(s.g.lanes[0][59].v, 45); assert.equal(push.colour(3, 7), 126); assert.equal(s.p.params.step.value, 60); assert.equal(s.p.params.vel.value, 45)
  tap(3, 7); assert.equal(s.g.lanes[0][59], undefined); assert.equal(push.colour(3, 7), 0); push.pad(0, 0, 80); s.wait(300); assert.equal(push.colour(0, 0), 127); s.set('ratchet', 4); push.pad(0, 0, 0); s.wait(100); assert.equal(s.g.lanes[0][0].r, 4, 'edited, so not emptied'); assert.equal(push.colour(0, 0), 125)
  push.pad(0, 0, 80); s.wait(900); push.pad(0, 0, 0); assert.ok(s.g.lanes[0][0], 'a long look is not a tap'); push.pad(1, 0, 70); push.pad(2, 0, 71); s.wait(300); s.set('chance', 20); assert.equal(s.g.lanes[0][1].c, 20); assert.equal(s.g.lanes[0][2].c, 20); s.set('grid', 0).wait(50); s.set('chance', 90); assert.equal(s.g.lanes[0][1].c, 20, 'released pads hold nothing')
})
test('All Lanes shows eight steps of every lane, lowest at the bottom; in Melody the rows are the scale; the running step is white', () => {
  const { s, push } = taken({}, { view: 1 }); s.wait(100); assert.equal(push.colour(0, 7), 126); assert.equal(push.colour(4, 5), 126); assert.equal(push.colour(0, 1), 126); push.pad(1, 7, 99); push.pad(1, 7, 0); assert.equal(s.g.lanes[0][1].v, 99); s.set('page', 2).wait(100); assert.equal(push.colour(4, 5), 126); assert.equal(push.colour(7, 5), 125); push.pad(0, 5, 60); push.pad(0, 5, 0); s.wait(300); assert.equal(s.g.lanes[2][8].v, 60); assert.equal(s.p.params.lane.value, 3)
  s.set('page', 1).set('kind', 1).wait(300); assert.equal(push.colour(0, 7), 126, 'C is the lowest row'); push.pad(1, 5, 80); push.pad(1, 5, 0); assert.equal(s.g.lanes[8][1].p, 52); push.pad(1, 4, 80); push.pad(1, 4, 0); assert.equal(s.g.lanes[8][1].p, 53, 'another row moves the note'); s.wait(50); assert.equal(push.colour(1, 5), 0)
  s.set('kind', 0).set('view', 0).set('lane', 1).wait(300); s.run(0, 0.6); assert.equal(push.colour(2, 0), 122); s.wait(1000); assert.equal(push.colour(2, 0), 0, 'Live stopped')
})
test('what you play, and everything else, passes untouched', () => {
  const s = make({ write: 1 }), m = [on(50, 80, 3), touch(40, 3), [0xE3, 1, 70], cc(74, 9, 3), off(50, 3), [0xC1, 9]]; s.send(...m).wait(5); assert.deepEqual(s.out().map(x => x.slice(1)), m)
})
test('storm: playing, writing, controls, starts, stops, jumps and late Tasks leave no note and no pressure behind', () => {
  for (let seed = 1; seed <= 40; seed++) {
    const r = rng(seed * 104729), pick = a => a[Math.floor(r() * a.length)], s = make({ write: 1 }, { tempo: pick([40, 120, 240]), lateTask: () => r() * 15 }), z = s.p.clock.now, down = new Map(), ids = Object.keys(s.p.params), all = []
    const act = () => { const q = r(), c = pick([0, 0, 3, 8]), k = 20 + Math.floor(r() * 12)                                     // the player's notes are kept apart from the pattern's by pitch below
      if (q < 0.3) { if (!down.has(c * 128 + k)) { down.set(c * 128 + k, 1); s.send(on(k, 1 + Math.floor(r() * 126), c)) } } else if (q < 0.5 && down.size) { const d = pick([...down.keys()]); down.delete(d); s.send(poly(d % 128, 0, d >> 7), touch(0, d >> 7), off(d % 128, d >> 7)) }
      else if (q < 0.8 && down.size) { const d = pick([...down.keys()]); s.send(r() < 0.5 ? poly(d % 128, Math.floor(r() * 128), d >> 7) : touch(Math.floor(r() * 128), d >> 7)) } else { const id = pick(ids), v = s.p.params[id].spec; if (id !== 'write') s.set(id, (v.parameter_mmin ?? 0) + r() * ((v.parameter_mmax ?? 127) - (v.parameter_mmin ?? 0))) } }
    for (let i = 0; i < 8; i++) if (r() < 0.7) { const a = Math.floor(r() * 64) / 4, len = r() * 5; s.run(a, a + len, Array.from({ length: 16 }, () => [a + r() * len, act])) } else for (let j = 0; j < 8; j++) s.wait(r() * 200) && act()
    for (const d of down.keys()) s.send(poly(d % 128, 0, d >> 7), touch(0, d >> 7), off(d % 128, d >> 7)); s.wait(9000)
    const open_ = new Map(), last = {}; for (const [t, st, a, b] of s.out(z)) { const k = st & 240, key = (st & 15) * 128 + a; if (k === 0x90 && b) open_.set(key, (open_.get(key) ?? 0) + 1); else if (k === 0x90 || k === 0x80) open_.delete(key); else if (k === 0xD0) last[st] = a; else if (k === 0xA0) last[st * 128 + a] = b; else if (k === 0xB0) last[st * 128 + a] = b }
    assert.equal(open_.size, 0, `seed ${seed}`); assert.ok(Object.values(last).every(v => v === 0), `seed ${seed} ${JSON.stringify(last)}`); assert.deepEqual(s.errors(), []); assert.equal(s.g.recs.length, 0)
    const kept = s.g.getvalueof(), again = make({}, { restore: kept }); assert.equal(text(again.g.getvalueof()), text(kept))
  }
})
test('a full pattern plays, and the display draws every state', () => {
  const s = empty({ steps: 64, send: 3 }); for (let l = 0; l < 9; l++) for (let i = 0; i < 64; i++) step(s, l, i, { r: i % 8 + 1, k: [0, 9, 20, 60, 100, 127, 40, 3], c: i % 5 ? 100 : 50, p: 40 + i }); const n = notes(play(s, 0, 16)); assert.ok(n.length > 1800); for (const st of [0, 1, 64]) for (const kind of [0, 1]) { s.set('kind', kind).set('step', st).wait(300); assert.ok(s.p.hero.paint().length > 1000) }
  assert.match(empty().p.hero.paint(), /Lane 1/)
})
