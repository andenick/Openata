// No MIDI effect may leave a note sounding when it is switched off, deleted, or when Live stops, whatever it is doing at that moment.
// Every built MIDI effect gets random keys, pressure, controls and clock ticks, and is then interrupted. CT_SLUGS limits it to some devices.
// This proves the script and the wiring as far as they are modelled. Whether Live still takes MIDI from a device that is off or being
// deleted can only be seen in Live: Technical/m4l/LIVE_TEST_CHECKLIST.md.
import { test } from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { Patch } from './patch.mjs'
import { OUT, boxes, open } from './amxd.mjs'

const only = process.env.CT_SLUGS && JSON.parse(process.env.CT_SLUGS).map(d => d.slug)
const of = type => JSON.parse(fs.readFileSync(path.join(OUT, 'index.json'))).devices.filter(d => d.type === type && (!only || only.includes(d.slug))).map(d => d.slug), devices = of('midi_effect')
const random = s => () => { s = Math.imul(s ^ (s >>> 15), s | 1); s ^= s + Math.imul(s ^ (s >>> 7), s | 61); return ((s ^ (s >>> 14)) >>> 0) / 4294967296 }
const LIVE = () => ({ live_set: { tempo: 120, root_note: 0, scale_intervals: [0, 2, 4, 5, 7, 9, 11] } })
// Lens writes to other devices and Gridwork asks for a Push; both need more of Live than there is here, so they start without the Live API.
const make = slug => { const p = new Patch(slug, { live: ['lens', 'gridwork'].includes(slug) ? {} : LIVE() }); p.clock.advance(2000); return p }

/** What sounds at the output, as a Set of channel * 128 + pitch. Follows the notes from call to call. */
export class Ear {
  constructor(p) { this.p = p; this.on = new Set(); this.started = 0 }
  hear() {
    const { p, on } = this, note = (c, k, v) => { if (v) { on.add(c * 128 + k); this.started++ } else on.delete(c * 128 + k) }
    for (const { port, data } of p.midi.splice(0)) if (port === 0) note(0, data[0], data[1])
    const b = p.bytes.splice(0).flatMap(m => m.data)
    for (let i = 0; i < b.length;) { const k = b[i] & 240, two = k === 0xC0 || k === 0xD0; if (k === 0x90) note(b[i] & 15, b[i + 1], b[i + 2]); else if (k === 0x80) note(b[i] & 15, b[i + 1], 0); i += two ? 2 : 3 }
    return on
  }
}
export function storm(p, r, { ticks = true, steps = 60, from = 0, down = new Set() } = {}) {
  const ids = Object.keys(p.params).filter(id => id !== 'page'), ear = new Ear(p), raw = p.find('midiparse').length === 0, // Lens lets the notes of the track pass and plays its own from the hands in front of the camera.
    key = (k, v) => p.udp ? (p.emit(p.udp, 0, ['/ct/right_height', r()]), p.emit(p.udp, 0, ['/ct/right_pinch', v ? 1 : 0])) : raw ? p.send(v ? 0x90 : 0x80, k, v) : p.note(k, v)
  let beat = from
  p.setSong('is_playing', ticks ? 1 : 0)
  for (let i = 0; i < steps; i++) {
    const q = r(), k = 48 + Math.floor(r() * 24)
    if (q < 0.5) { down.add(k); key(k, 1 + Math.floor(r() * 126)) } else if (q < 0.75 && down.size) { const d = [...down][Math.floor(r() * down.size)]; down.delete(d); key(d, 0) }
    else if (q < 0.85) { const id = ids[Math.floor(r() * ids.length)], v = p.params[id].spec; p.set(id, (v.parameter_mmin ?? 0) + r() * ((v.parameter_mmax ?? 127) - (v.parameter_mmin ?? 0))) }
    else if (raw) p.send(0xA0, k, Math.floor(r() * 128))
    if (ticks && p.metro) { for (let n = 0; n < 4; n++) { p.beats = beat; p.emit(p.metro, 0, ['bang']); beat += 1 / 32; p.clock.advance(1000 / 64) } } else p.clock.advance(r() * 80)
    ear.hear()
  }
  return { ear, beat, down, key }
}
const roll = (p, beat, n) => { for (let i = 0; i < n; i++) { if (p.metro) { p.beats = beat + i / 32; p.emit(p.metro, 0, ['bang']) } p.clock.advance(1000 / 64) } }

