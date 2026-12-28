import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
import { open, boxes } from '../../js_harness/amxd.mjs'
import { compile } from '../../genexpr/genexpr.mjs'
import * as M from '../../genexpr/measure.mjs'

const CODE = boxes(boxes(JSON.parse(Object.entries(open('rudiment_m').files).find(([n]) => n.endsWith('.maxpat'))[1]).patcher).find(b => b.varname === 'dsp').patcher).find(b => b.maxclass === 'codebox').code
const SR = 48000, near = (a, b, tol, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m}: got ${a}, expected ${b} within ${tol}`)
/** Nothing but the lowest tone of each drum, so theory applies. */
const BARE = { human: 0, room: 0, material: 0, snap: 0, drive: 0, punch: 0, drop: 0, touch: 0, press: 0, move: 0, width: 0 }
const DRY = { human: 0, room: 0 }
const PADS = { kick: 36, snare: 38, rim: 37, clap: 39, tom: 45, closed: 42, pedal: 44, open: 46, crash: 49, ride: 51, bell: 53, conga: 63, cowbell: 56, block: 76, shaker: 70, tambourine: 54 }
const EVERY = [36, 38, 37, 39, 41, 50, 46, 49, 51, 56, 70]                                   // one key for each of the eleven blocks
/** A device whose controls have settled. */
function kit(set = {}, options = {}) { const p = new Patch('rudiment_m', options); for (const id in set) p.set(id, set[id]); p.process([], 2400); return p }
/** Plays [ms, key, velocity] or [ms, function]. */
function play(p, events, seconds) {
  const sr = p.sr, n = Math.round(seconds * sr), out = [new Float64Array(n), new Float64Array(n)], e = [...events].sort((a, b) => a[0] - b[0])
  for (let t = 0, i = 0; t < n; t += 64) { for (; i < e.length && e[i][0] * sr / 1000 <= t; i++) typeof e[i][1] === 'function' ? e[i][1](p) : p.note(e[i][1], e[i][2]); const m = Math.min(64, n - t), y = p.process([], m); out[0].set(y[0], t); out[1].set(y[1], t) }
  assert.deepEqual(p.errors(), []); return out
}
const hit = (set, key, vel = 127, seconds = 0.6, options) => play(kit(set, options), [[0, key, vel]], seconds)
const peak = ([a, b]) => Math.max(M.peak(a), M.peak(b))
const level = ([a, b], from = 0, to = a.length / SR * 1000) => { let s = 0; const x = Math.round(from * SR / 1000), y = Math.round(to * SR / 1000); for (let i = x; i < y; i++) s += a[i] ** 2 + b[i] ** 2; return 10 * Math.log10(s / (y - x) + 1e-20) }
const minus = (a, b) => a.map((c, i) => c.map((v, k) => v - b[i][k]))
/** Level of the band between two pitches, and the middle of the spectrum. */
function spectrum([x], from, to) {
  const n = Math.round((to - from) * SR / 1000), at = Math.round(from * SR / 1000), points = []
  for (let hz = 40; hz < 18000; hz *= 1.08) { const w = 2 * Math.PI * hz / SR; let re = 0, im = 0; for (let i = 0; i < n; i++) { const v = x[at + i] * (0.5 - 0.5 * Math.cos(2 * Math.PI * i / n)); re += v * Math.cos(w * i); im += v * Math.sin(w * i) } points.push([hz, (re * re + im * im) * hz]) }
  const all = points.reduce((s, [, e]) => s + e, 0)
  return { middle: points.reduce((s, [hz, e]) => s + hz * e, 0) / all, above: hz => 10 * Math.log10(points.reduce((s, [f, e]) => s + (f > hz ? e : 0), 0) / all + 1e-20) }
}
/** Pitch from rising zero crossings between two times in seconds. */
function pitch(y, from, to, sr = SR) { const z = []; for (let i = Math.round(from * sr) + 1; i < to * sr; i++) if (y[i - 1] < 0 && y[i] >= 0) z.push(i - y[i] / (y[i] - y[i - 1])); return (z.length - 1) * sr / (z.at(-1) - z[0]) }
const cents = (a, b) => 1200 * Math.log2(a / b)
/** Milliseconds to fall by 60 dB, from the slope between two times. */
const fall = (y, a, b, wide = 64) => { const drop = level(y, a, a + wide) - level(y, b, b + wide); return 60 * (b - a) / drop }
/** Loudness after ITU-R BS.1770, filters for 48 kHz, without gates. */
function loudness(y) {
  const f = (b, a, x) => { let x1 = 0, x2 = 0, y1 = 0, y2 = 0; return x.map(v => { const r = b[0] * v + b[1] * x1 + b[2] * x2 - a[0] * y1 - a[1] * y2; x2 = x1; x1 = v; y2 = y1; return y1 = r }) }
  const w = y.map(c => f([1, -2, 1], [-1.99004745483398, 0.99007225036621], f([1.53512485958697, -2.69169618940638, 1.19839281085285], [-1.69065929318241, 0.73248077421585], c)))
  return -0.691 + 10 * Math.log10((w[0].reduce((s, v) => s + v * v, 0) + w[1].reduce((s, v) => s + v * v, 0)) / w[0].length)
}
/** Messages of a finger on a channel of its own, as midiparse gives them: the channel first. */
const say = (p, channel, port, ...a) => { p.emit(p.midiparse, 6, [channel]); p.emit(p.midiparse, port, a) }
const finger = { down: (key, vel = 100, slide = 64, c = 2) => p => { say(p, c, 2, 74, slide); say(p, c, 0, key, vel) }, up: (key, c = 2) => p => say(p, c, 0, key, 0), press: (v, c = 2) => p => say(p, c, 4, v), slide: (v, c = 2) => p => say(p, c, 2, 74, v) }
const KITS = open('rudiment_m').doc.patcher.boxes.find(b => b.box.varname === 'kit').box.saved_attribute_attributes.valueof.parameter_enum
/** Two bars at 120 with all the drums that a beat needs. */
const BEAT = []
for (let i = 0; i < 32; i++) {
  const s = i % 16, on = (key, vel) => BEAT.push([i * 125, key, vel], [i * 125 + 60, key, 0])
  if (s % 2 === 0) on(s === 14 ? 46 : 42, s % 4 ? 70 : 95)
  if ([0, 3, 8, 10].includes(s)) on(36, s % 8 ? 85 : 112)
  if (s === 4 || s === 12) on(38, 108)
  if (s === 12) on(39, 85)
  if (i === 0) on(49, 80)
  if (i === 31) on(37, 80)
  if (i === 29) on(47, 95)
  if (i === 30) on(43, 95)
  if (i === 18 || i === 22) on(63, 75)
  if (i > 15 && s % 4 === 0) on(51, 70)
}

test('kick, toms and percussion rest at their pitch, at three sample rates, and Tune and the tune of the column add up', () => {
  let worst = 0
  const check = (key, hz, set, sr) => { const e = cents(pitch(hit({ ...BARE, ...set }, key, 127, 0.4, { sr })[0], 0.06, 0.25, sr), hz); worst = Math.max(worst, Math.abs(e)); near(e, 0, 3, `key ${key} at ${sr}`) }
  for (const sr of [44100, 48000, 96000]) { check(36, 47, {}, sr); check(45, 131 * 2 ** (-2 / 12), {}, sr) }
  for (const [key, st] of [[41, -9], [43, -5.5], [47, 1.5], [48, 4], [50, 7]]) check(key, 131 * 2 ** (st / 12), {}, 48000)
  check(36, 47 * 2 ** (7 / 12), { tune: 3, kick_tune: 4 }, 48000); check(41, 131 * 2 ** (-14 / 12), { tune: -7, tom_tune: 2 }, 48000)
  console.log(`# largest tuning error ${worst.toFixed(2)} cents`)
})
test('decay times are those of the plugin, and Length and the length of the column multiply them', () => {
  const loose = 1.05                                                                         // what velocity 127 adds to every length
  const check = (key, ms, set = {}, at = [120, 280]) => near(fall(hit({ ...BARE, ...set }, key, 127, 0.8), ...at) / (ms * loose), 1, key > 41 && key < 47 && key !== 45 ? 0.12 : 0.06, `key ${key} ${JSON.stringify(set)}`)
  check(36, 470); check(45, 560); check(36, 940, { ring: 200 }, [220, 460]); check(36, 940, { kick_ring: 200 }, [220, 460]); check(45, 1120, { ring: 50, tom_ring: 400 }, [260, 500]); check(36, 235, { ring: 50 }, [70, 130, 43])
  check(42, 82, {}, [16, 60, 12]); check(46, 560); check(46, 1120, { open_ring: 200 }); check(39, 190, {}, [60, 120, 40])
  // Every knob for length at its top still ends.
  const p = kit({ ring: 400, cym_ring: 400, hat_ring: 400, open_ring: 400, room: 100, size: 100 }), y = play(p, [[0, 49, 127], [0, 46, 127]], 34)
  assert.ok(p.poly.voices[0].muted, 'the longest crash and open hat still end'); assert.ok(level(y, 33000, 34000) < -100)
})
test('a closed or a pedal hat ends the open one at once and without a click; other drums do not', () => {
  const alone = hit(DRY, 46, 110, 0.6)
  for (const [key, chokes] of [[42, true], [44, true], [38, false], [51, false]]) {
    const y = play(kit(DRY), [[0, 46, 110], [150, key, 1]], 0.6), other = play(kit(DRY), [[150, key, 1]], 0.6), rest = level(minus(y, other), 250, 400) - level(alone, 250, 400)
    chokes ? assert.ok(rest < -50, `key ${key} leaves ${rest} dB`) : near(rest, 0, 1.5, `key ${key}`)
  }
  // The end of the choked hat is a fade over some milliseconds and no edge: less than an ordinary sample step of the hat itself.
  const y = play(kit({ ...DRY, hat_level: 0 }), [[0, 46, 127], [100, 42, 1]], 0.2)
  assert.ok(M.maxStep(y[0].subarray(4700, 5200)) <= M.maxStep(y[0].subarray(3000, 4700)) * 1.05)
})
test('a chord of all eleven blocks in one instant loses no drum', () => {
  const all = play(kit({ ...DRY, drive: 0 }), EVERY.map(k => [0, k, 100]), 0.3)
  for (const k of EVERY) { const without = play(kit({ ...DRY, drive: 0 }), EVERY.filter(x => x !== k).map(x => [0, x, 100]), 0.3), alone = hit({ ...DRY, drive: 0 }, k, 100, 0.3), d = level(minus(all, without)) - level(alone); assert.ok(d > -9 && d < 3, `key ${k}: ${d.toFixed(1)} dB of it is left`) }
  // Two toms ring side by side, a third takes the place of the older.
  const two = play(kit(BARE), [[0, 41, 100], [0, 50, 100]], 0.4), low = hit(BARE, 41, 100, 0.4); assert.ok(level(minus(two, low), 100, 300) > level(low, 100, 300) - 8)
})
test('nothing passes full scale: eleven drums at 127 with all knobs at their ends', () => {
  let top = 0; const chord = EVERY.map(k => [0, k, 127]), again = [...chord, ...EVERY.map(k => [90, k, 127])]
  const check = (p, name, events = again) => { const y = play(p, events, 0.25), t = peak(y); assert.ok(y.every(c => c.every(Number.isFinite)), name); assert.ok(t < 0.98, `${name}: ${t}`); top = Math.max(top, t) }
  for (const drive of [0, 6, 30]) check(kit({ drive, level: 0 }), `drive ${drive}`)
  const spec = kit().params, ids = Object.keys(spec).filter(i => i !== 'kit' && i !== 'drum'), end = (id, high) => high ? spec[id].spec.parameter_mmax : spec[id].spec.parameter_mmin ?? 0
  check(kit(Object.fromEntries(ids.map(i => [i, end(i, 1)]))), 'all knobs up'); check(kit({ ...Object.fromEntries(ids.map(i => [i, end(i, 0)])), level: 0 }), 'all knobs down')
  for (let n = 0; n < 24; n++) { let s = 7919 * (n + 1); const r = () => (s = s * 16807 % 2147483647) / 2147483647, set = Object.fromEntries(ids.map(i => [i, end(i, r() > 0.5)])); check(kit({ ...set, level: 0 }), `corner ${JSON.stringify(set)}`) }
  console.log(`# highest peak ${M.db(top).toFixed(2)} dBFS`)
})
test('no knob alone makes the kit silent, broken or endless', () => {
  const spec = kit().params, few = [[0, 36, 110], [0, 38, 110], [0, 46, 110], [60, 56, 110], [60, 70, 110]]
  for (const id of Object.keys(spec)) if (!/^(kit|drum|level|.*_level)$/.test(id)) for (const v of [spec[id].spec.parameter_mmin ?? 0, spec[id].spec.parameter_mmax]) {
    const p = kit({ level: 0, [id]: v }), y = play(p, few, 0.2); assert.ok(y.every(c => c.every(Number.isFinite)) && peak(y) > 0.05 && peak(y) < 0.98, `${id} at ${v}: ${peak(y)}`)
  }
})
test('a harder hit is louder and brighter on every drum, and Velocity at 0 leaves only the colour', () => {
  for (const [name, key] of Object.entries(PADS)) {
    const y = [1, 40, 80, 127].map(v => hit(DRY, key, v, 0.3)), loud = y.map(a => level(a)), far = loud[3] - loud[0]
    for (let i = 1; i < 4; i++) assert.ok(loud[i] > loud[i - 1] + 2, `${name}: ${loud.map(v => v.toFixed(1))}`)
    assert.ok(far > 9 && far < 34, `${name}: ${far.toFixed(1)} dB between the softest and the hardest`)
    const hard = spectrum(y[3], 0, 60), soft = spectrum(y[0], 0, 60), split = 3 * soft.middle; assert.ok(hard.middle > soft.middle * 1.005 || hard.above(split) > soft.above(split) + 6, `${name} does not get brighter: ${soft.middle} ${hard.middle}`)
    const even = [40, 127].map(v => level(hit({ ...DRY, touch: 0 }, key, v, 0.3))); assert.ok(even[1] - even[0] < loud[3] - loud[1] - 2, `${name}: Velocity does nothing`)
  }
})
test('pressure does to each drum what the table in NOTES.md says, only while the key is down, and never sticks', () => {
  const run = (key, press, more = [], set = {}) => play(kit({ ...DRY, press: 100, ...set }), [[0, finger.down(key)], ...(press ? [[40, finger.press(press)]] : []), ...more], 1)
  for (const [key, want] of [[36, 'longer'], [38, 'goes on'], [37, 'goes on'], [39, 'goes on'], [45, 'up'], [63, 'up'], [42, 'longer'], [44, 'longer'], [46, 'shorter'], [49, 'goes on'], [51, 'goes on'], [70, 'goes on']]) {
    const a = run(key, 0), b = run(key, 127), late = [500, 700]
    if (want === 'longer') assert.ok(level(b, 90, 160) > level(a, 90, 160) + 4, `${key} rings longer`)
    if (want === 'shorter') assert.ok(level(b, 150, 250) < level(a, 150, 250) - 15, `${key} is damped`)
    if (want === 'goes on') { assert.ok(level(b, ...late) > -34, `${key} goes on: ${level(b, ...late)}`); near(level(b, 850, 1000), level(b, 500, 650), 2.5, `${key} stays even`) }
    if (want === 'up') { const ratio = pitch(b[0], 0.12, 0.17) / pitch(a[0], 0.12, 0.17); near(12 * Math.log2(ratio), 12, 1.2, `${key} goes up`) }
    // The finger leaves: the drum ends, also if the last pressure message never came.
    const p = kit({ ...DRY, press: 100 }); play(p, [[0, finger.down(key)], [40, finger.press(127)], [400, finger.up(key)]], 5); assert.ok(p.poly.voices[0].muted, `${key} is stuck`)
  }
  // Pressure of one key without channels of its own (poly pressure), and pressure of the whole keyboard on channel 1.
  for (const [port, ...a] of [[1, 36, 127], [4, 127]]) { const y = play(kit({ ...DRY, press: 100 }), [[0, 36, 100], [40, p => p.emit(p.midiparse, port, a)]], 0.4); assert.ok(level(y, 250, 400) > level(run(36, 0), 250, 400) + 15, `port ${port}`) }
  // One pressure for the whole keyboard: it lets go of a key that is up, also while another key is held and pressed.
  const held = up => play(kit({ ...DRY, press: 100 }), [[0, 49, 100], [0, 45, 100], [40, p => p.emit(p.midiparse, 4, [127])], ...(up ? [[300, 49, 0]] : [])], 1.6); assert.ok(level(held(true), 1300, 1600) < level(held(false), 1300, 1600) - 12, 'the crash that was let go swells on')
  const other = play(kit({ ...DRY, press: 100 }), [[0, 49, 100], [0, 45, 100], [40, p => p.emit(p.midiparse, 4, [127])], [300, 45, 0]], 1.6); assert.ok(level(other, 1300, 1600) > level(held(true), 1300, 1600) + 12, 'letting go of the tom ended the swell of the crash')
  // The finger on one pad leaves the other alone.
  const both = play(kit({ ...DRY, press: 100 }), [[0, finger.down(45, 100, 64, 2)], [0, finger.down(36, 100, 64, 3)], [40, finger.press(127, 2)]], 0.5), kick = hit({ ...DRY, press: 100 }, 36, 100, 0.5); assert.ok(level(minus(both, play(kit({ ...DRY, press: 100 }), [[0, finger.down(45)], [40, finger.press(127)]], 0.5)), 250, 400) < level(kick, 250, 400) + 3)
})
test('Press To and Slide To do what their names say on a tom', () => {
  const run = (set, more) => play(kit({ ...DRY, drop: 0, ...set }), [[0, finger.down(45, 100, 32)], ...more], 0.5), up = [[30, finger.press(127)]], plain = run({}, [])
  near(12 * Math.log2(pitch(run({ press: -100, press_to: 1 }, up)[0], 0.12, 0.2) / pitch(plain[0], 0.12, 0.2)), -12, 0.5, 'Pitch, down'); assert.ok(level(run({ press: 100, press_to: 2 }, up), 150, 250) < level(plain, 150, 250) - 20, 'Damp')
  assert.ok(level(run({ press: 100, press_to: 3 }, up), 400, 500) > -20, 'Swell'); assert.ok(level(run({ press: 100, press_to: 4 }, up), 300, 400) > level(plain, 300, 400) + 15, 'Ring')
  near(12 * Math.log2(pitch(run({ move: 100, move_to: 2 }, [[30, finger.slide(95)]])[0], 0.12, 0.2) / pitch(plain[0], 0.12, 0.2)), 12 * 63 / 127, 0.3, 'Slide to Pitch counts from where the finger landed')
  assert.ok(level(run({ move: 100, move_to: 1 }, [[30, finger.slide(127)]]), 200, 300) > level(plain, 200, 300) + 8, 'Slide to Length')
})
test('Slide on Place goes from the middle to the edge, and a controller without slide plays the middle', () => {
  const at = (key, slide, set) => play(kit({ ...DRY, move: 100, ...set }), [[0, finger.down(key, 100, slide)]], 0.5)
  for (const key of [36, 38, 39, 45, 51, 63, 70]) { const plain = hit(DRY, key, 100, 0.5), mid = at(key, 64); assert.ok(level(minus(mid, plain)) < -60, `${key}: the middle is the plain drum`); assert.ok(level(minus(at(key, 127), mid)) > level(mid) - 22, `${key}: the edge sounds different`); near(level(at(key, 1)), level(at(key, 127)), 0.6, `${key}: both ends are edges`) }
  assert.ok(level(at(42, 127), 100, 200) > level(at(42, 64), 100, 200) + 20, 'the closed hat opens'); assert.ok(spectrum(at(38, 127), 0, 60).middle > 1.5 * spectrum(at(38, 64), 0, 60).middle, 'the snare gets thinner')
})
test('every key from 0 to 127 sounds, ends and stays below full scale; pads outside the drum map repeat the sixteen from C1', () => {
  for (let from = 0; from < 128; from += 16) { const p = kit(); for (let key = from; key < from + 16; key++) { const y = play(p, [[0, key, 100], [30, key, 0]], 0.09); assert.ok(peak(y) > 0.01 && peak(y) < 0.98, `key ${key}: ${peak(y)}`) } }
  near(level(minus(hit(DRY, 20, 100, 0.2), hit(DRY, 36, 100, 0.2))), -200, 60, 'key 20 is the kick')
})
test('one drum: C3 is the drum as the kit tunes it, Keys decides whether other keys change the pitch, and it stands in the middle', () => {
  const names = open('rudiment_m').doc.patcher.boxes.find(b => b.box.varname === 'drum').box.saved_attribute_attributes.valueof.parameter_enum
  for (const [name, key] of [['Kick', 36], ['Snare', 38], ['Rim', 37], ['Clap', 39], ['Closed Hat', 42], ['Open Hat', 46], ['Crash', 49], ['Ride', 51], ['Shaker', 70]]) { const y = hit({ ...DRY, width: 0, drum: names.indexOf(name) }, 60, 100, 0.2), z = hit({ ...DRY, width: 0 }, key, 100, 0.2); assert.ok(level(minus(y, z)) < level(z) - 40, `${name}: ${level(minus(y, z)) - level(z)}`) }
  const hz = (key, set) => pitch(hit({ ...BARE, ...set }, key, 127, 0.4)[0], 0.06, 0.25); near(cents(hz(67, { drum: 1 }), hz(60, { drum: 1 })), 700, 4, 'a fifth up'); near(cents(hz(67, { drum: 1, keys: 1 }), hz(60, { drum: 1 })), 0, 2, 'Fixed')
  assert.ok(hz(60, { drum: 5 }) < hz(60, { drum: 6 }) / 1.5, 'Low Tom and High Tom'); for (let drum = 1; drum < names.length; drum++) { const y = hit({ human: 0, room: 0, drum }, 60, 100, 0.2); near(level([y[0], y[0]]), level([y[1], y[1]]), 0.01, names[drum]); assert.ok(peak(y) > 0.02, names[drum]) }
})
test('silence costs nothing and is silent, and what was heard leaves no constant offset', () => {
  const p = kit(), y = play(p, BEAT.filter(e => e[0] < 1000), 6); assert.ok(p.poly.voices[0].muted); assert.equal(peak([y[0].subarray(5.9 * SR), y[1].subarray(5.9 * SR)]), 0)
  const ran = p.ran; p.process([], 4800); assert.equal(p.ran, ran, 'a silent kit computes nothing')
  for (const c of y) for (let s = 1.5; s < 4; s += 0.5) assert.ok(Math.abs(M.mean(c.subarray(s * SR, (s + 0.5) * SR))) < 2e-5)
  const q = kit(); play(q, [], 1); assert.ok(q.poly.voices[0].muted, 'a kit that was never played rests'); assert.equal(peak(play(q, [], 0.1)), 0)
})
test('hits on a ringing drum make no click', () => {
  for (const key of [36, 45, 49, 51]) { const set = { ...BARE, ring: 200, kick_level: 0 }, one = hit(set, key, 100, 0.3), y = play(kit(set), [[0, key, 100], [131, key, 1]], 0.3), usual = M.maxStep(one[0].subarray(3000)), at = Math.round(0.131 * SR); assert.ok(M.maxStep(y[0].subarray(at - 100, at + 500)) < 2.5 * usual + 0.002, `${key}: ${M.maxStep(y[0].subarray(at - 100, at + 500))} against ${usual}`) }
})
test('numbers that make no sense, keys that do not exist and a flood of notes do no lasting harm', () => {
  const p = kit(DRY), dsp = p.poly.voices[0].dsp, clean = hit(DRY, 38, 100, 0.3)
  p.note(36, 100); for (const [k, v] of [[200, 100], [-5, 90], [NaN, 100], [38, NaN], [38, 300], [44.5, 64], [1e9, 1e9]]) p.note(k, v)
  say(p, 99, 4, 500); say(p, -3, 2, 74, NaN); p.emit(p.midiparse, 1, [NaN, NaN]); let y = play(p, [], 0.3); assert.ok(y.every(c => c.every(Number.isFinite)) && peak(y) < 0.98)
  for (const id of Object.keys(dsp.params)) if (!/^(count|moves)$/.test(id)) dsp.set(id, NaN); y = play(p, EVERY.map(k => [0, k, 100]), 0.2); assert.ok(y.every(c => c.every(Number.isFinite)), 'NaN in every knob')
  for (const id in p.params) p.set(id, p.params[id].value); play(p, [], 4); say(p, 1, 2, 74, 64)
  for (const k of [36, 42, 49, 51, 54]) { near(level(play(p, [[0, k, 100]], 0.2)), level(hit(DRY, k, 100, 0.2)), 1.5, `key ${k} after NaN`); play(p, [], 5) }
  for (let i = 0; i < 700; i++) { p.note(i * 37 % 128, i % 3 ? 127 : 0); say(p, i % 16 + 1, 4, i % 128) } y = play(p, [], 0.3); assert.ok(peak(y) < 0.98 && y.every(c => c.every(Number.isFinite)), 'a flood'); for (let k = 0; k < 128; k++) p.note(k, 0); y = play(p, [], 6); assert.ok(p.poly.voices[0].muted, 'silent after the flood')
  say(p, 1, 2, 74, 64); const after = play(p, [[0, 38, 100]], 0.3); near(level(after), level(clean), 0.5, 'the snare is as before')
})
test('the count comes after what it counts, so the voice never reads half a note', () => {
  const p = kit(), dsp = p.poly.voices[0].dsp, set = dsp.set, order = []; dsp.set = (n, v) => { order.push(n); set(n, v) }
  p.note(36, 100); p.note(36, 0); say(p, 2, 4, 90); const seen = order.filter(n => n !== 'velocity').map(n => n.replace(/\d+$/, '')); assert.deepEqual(seen, ['key', 'val', 'how', 'count', 'key', 'val', 'how', 'count', 'who', 'amt', 'way', 'moves']); assert.equal(order.filter(n => n === 'velocity').length, 1, 'a key that is let go sends no velocity')
})
test('a stream of pressure pushes out no note', () => {
  const p = kit({ ...DRY, press: 0, move: 0 }), all = p => { for (const k of EVERY) { for (let i = 0; i < 40; i++) { say(p, 2 + i % 9, 4, i); say(p, 2 + i % 9, 2, 74, 64) } p.note(k, 100) } }, y = play(p, [[0, all]], 0.3), z = play(kit({ ...DRY, press: 0, move: 0 }), EVERY.map(k => [0, k, 100]), 0.3)
  assert.ok(level(minus(y, z)) < level(z) - 25)
})
test('switching the device off lets go of a finger that nobody hears leave, and the sound engine may start again', () => {
  const p = kit({ ...DRY, press: 100 }); play(p, [[0, finger.down(49)], [50, finger.press(127)]], 0.5); p.power(0); play(p, [], 9); assert.ok(p.poly.voices[0].muted); p.power(1); assert.ok(peak(play(p, [[0, 36, 100]], 0.1)) > 0.1)
  // Live builds the voice anew when the sample rate changes, but the count of old notes stays. They must not sound again, and the next one must.
  const d = compile(CODE, { sr: SR }); for (let i = 0; i < 16; i++) { d.set(`key${i}`, 49); d.set(`val${i}`, i === 3 ? 0 : 127); d.set(`how${i}`, 1) } d.set('velocity', 100); d.set('count', 500)
  assert.equal(peak(d.process([], 4800)), 0); d.set('key4', 36); d.set('count', 501); assert.ok(peak(d.process([], 4800)) > 0.1)
  assert.equal(open('rudiment_m').doc.patcher.is_mpe, 1)
})
test('a Set opens with the changes of the player, and only a new choice of kit replaces them', () => {
  const p = new Patch('rudiment_m'); p.process([], SR / 2); const at = () => Object.fromEntries(Object.entries(p.params).map(([id, x]) => [id, x.value]))
  p.set('drum', 3); p.set('press', -20); p.set('kit', 14); const dusty = at(); assert.equal(dusty.tone, -60); assert.equal(dusty.drum, 3, 'the drum stays'); assert.equal(dusty.press, -20, 'the feel stays')
  for (const id of ['tone', 'drive', 'hat_level']) assert.equal(p.hero.g.P[id], dusty[id], `the picture shows ${id}`)
  p.set('tone', 25); p.set('kick_tune', 5); const mine = at()
  // Live opens a Set: the stored values are in the controls, they speak, live.thisdevice bangs. In this order and with the bang first.
  for (const first of [false, true]) {
    const q = new Patch('rudiment_m', { load: false }), bang = () => q.emit(q.find('live.thisdevice')[0], 0, ['bang']); for (const id in mine) q.params[id].value = mine[id]
    if (first) bang(); for (const id in mine) q.emit(q.params[id].node, 0, [mine[id]]); if (!first) bang(); q.process([], SR); for (const id in mine) assert.equal(q.params[id].value, mine[id], id)
    const z = play(q, [[0, 45, 100]], 0.3), w = play(kit(Object.fromEntries(Object.entries(mine).filter(([id]) => id !== 'kit'))), [[0, 45, 100]], 0.3); assert.ok(level(minus(z, w)) < level(w) - 20, 'and it sounds the same')
    q.set('kit', 0); assert.equal(q.params.tone.value, 0); assert.equal(q.params.kick_tune.value, 0)
  }
})
test('a kit chosen by hand reaches the sound: the same as turning every control', () => {
  const p = kit(); p.process([], SR / 2); p.set('kit', 7); const values = Object.fromEntries(Object.entries(p.params).filter(([id]) => id !== 'kit').map(([id, x]) => [id, x.value])), y = play(p, [[0, 36, 100], [0, 42, 100]], 0.3), z = play(kit(values), [[0, 36, 100], [0, 42, 100]], 0.3)
  assert.ok(level(minus([y[0], y[1]], z)) < level(z) - 20)
})
for (let part = 0; part < 4; part++) test(`kits ${part + 1} of 4: equally loud within 3 dB in a beat, eleven drums at 127 below full scale, and drawn without error`, () => {
  assert.ok(KITS.length >= 24 && new Set(KITS).size === KITS.length); assert.equal(new Set(KITS.map(k => /\((.*)\)$/.exec(k)[1])).size, 5)
  const loud = []
  for (let i = part; i < KITS.length; i += 4) { const p = kit(); p.process([], SR / 2); p.set('kit', i); p.process([], 2400); const y = play(p, BEAT.filter(e => e[0] < 3000), 3), l = loudness(y); loud.push(`${KITS[i]} ${l.toFixed(1)}/${M.db(peak(y)).toFixed(1)}`); near(l, -21.2, 1.5, KITS[i]); assert.ok(peak(play(p, EVERY.map(k => [0, k, 127]), 0.15)) < 0.98 * 10 ** (p.params.level.value / 20)); assert.ok(p.hero.paint().length > 2000) }
  console.log('# LUFS/peak: ' + loud.join(', '))
})
