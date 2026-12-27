import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
const cpu = () => { const c = process.cpuUsage(); return (c.user + c.system) / 1000 }        // ms of work, so that a busy computer does not matter

const mel = (...v) => { const o = []; let t = 0; for (let i = 0; i < v.length; i += 2) { o.push({ note_id: o.length + 1, pitch: v[i], start_time: t, duration: v[i + 1], velocity: 80 + o.length, mute: 0 }); t += v[i + 1] } return o }
const C = { scale: { scale_mode: 1, root_note: 0, scale_intervals: [0, 2, 4, 5, 7, 9, 11] } }, sel = (end, start = 0) => ({ clip: { time_selection_start: start, time_selection_end: end } })
const NONE = { turn: 0, climb: 0, home: 0 }, ALL = { ...NONE, take: 1 }
const go = (notes, set = {}, ctx = {}) => { const p = new Patch('motif'); for (const [k, v] of Object.entries(set)) p.set(k, v); const out = p.apply(notes, { ...C, ...sel(4), ...ctx }); return { p, out, pitches: out.map(n => n.pitch), starts: out.map(n => +n.start_time.toFixed(6)), lengths: out.map(n => +n.duration.toFixed(6)), parts: p.hero.g.V.parts } }
const cell = () => mel(60, 0.5, 64, 0.25, 65, 0.25)
const rnd = (s => () => (s = (s * 16807) % 2147483647) / 2147483647)(7)
const legal = (out, end = Infinity) => { const last = {}; for (const n of [...out].sort((a, b) => a.start_time - b.start_time)) { assert.ok(Number.isInteger(n.pitch) && n.pitch >= 0 && n.pitch <= 127 && n.duration > 0 && n.start_time >= 0 && n.velocity >= 1); assert.ok(n.start_time < end); if (last[n.pitch]) assert.ok(last[n.pitch].start_time + last[n.pitch].duration <= n.start_time + 1e-9, 'overlap'); last[n.pitch] = n } }

