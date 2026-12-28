// Exercise the compiled files, using the separately shipped original Max devices as references.
import { test } from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'

process.env.CT_M4L_OUT ??= path.resolve(import.meta.dirname, '../../Outputs/Openata Max')
const { OUT, ROOT, open, unpack, boxes } = await import('./js_harness/amxd.mjs')
const { Patch } = await import('./js_harness/patch.mjs')
const { Stage } = await import('./devices/bridge/sim_live.mjs')
const legacy = path.resolve(ROOT, '../../Outputs/max_for_live')
const read = (...parts) => JSON.parse(fs.readFileSync(path.join(...parts), 'utf8'))
const devices = read(OUT, 'index.json').devices
const original = new Map(read(legacy, 'index.json').devices.map(e => [e.slug, e]))
const reference = slug => unpack(fs.readFileSync(path.join(legacy, original.get(slug).file)))
const paired = devices.filter(e => e.sources.length === 2)
const prefix = mode => mode ? 'b_' : 'a_'

test('45 host names match tools.json and cover exactly the 48 originals', () => {
  const mapped = read(ROOT, '../docs/tools.json').devices
  assert.equal(devices.length, 45)
  assert.equal(paired.length, 3)
  assert.equal(original.size, 48)
  assert.deepEqual(devices.flatMap(e => e.sources).sort(), [...original.keys()].sort())
  for (const e of devices) {
    assert.equal(path.basename(e.file), e.name + '.amxd')
    assert.equal(e.opened_in_live, false)
    for (const slug of e.sources) {
      const row = mapped.find(r => r.from === slug)
      assert.equal(row.merge_into || slug, e.slug)
      assert.equal(e.name, row.host_name)
      assert.equal(e.folder, row.folder)
      assert.equal(e.type, original.get(slug).type)
    }
    if (e.sources.length === 1) assert.deepEqual(e.parameters, original.get(e.slug).parameters)
  }
})

test('every editable patch and referenced dependency matches the compiled copy', () => {
  for (const e of devices) {
    const { doc, files } = open(e.slug)
    assert.deepEqual(read(OUT, 'patchers', e.folder + '.maxpat'), doc, e.name)
    const refs = boxes(doc.patcher).map(b => b.filename ||
      /^(?:js|poly~|node\.script) (\S+)/.exec(b.text)?.[1]).filter(name => name && name !== 'none')
    assert.deepEqual([...new Set(refs)].sort(), Object.keys(files).sort(), e.name)
    for (const [name, text] of Object.entries(files)) {
      assert.equal(fs.readFileSync(path.join(OUT, 'patchers', name), 'utf8'), text, name)
    }
  }
})

for (const e of paired) test(e.name + ' keeps every original control and reaches it from Push', () => {
  const p = new Patch(e.slug)
  assert.equal(e.push_banks[0].parameters[0], 'Mode')
  assert.deepEqual(e.push_banks.flatMap(b => b.parameters).sort(), e.parameters.map(q => q.name).sort())
  assert.deepEqual(p.params.mode.spec.parameter_enum, e.modes)
  const controls = []
  for (const [mode, source] of e.sources.entries()) {
    const old = new Patch(reference(source))
    p.set('mode', mode)
    for (const q of original.get(source).parameters) {
      const id = prefix(mode) + q.id
      controls.push(id)
      const spec = p.params[id].spec
      for (const prop of ['initial', 'type', 'mmin', 'mmax', 'enum', 'unitstyle', 'exponent']) {
        const key = 'parameter_' + prop
        assert.deepEqual(spec[key], old.params[q.id].spec[key], id + ' ' + key)
      }
    }
    if (!old.params.page) continue
    assert.equal(p.params.page.spec.parameter_enum.length, old.params.page.spec.parameter_enum.length)
    for (const page of old.params.page.spec.parameter_enum.keys()) {
      p.set('page', page)
      old.set('page', page)
      const visible = patch => Object.keys(patch.params).filter(k => k !== 'page' && !patch.params[k].node.box.hidden)
      assert.deepEqual(visible(p), ['mode', ...visible(old).map(k => prefix(mode) + k)])
    }
  }
  const meters = controls.filter(id => id.endsWith('_meter'))
  const existing = controls.filter(id => !meters.includes(id))
  assert.deepEqual(e.parameters.slice(1).map(q => q.id), [...existing, ...meters])
  if (meters.length) {
    const parameters = meters.map(id => e.parameters.find(p => p.id === id).name)
    assert.deepEqual(e.push_banks.at(-1), {name: 'Timing', parameters})
  }
  assert.deepEqual(p.errors(), [])
})

const notes = Array.from({ length: 24 }, (_, i) => ({
  note_id: i + 1, pitch: 45 + i * 5 % 13, velocity: 71 + i, start_time: i / 4, duration: 0.2,
  probability: 1, mute: 0
}))
const ctx = {
  clip: { time_selection_start: 0, time_selection_end: 8 }, seed: 11,
  scale: { scale_mode: 1, root_note: 3, scale_intervals: [0, 2, 3, 5, 7, 8, 10] }
}
for (const e of paired.filter(e => e.type !== 'midi_effect')) {
  test(e.name + ' matches both originals at defaults and control limits, including the display', () => {
    const p = new Patch(e.slug), old = e.sources.map(slug => new Patch(reference(slug)))
    for (const mode of [0, 1]) {
      const q = old[mode], slug = e.sources[mode]
      p.set('mode', mode)
      const compare = what => {
        p.clock.advance(100)
        q.clock.advance(100)
        assert.deepEqual(p.apply(notes, ctx), q.apply(notes, ctx), what)
        assert.equal(p.hero.paint(), q.hero.paint(), what + ' display')
      }
      compare(slug)
      for (const { id, min, max, default: reset } of original.get(slug).parameters) {
        for (const value of [min, max, reset]) {
          p.set(prefix(mode) + id, value)
          q.set(id, value)
          compare(slug + ' ' + id + ' ' + value)
        }
      }
      // Leave a non-default setting in this mode while testing the other one.
      p.set(prefix(mode) + 'seed', 86)
      q.set('seed', 86)
    }
    for (const mode of [0, 1]) {
      p.set('mode', mode)
      p.clock.advance(100)
      assert.deepEqual(p.result(), old[mode].apply(notes, ctx))
    }
  })
}

