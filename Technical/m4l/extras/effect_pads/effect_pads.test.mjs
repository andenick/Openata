import { test } from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { ROOT, open, unpack } from '../../js_harness/amxd.mjs'
import { Patch } from '../../js_harness/patch.mjs'
import { Song } from '../../devices/lens/stage.mjs'

const dir = path.resolve(ROOT, '../../Outputs/Openata Extras/Effect Pads')
const name = 'Openata Pad Pressure - Effect Pads'
const built = () => unpack(fs.readFileSync(path.join(dir, name + '.amxd')))
const near = (a, b) => assert.ok(Math.abs(a - b) < 1e-6, a + ' vs ' + b)
function rig() {
  const p = new Patch(built()).set('smooth', 0).set('depth', 100).set('back', 400)
  const song = new Song()
  const params = Array.from({ length: 32 }, (_, i) => song.param('Knob ' + (i + 1), -5, -10, 10))
  song.me = song.device('Pads', [song.param('Depth')])
  song.track('Pads', [song.me])
  song.track('Synth', [song.device('Filter', params)])
  p.find('v8.codebox')[0].script.g.LiveAPI = song.api()
  const wait = n => p.clock.advance(n)
  const remote = i => p.find('live.remote~')[i]
  const read = i => p.find('line~')[i].at()
  const map = (i, knob = params[i]) => {
    song.view.parameter = song.me.parameters[0]
    p.set('pad', i % 16 + 1).set('axis', Math.floor(i / 16)).set('assign', 1)
    wait(100)
    song.view.parameter = knob
    wait(110)
    assert.equal(p.params.assign.value, 0)
  }
  return { p, song, params, map, remote, read, wait }
}

test('the editable patch and display match the frozen device, with all six modes and 32 remote pairs', () => {
  const { doc, files } = built(), { p } = rig()
  assert.deepEqual(doc, JSON.parse(fs.readFileSync(path.join(dir, 'Editable', name + '.maxpat'))))
  assert.equal(Object.keys(files).length, 1)
  for (const [file, text] of Object.entries(files)) assert.equal(fs.readFileSync(path.join(dir, 'Editable', file), 'utf8'), text)
  assert.equal(doc.patcher.is_mpe, 1)
  assert.equal(p.params.mode.value, 5)
  assert.deepEqual(p.params.mode.spec.parameter_enum, ['Roll', 'Swell', 'Shape', 'Spread', 'Latch', 'Effect pads'])
  assert.equal(p.find('live.remote~').length, 32)
  p.find('line~').forEach((r, i) => assert.equal(r.out[0][0][0], p.find('live.remote~')[i]))
  assert.match(p.hero.paint(), /Effect pads/)
})

test('each pad maps two distinct controls, starts at their current values and emits no musical notes', () => {
  const { p, map, params, remote, read } = rig()
  for (let i = 0; i < 32; i++) {
    map(i)
    assert.equal(remote(i).id, params[i].id)
    near(read(i), 0.25)
    assert.match(p.hero.paint(), new RegExp(params[i].name))
  }
  for (let i = 0; i < 16; i++) {
    p.send(0x90 + i, 36 + i, 48, 0xd0 + i, 127, 0xb0 + i, 74, i % 2 ? 0 : 127)
    near(read(i), 1)
    near(read(16 + i), i % 2 ? 0 : 1)
  }
  p.set('let_go', 1)
  p.clock.advance(401)
  for (let i = 0; i < 32; i++) near(read(i), 0.25)
  assert.deepEqual(p.bytes, [])
  assert.deepEqual(p.errors(), [])
})

test('poly pressure isolates notes, slide follows its channel, and lifting ramps both controls home', () => {
  const { p, map, read, wait } = rig()
  for (const i of [0, 1, 16, 17]) map(i)
  p.send(0x91, 36, 1, 0x92, 37, 1, 0xa1, 36, 127, 0xb1, 74, 0)
  near(read(0), 1); near(read(1), 0.25); near(read(16), 0); near(read(17), 0.25)
  p.send(0x92, 36, 0)
  wait(400)
  near(read(0), 1)
  p.send(0x91, 36, 0)
  wait(200)
  near(read(0), 0.625); near(read(16), 0.125)
  wait(200)
  near(read(0), 0.25); near(read(16), 0.25)
})

