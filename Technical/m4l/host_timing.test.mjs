import {test} from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {OUT} from './js_harness/amxd.mjs'
import {Patch} from './js_harness/patch.mjs'

const devices = JSON.parse(readFileSync(OUT + '/index.json', 'utf8')).devices

const script = p => [...p.nodes.values()].find(n => n.box.varname === 'script').script.g
function seven(p) { p.setSong('signature_numerator', 7); p.setSong('signature_denominator', 8) }

test('each MIDI clock receives host tempo before LiveAPI loads, opts out independently and stops', () => {
  for (const name of ['patternarp', 'deja', 'echoes', 'condition', 'gridwork', 'dig', 'hocket', 'strum']) {
    const p = new Patch(name, {tempo: 80}), g = script(p)
    assert.equal(g.P.follow_live, 1, name)
    assert.equal(g.ms ? g.ms(1) : g.beatMs, 750, name)
    p.setTempo(150)
    assert.equal(g.ms ? g.ms(1) : g.beatMs, 400, name)
    p.set('manual_bpm', 60).set('follow_live', 0)
    p.setSong('is_playing', 1)
    p.play(0, 1, g.localStep)
    assert.ok(Math.abs(g.localPos - 0.4) <= g.localStep + 1e-6, name)
    assert.equal(g.ms ? g.ms(1) : g.beatMs, 1000, name)
    p.setTempo(75)
    p.play(1, 2, g.localStep)
    assert.ok(Math.abs(g.localPos - 1.2) <= g.localStep + 1e-6, name)
    p.setSong('is_playing', 0)
    const end = g.localPos
    p.clock.advance(1100)
    assert.equal(g.localPos, end)
    assert.equal(g.localRunning, false)
    assert.deepEqual(p.errors(), [])
  }
})

test('bar restart uses both parts of the host signature and local mode uses 4/4', () => {
  const p = new Patch('hocket').set('restart', 1), g = script(p)
  seven(p)
  assert.equal(g.stepOf(3.5), 0)
  p.set('follow_live', 0)
  assert.equal(g.stepOf(3.5), 14)
  assert.equal(g.stepOf(4), 0)
})

test('bar tools use Set, clip and explicit meter in order', () => {
  for (const name of ['progress','hook','walker','pocket','mutate','learner','beatmap','ghost']) {
    const row = devices.find(d => (d.sources || [d.slug]).includes(name))
    const p = new Patch(row.slug), g = script(p)
    const paired = row.sources?.length === 2
    const mode = paired ? row.sources.indexOf(name) : 0
    if (paired) p.set('mode', mode)
    const id = paired ? (mode ? 'b_meter' : 'a_meter') : 'meter'
    seven(p)
    assert.equal(g.P[id], 0)
    assert.equal(g.barBeats(g.P[id]), 3.5)
    p.apply([], {clip:{time_selection_end:8,signature_numerator:5,signature_denominator:4}})
    assert.equal(g.barBeats(g.P[id]), 5)
    p.set(id, 2)
    assert.equal(g.barBeats(g.P[id]), 3)
  }
  const p = new Patch('progress').set('pace', 2)
  seven(p)
  const starts = () => [...new Set(p.apply([], {clip:{time_selection_end:7}}).map(n => n.start_time))]
  assert.deepEqual(starts(), [0, 3.5])
  p.set('meter', 1)
  assert.deepEqual(starts(), [0, 4])
})

test('audio follows host BPM and a 7/8 bar by default, manual BPM ignores tempo and signature changes', () => {
  const p = new Patch('spiral_m', {tempo: 105}), s = n => new Float64Array(n)
  function speed() {
    p.process([s(24000), s(24000)])
    const y = p.dsp.process([s(4801), s(4801)], 4801)[2]
    return (y[4800] - y[0] + 1) % 1 * 10
  }
  seven(p)
  assert.ok(Math.abs(speed() - 0.25) < 0.01)
  p.setTempo(210)
  assert.ok(Math.abs(speed() - 0.5) < 0.01)
  p.set('follow_live', 0).set('manual_bpm', 60)
  p.setSong('signature_numerator', 9)
  assert.ok(Math.abs(speed() - 0.125) < 0.01)
})

test('neighbouring instances remain independent and missing transport ticks stop the local clock', () => {
  const local = new Patch('patternarp', {tempo: 120}).set('follow_live', 0).set('manual_bpm', 75)
  const live = new Patch('patternarp', {tempo: 120})
  for (const p of [local, live]) {
    p.setTempo(150)
    p.play(0, 0.5, 1/16)
  }
  assert.equal(script(local).ms(1), 800)
  assert.equal(script(live).ms(1), 400)
  local.clock.advance(500)
  assert.equal(script(local).localRunning, false)
  local.play(0.5, 1, 1/16)
  assert.equal(script(local).localRunning, true)
  local.power(false)
  assert.equal(script(local).localRunning, false)
})

test('the 16 steps of a drum map scale to a bar, with the same accents on override', () => {
  const p = new Patch('beatmap').set('chaos', 0).set('swing', 50).set('fill', 0)
  seven(p)
  const phrase = length => p.apply([], {clip:{time_selection_end:length}})
  const a = phrase(3.5)
  p.set('meter',1)
  const b = phrase(4)
  assert.ok(a.length > 0)
  assert.deepEqual(a.map(n => [n.pitch,n.start_time / 3.5,n.velocity]), b.map(n => [n.pitch,n.start_time / 4,n.velocity]))
})