for (const [mode, slug] of ['onekey', 'roots'].entries()) {
  test('Chords matches ' + slug + ' notes, timing and display at both limits of every control', () => {
    const options = () => ({ live: { live_set: { root_note: 3, scale_intervals: [0, 2, 3, 5, 7, 8, 10] } } })
    const p = new Patch('onekey', options()).set('mode', mode), q = new Patch(reference(slug), options())
    const play = patch => {
      patch.clock.advance(400)
      patch.note(57, 99)
      patch.clock.advance(8)
      patch.note(64, 105)
      patch.clock.advance(90)
      const display = patch.hero.paint()
      patch.note(57, 0)
      patch.note(64, 0)
      patch.clock.advance(240)
      return { display, midi: JSON.parse(JSON.stringify(patch.midi.splice(0))) }
    }
    assert.deepEqual(play(p), play(q))
    for (const { id, min, max, default: reset } of original.get(slug).parameters) {
      for (const value of [min, max, reset]) {
        p.set(prefix(mode) + id, value)
        q.set(id, value)
        assert.deepEqual(play(p), play(q), slug + ' ' + id + ' ' + value)
      }
    }
    assert.deepEqual(p.errors(), [])
  })
}

test('switching Chords releases sounding notes and cancels pending bass, drones and latch', () => {
  for (const delay of [1, 95]) {
    const p = new Patch('onekey').set('b_latch', 1).set('b_bass', 3).set('b_drone', 3).set('b_wait', 60)
    const sounding = new Set()
    const update = () => {
      for (const { data: [key, velocity] } of p.midi.splice(0)) velocity ? sounding.add(key) : sounding.delete(key)
      return sounding.size
    }
    for (const mode of [0, 1, 0, 1]) {
      p.note(60, 106)
      p.clock.advance(delay)
      if (mode) p.note(60, 0)
      assert.ok(update() > 0)
      p.set('mode', 1 - mode)
      p.clock.advance(1)
      assert.equal(update(), 0)
      p.note(60, 0)
      p.clock.advance(8000)
      assert.deepEqual(p.midi, [])
    }
    assert.deepEqual(p.errors(), [])
  }
})

test('all 13 MIDI Tools pass unsupported clip dictionaries through unchanged in a single synchronous reply', () => {
  const tools = devices.filter(e => ['midi_generator', 'midi_transformation'].includes(e.type))
  assert.equal(tools.length, 13)
  for (const e of tools) {
    const p = new Patch(e.slug)
    const input = [{ ...notes[0], duration: 0.0001, custom_data: [1, 3] }]
    for (const kind of ['Step Sequencer', 1, null, 'future_kind']) {
      assert.deepEqual(p.apply(input, { clip: { midi_clip_type: kind } }), input, e.name)
      assert.deepEqual(p.apply(input, { midi_clip_type: kind }), input, e.name)
      assert.deepEqual(p.apply(input, { midi_clip_type: kind, clip: { midi_clip_type: 'notes' } }), input, e.name)
    }
    const expected = p.apply(notes, ctx)
    assert.deepEqual(p.apply(notes, { ...ctx, clip: { ...ctx.clip, midi_clip_type: 'MIDI Notes' } }), expected, e.name)
  }
})

test('Agent Access starts off, refuses unknown clip subtypes before reading or writing and accepts MIDI Notes', () => {
  const s = new Stage(), clip = 'clip-' + s.live.verse.id
  assert.equal(s.p.params.access.value, 0)
  s.p.set('access', 2)
  const before = s.ask('live_get_notes', { clip })
  const api = s.g.LiveAPI.prototype, info = Object.getOwnPropertyDescriptor(api, 'info').get
  Object.defineProperty(api, 'info', { get() {
    return this.o?.type === 'Clip' ? 'type Clip\nproperty midi_clip_type int' : info.call(this)
  } })
  const refusal = err => err.code === 'unsupported_clip'
  for (const kind of ['Step Sequencer', 0, null, 'unknown']) {
    s.live.verse.props.midi_clip_type = kind
    assert.throws(() => s.ask('live_get_notes', { clip }), refusal)
    assert.throws(() => s.ask('live_set_notes', { clip, mode: 'add', notes: [[60, 7, 0.5, 90]], reason: 'Simulation' }), refusal)
  }
  s.live.verse.props.midi_clip_type = 'MIDI Notes'
  assert.deepEqual(s.ask('live_get_notes', { clip }), before)
  const bass = s.live.song.kids.tracks[1]
  const request = { track: 'track-' + bass.id, scene: 'scene-' + s.live.song.kids.scenes[1].id,
    kind: 'clip', name: 'New', notes: [[60, 1, 0.5, 90]], reason: 'Simulation' }
  // Only after creation can the host disclose the type. Leave the new clip untouched.
  assert.throws(() => s.ask('live_create', request), e => refusal(e) && /empty clip/.test(e.message))
  const created = bass.kids.clip_slots[1].kids.clip
  assert.equal(created.props.name, '')
  assert.deepEqual(created.notes, [])
})