test('double tap holds the peak and last slide through reset messages, next tap releases', () => {
  const { p, map, read, wait } = rig()
  map(0); map(16)
  p.send(0x91, 36, 64, 0x81, 36, 0)
  wait(115)
  p.send(0x91, 36, 64, 0xd1, 127, 0xb1, 74, 0, 74, 64, 0xd1, 0, 0x81, 36, 0)
  wait(3000)
  near(read(0), 1); near(read(16), 0)
  p.send(0x91, 36, 90, 0x81, 36, 0)
  wait(401)
  near(read(0), 0.25); near(read(16), 0.25)
  p.set('twice', 0)
  p.send(0x90, 36, 127, 36, 0, 36, 127, 36, 0)
  wait(401)
  near(read(0), 0.25)
})

test('rejects automated, stepped, busy and duplicate targets without losing an earlier map', () => {
  const { p, map, params, remote, wait, song } = rig()
  map(0)
  for (const key of ['automation_state', 'is_enabled', 'is_quantized']) {
    params[1][key] = key === 'is_enabled' ? 0 : 1
    map(0, params[1]); assert.equal(remote(0).id, params[0].id)
    params[1][key] = key === 'is_enabled' ? 1 : 0
  }
  map(1, params[0]); assert.equal(remote(1).id, 0)
  p.set('assign', 1)
  wait(100)
  song.view.parameter = song.me.parameters[0]
  wait(16000)
  assert.equal(remote(1).id, 0)
  assert.equal(p.params.assign.value, 0)
  p.set('pad', 1).set('unlink', 1)
  assert.equal(remote(0).id, 0)
})

test('panic, stop, remapping the keyboard, bypass, delete and mode changes cannot leave held controls', () => {
  for (const end of ['panic', 'stop', 'first', 'off', 'delete', 'mode']) {
    const { p, map, remote, read, wait } = rig()
    map(0)
    p.setSong('is_playing', 1)
    p.send(0x90, 36, 127)
    near(read(0), 1)
    if (end === 'panic') p.send(0xb0, 123, 0)
    if (end === 'first') p.set('first', 40)
    if (end === 'stop') p.setSong('is_playing', 0)
    if (end === 'off') p.power(0)
    if (end === 'delete') p.free()
    if (end === 'mode') p.set('mode', 0)
    wait(700)
    near(read(0), 0.25)
    if (['off', 'delete', 'mode'].includes(end)) assert.equal(remote(0).id, 0)
    assert.deepEqual(p.errors(), [])
  }
})

test('the original five modes still match Pad Pressure for the same pressure and release sequence', () => {
  for (let mode = 0; mode < 5; mode++) {
    const play = p => {
      p.set('mode', mode)
      p.send(0x93, 54, 100, 0xd3, 116)
      p.clock.advance(400)
      p.send(0x83, 54, 64)
      p.clock.advance(300)
      p.set('let_go', 1)
      p.clock.advance(40)
      assert.deepEqual(p.errors(), [])
      return p.bytes
    }
    assert.deepEqual(play(new Patch(built())), play(new Patch(open('dig'))), 'mode ' + mode)
  }
})

test('window limits, pressure shaping, depth and smooth time affect the addressed target only', () => {
  const { p, map, read, wait } = rig()
  map(0)
  p.set('first', 112).set('depth', 40).set('smooth', 100)
  p.set('soft', 20).set('firm', 100)
  p.send(0x90, 111, 127, 0xd0, 127)
  wait(200)
  near(read(0), 0.25)
  p.send(0x90, 112, 20)
  wait(100)
  near(read(0), 0.25)
  p.send(0xa0, 112, 60)
  wait(50)
  near(read(0), 0.325)
  wait(50)
  near(read(0), 0.4)
  p.set('depth', 0)
  wait(101)
  near(read(0), 0.25)
})

test('changing from a running Roll to Effect pads clears repeats and sends the pending note-off', () => {
  const { p, wait } = rig()
  p.set('mode', 0)
  p.send(0x93, 54, 95, 0xd3, 123)
  wait(133)
  p.set('mode', 5)
  wait(1)
  const bytes = p.bytes.splice(0).map(b => b.data[0])
  assert.ok(bytes.includes(0x93))
  assert.deepEqual(bytes.slice(-3), [0x83, 54, 64])
  wait(4000)
  assert.deepEqual(p.bytes, [])
})