test('All with nothing turned, moved or stretched returns the notes unchanged', () => { const x = mel(60, 0.5, 61, 0.25, 70, 1, 48, 3); assert.deepEqual(go(x, ALL).out.map(n => ({ ...n })), x) })
test('default: motif, then an inverted answer a step higher, then two steps higher, ending on the root', () => {
  const r = go(cell()); assert.deepEqual(r.pitches, [60, 64, 65, /* D B A */ 62, 59, 57, /* E G A */ 64, 67, 69, /* F D, then C is the root */ 65, 62, 60]); assert.deepEqual(r.starts, [0, 0.5, 0.75, 1, 1.5, 1.75, 2, 2.5, 2.75, 3, 3.5, 3.75]); assert.deepEqual(r.out.slice(3, 6).map(n => n.velocity), [80, 81, 82])
})
test('invert and reverse, applied twice, give back the tune, inside and outside the scale', () => {
  for (const turn of [1, 2, 3]) for (const scale of [0, 1]) for (let i = 0; i < 20; i++) { const x = mel(...Array.from({ length: 8 }, () => [scale || i % 2 ? 50 + Math.floor(rnd() * 24) : 48 + [0, 2, 4, 5, 7, 9, 11, 12][Math.floor(rnd() * 8)], 0.5]).flat()), set = { ...ALL, turn, scale, axis: 1 }, once = go(x, set).out.map(n => ({ ...n })), y = go(once, set)
    if (scale || !(i % 2)) assert.deepEqual(y.pitches, x.map(n => n.pitch)); assert.deepEqual(y.starts, x.map(n => n.start_time)) }
})
test('invert mirrors scale steps around the first note, the middle or the last note; semitones mirror exactly', () => {
  const x = mel(60, 1, 64, 1, 67, 1, 62, 1), inv = o => go(x, { ...ALL, turn: 1, ...o }).pitches; assert.deepEqual(inv({}), [60, 57, 53, 59]); assert.deepEqual(inv({ axis: 1 }), [67, 64, 60, 65]); assert.deepEqual(inv({ axis: 2 }), [64, 60, 57, 62]); assert.deepEqual(inv({ scale: 1 }), [60, 56, 53, 58])
  assert.deepEqual(go([...mel(60, 1), { pitch: 48, start_time: 0, duration: 1, velocity: 90 }], { ...ALL, turn: 1 }).pitches, [60, 72], 'the top note of a chord carries the tune')
})
test('a note between two steps stays between two steps when mirrored', () => assert.deepEqual(go(mel(60, 1, 66, 1, 61, 1, 70, 1), { ...ALL, turn: 1 }).pitches, [60, 54, 60, 51], 'A sharp, between A and B, mirrors to D sharp, between E and D'))
test('reverse mirrors times and lengths', () => { const r = go(mel(60, 2, 62, 0.5, 64, 1.5), { ...ALL, turn: 2 }); assert.deepEqual(r.pitches, [64, 62, 60]); assert.deepEqual(r.starts, [0, 1.5, 2]); assert.deepEqual(r.lengths, [1.5, 0.5, 2]) })
test('climb moves by scale steps, not semitones, and starts over after an octave', () => {
  const r = go(mel(60, 0.5, 64, 0.5), { ...NONE, climb: 1, take: 2 }, sel(10)); assert.deepEqual(r.pitches.filter((_, i) => i % 2 === 0), [60, 62, 64, 65, 67, 69, 71, 72, 62, 64]); assert.deepEqual(r.pitches.filter((_, i) => i % 2), [64, 65, 67, 69, 71, 72, 74, 76, 65, 67])
  assert.deepEqual(go(mel(60, 1), { ...NONE, climb: -2, take: 2 }).pitches, [60, 57, 53, 50]); assert.deepEqual(go(mel(60, 1), { ...NONE, climb: 7, take: 2 }).pitches, [60, 72, 72, 72]); assert.deepEqual(go(mel(60, 1), { ...NONE, climb: 1, take: 2, scale: 1 }).pitches, [60, 61, 62, 63])
})
test('copies of tunes in the scale stay in it, for every operation and any scale', () => {
  for (const [root, iv] of [[0, [0, 2, 4, 5, 7, 9, 11]], [5, [0, 3, 5, 7, 10]], [2, [0, 1, 4, 5, 7, 8, 11]], [9, [0, 2, 3, 5, 6, 8, 9, 11]]]) for (let turn = 0; turn < 4; turn++) for (const climb of [-3, 2]) for (const axis of [0, 1, 2]) {
    const x = mel(...Array.from({ length: 6 }, () => [48 + root + iv[Math.floor(rnd() * iv.length)] + 12 * Math.floor(rnd() * 2), 0.25]).flat()); for (const n of go(x, { turn, climb, axis, when: 1 }, { ...sel(8), scale: { scale_mode: 1, root_note: root, scale_intervals: iv } }).out) assert.ok(iv.includes((n.pitch - root + 120) % 12), `${n.pitch}`)
  }
})
test('Motif Length: Auto stops before the silence, else takes half; numbers are beats', () => {
  const at = (x, set, ctx) => go(x, { ...NONE, ...set }, ctx).parts[1]; assert.equal(at(cell(), {}, sel(16)), 1); assert.equal(at(mel(60, 1, 62, 1, 64, 0.5), {}, sel(16)), 4); assert.equal(at(mel(...Array(16).fill([60, 0.5]).flat()), {}, sel(8)), 4); assert.equal(at(cell(), {}, sel(6)), 1); assert.equal(at(cell(), {}, sel(1.5)), 0.75); assert.equal(at(cell(), { take: 3 }, sel(16)), 2); assert.equal(at(cell(), { take: 5 }, sel(8)), 0, 'as long as the selection means All')
  const full = go(mel(...Array.from({ length: 8 }, (_, i) => [60 + i, 0.5]).flat()), { ...NONE, scale: 1 }); assert.deepEqual(full.pitches, [60, 61, 62, 63, 60, 61, 62, 63])
})
test('Turn Which: every other, every, last', () => { const which = when => { const p = go(cell(), { turn: 1, when }, sel(6)).parts.slice(2); return p.filter((_, i) => i % 4 === 2) }; assert.deepEqual(which(0), [1, 0, 1, 0, 1]); assert.deepEqual(which(1), [1, 1, 1, 1, 1]); assert.deepEqual(which(2), [0, 0, 0, 0, 1]) })
test('Stretch scales times and lengths of the copies and changes how many fit', () => {
  for (const [i, f] of [0.5, 2 / 3, 1, 1.5, 2].entries()) { const r = go(cell(), { ...NONE, stretch: i }, sel(7)), second = r.starts.slice(3, 6); [0, 0.5, 0.75].forEach((t, k) => assert.ok(Math.abs(second[k] - 1 - t * f) < 1e-5)); assert.ok(Math.abs(r.lengths[3] - 0.5 * f) < 1e-5); assert.equal((r.parts.length - 2) / 4, Math.ceil(6 / f - 1e-9)); for (const n of r.out) assert.ok(n.start_time + n.duration <= 7 + 1e-9) }
  assert.deepEqual(go(cell(), { ...ALL, stretch: 4 }).starts, [0, 1, 1.5])
})
test('Part: copies use the first or the last half', () => { const x = mel(60, 0.25, 62, 0.25, 64, 0.25, 65, 0.25); assert.deepEqual(go(x, { ...NONE, part: 1, take: 2 }, sel(2)).pitches, [60, 62, 64, 65, 60, 62, 60, 62]); assert.deepEqual(go(x, { ...NONE, part: 2, take: 2 }, sel(2)).pitches, [60, 62, 64, 65, 64, 65, 64, 65]) })
test('Come Home lands a single last note on the nearest root and leaves chords alone', () => {
  const end = (p, home = 1) => go(mel(60, 1, 64, 1, 67, 1, p, 1), { ...ALL, home }).pitches.at(-1); assert.deepEqual([62, 65, 67, 71, 60, 66].map(p => end(p)), [60, 60, 72, 72, 60, 60]); assert.equal(end(62, 0), 62)
  assert.deepEqual(go([...mel(60, 1), ...[62, 65].map(pitch => ({ pitch, start_time: 3, duration: 1, velocity: 90 }))], { ...ALL, home: 1 }).pitches, [60, 62, 65])
})
test("without Live's scale the key is guessed: tunes in E flat major and C minor stay there, end on their root", () => {
  for (const [root, iv, tune] of [[3, [0, 2, 4, 5, 7, 9, 11], [63, 65, 67, 70, 68, 67, 65, 63]], [0, [0, 2, 3, 5, 7, 8, 10], [60, 63, 62, 60, 67, 68, 67, 60]]]) { const x = mel(...tune.flatMap(p => [p, 0.25])), r = go(x, { when: 1, climb: 2, take: 3 }, { ...sel(16), scale: { scale_mode: 0, root_note: 0, scale_intervals: [0, 2, 4, 5, 7, 9, 11] } }); for (const n of r.out) assert.ok(iv.includes((n.pitch - root + 120) % 12), `${root}: ${n.pitch}`); assert.equal(r.pitches.at(-1) % 12, root) }
})
test('a selection that starts later gives the same phrase, later', () => { const x = cell(), y = x.map(n => ({ ...n, start_time: n.start_time + 13 })); const a = go(x), b = go(y, {}, sel(17, 13)); assert.deepEqual(b.pitches, a.pitches); assert.deepEqual(b.starts, a.starts.map(t => t + 13)) })
test('the motif keeps its ids, copies are new notes, and the input is not changed', () => { const x = cell(), s = JSON.stringify(x), r = go(x); assert.equal(JSON.stringify(x), s); assert.deepEqual(r.out.map(n => n.note_id), [1, 2, 3, ...Array(9).fill(undefined)]); assert.deepEqual(go(cell(), { ...ALL, turn: 2 }).out.map(n => n.note_id).sort(), [1, 2, 3]) })
test('no notes, one note, chords, 2,000 notes and every control at both ends give legal notes', () => {
  assert.deepEqual(go([]).out, []); legal(go(mel(60, 4)).out, 4); const mess = Array.from({ length: 60 }, () => ({ pitch: Math.floor(rnd() * 128), start_time: Math.floor(rnd() * 32) / 4, duration: 0.1 + rnd() * 2, velocity: 90 }))
  for (const id of Object.keys(new Patch('motif').params)) if (id !== 'page') for (const v of [-1e9, 1e9]) for (const more of [{}, { turn: 3, stretch: 1 }]) legal(go(mess, { ...more, [id]: v }, sel(8)).out, 8)
  const p = new Patch('motif'), x = Array.from({ length: 2000 }, (_, i) => ({ pitch: 40 + i * 7 % 40, start_time: i / 20, duration: 0.05, velocity: 90 })), ms = Math.min(...[1, 2, 3].map(() => { const t = cpu(); p.apply(x, sel(100)); return cpu() - t })); assert.ok(ms < 400, `${ms} ms`)
})
test('the display shows every note, names the copies and always fits', () => { const r = go(cell(), {}, sel(4)), svg = r.p.hero.paint(); for (const w of ['motif', 'inv +1', '+2', 'inv +3']) assert.ok(svg.includes(`>${w}<`), w); assert.match(new Patch('motif').hero.paint(), /Select a melody/); for (const take of [0, 1, 2]) go(cell(), { take, stretch: 0 }, sel(64)).p.hero.paint(); go([], {}).p.hero.paint() })