for (const slug of devices) {
  test(`${slug}: switched off, every note ends at once and none follows; keys let go meanwhile do not come back`, () => {
    let sounded = 0
    for (let seed = 1; seed <= 12; seed++) {
      const p = make(slug), r = random(seed * 7919), { ear, beat, down } = storm(p, r, { ticks: seed % 3 > 0 })
      sounded += ear.on.size; p.power(0); assert.deepEqual([...ear.hear()], [], `seed ${seed}: still sounding`)
      const before = ear.started; roll(p, beat, 100); p.clock.advance(21000); ear.hear(); assert.equal(ear.started, before, `seed ${seed}: a note started while the device was off`)
      // All keys go up while the device is off. On again, nothing may remember them. Devices that play by themselves are stopped by Live.
      down.clear(); p.power(1); roll(p, beat, 64); p.setSong('is_playing', 0); p.clock.advance(1000); ear.hear(); assert.deepEqual([...ear.on], [], `seed ${seed}: sounds after it came back`)
      assert.deepEqual(p.errors(), [])
    }
    assert.ok(sounded > 5, `only ${sounded} notes sounded when the device went off, so this proves little`)
  })
  test(`${slug}: deleted, every note ends at once`, () => {
    for (let seed = 1; seed <= 12; seed++) { const p = make(slug), { ear } = storm(p, random(seed * 104729), { ticks: seed % 3 > 0 }); p.free(); assert.deepEqual([...ear.hear()], [], `seed ${seed}`); const n = ear.started; p.clock.advance(21000); ear.hear(); assert.equal(ear.started, n, `seed ${seed}: a note started afterwards`) }
  })
  test(`${slug}: a key pressed while the device is off ends when it is let go after the device is on again`, () => {
    if (slug === 'lens') return                                      // the notes of the track do not visit its script at all
    const p = make(slug), raw = p.find('midiparse').length === 0, ear = new Ear(p); p.power(0); p.power(1); ear.on.add(60); raw ? p.send(0x80, 60, 64) : p.note(60, 0); p.clock.advance(5); assert.ok(!ear.hear().has(60))
  })
  if (boxes(open(slug).doc.patcher).some(b => b.text?.startsWith('metro'))) test(`${slug}: when Live stops with no key held, what the clock played ends`, () => {
    for (let seed = 1; seed <= 12; seed++) {
      const p = make(slug), { ear, down, key } = storm(p, random(seed * 1299709)); if ('ring' in p.params) p.set('ring', 0)
      for (const k of [...down]) key(k, 0)
      if (slug === 'roots') p.set('stop', 1)                           // Roots can be told to go on
      p.setSong('is_playing', 0); p.clock.advance(slug === 'echoes' ? 45000 : 5000); assert.deepEqual([...ear.hear()], [], `seed ${seed}`)
    }
  })
}
const script = p => p.find('v8.codebox').find(n => n.box.varname === 'script')?.script.g
for (const slug of of('instrument')) test(`${slug}: silent voices rest, notes and controls wake them, and switching it off lets go of every key`, () => {
  const p = new Patch(slug), all = p.poly.voices, resting = () => all.filter(v => v.muted).length, S = 48000
  // Preset menus do nothing when set to where they stand, so the first control is the first one that is no such menu.
  const id = Object.keys(p.params).find(k => !(k in (script(p)?.PRESETS ?? {}))), key = (k, v) => p.find('midiparse').length ? p.note(k, v) : p.send(v ? 0x90 : 0x80, k, v)
  p.process([], S * 0.7); assert.equal(resting(), all.length, 'after loading'); p.ran = 0; p.process([], S * 0.1); assert.equal(p.ran, 0)
  p.set(id, p.params[id].value); assert.equal(resting(), 0, 'a control'); p.process([], S * 0.7); assert.equal(resting(), all.length, 'after a control')
  // What each voice was last told to play, from the first note on.
  const last = all.map(() => 0), held = () => last.filter(Boolean).length; all.forEach((v, i) => { const set = v.dsp.set; v.dsp.set = (n, x) => { if (n === 'velocity') last[i] = x; set(n, x) } })
  key(48, 100); assert.equal(resting(), all.length - 1, 'a note'); assert.equal(held(), 1, 'one voice holds it'); assert.ok(p.process([], S * 0.2)[0].some(v => Math.abs(v) > 1e-3))
  p.power(0); assert.equal(held(), 0, 'switched off'); p.power(1); assert.equal(held(), 0, 'on again')
})
// Instruments whose script hands out the voices (builder/voices.js), with everything the device adds to it.
for (const slug of of('instrument').filter(s => open(s).doc.patcher.boxes.some(({ box }) => box.varname === 'script' && box.code?.includes('var PLAY =')))) test(`${slug}: after 25 storms of keys, fingers, pedals and controls nothing hangs; switched off or deleted in the middle, all of it ends at once`, () => {
  let most = 0, voices, poweredOff = 0, deleted = 0
  for (let seed = 1; seed <= 25; seed++) {
    const p = new Patch(slug), r = random(seed * 15485863), int = n => Math.floor(r() * n), pick = l => l[int(l.length)], down = [], last = p.poly.voices.map(() => 0), held = () => last.filter(Boolean).length; p.poly.voices.forEach((v, i) => { const { set } = v.dsp; v.dsp.set = (n, x) => { if (n === 'velocity') last[i] = x; return set(n, x) } })
    for (let i = 0; i < 80; i++) {
      const q = r(), c = pick([0, 0, 1, 2, 3, 15])
      if (q < 0.35) { const k = 36 + int(48); down.push([c, k]); p.send(0x90 | c, k, 1 + int(127)) } else if (q < 0.6 && down.length) { const [d, k] = down.splice(int(down.length), 1)[0]; p.send(0x80 | d, k, int(128)) } else if (q < 0.8) p.send(...pick([[0xd0 | c, int(128)], [0xe0 | c, int(128), int(128)], [0xb0 | c, 74, int(128)], [0xb0, 1, int(128)], [0xa0 | c, down[0]?.[1] ?? 60, int(128)], [0xb0, pick([64, 66]), int(128)]]))
      else if (q < 0.9) { const id = pick(Object.keys(p.params)), v = p.params[id].spec; p.set(id, (v.parameter_mmin ?? 0) + r() * ((v.parameter_mmax ?? 127) - (v.parameter_mmin ?? 0))) } else p.clock.advance(r() * 80)
      most = Math.max(most, held())
    }
    voices = p.poly.voices.length
    if (seed % 5 === 0) { poweredOff += held(); p.power(0) }
    else if (seed % 5 === 1) { deleted += held(); p.free() }
    else { for (const [c, k] of down) p.send(0x80 | c, k, 64); p.send(0xb0, 64, 0, 0xb0, 66, 0) }
    assert.equal(seed % 5 < 2 ? held() : 0, 0, `storm ${seed}: not at once`); p.clock.advance(5000); assert.equal(held(), 0, `storm ${seed}`); assert.deepEqual(p.errors(), [])
  }
  // Bass Synth Lite and Kick Lite have one voice. Both interruptions must actually cut a sounding note.
  assert.ok(most >= Math.min(4, voices), `only ${most} of ${voices} voices used`)
  assert.ok(poweredOff > 0 && deleted > 0, `notes at switch-off: ${poweredOff}, at deletion: ${deleted}`)
})
