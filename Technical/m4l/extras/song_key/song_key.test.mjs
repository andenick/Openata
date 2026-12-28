import test from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { Patch } from '../../js_harness/patch.mjs'
import { unpack } from '../../js_harness/amxd.mjs'

const url = new URL('../../../../Outputs/Openata Extras/Song Key/Openata Song Key.amxd', import.meta.url)
const device = unpack(readFileSync(url))
const make = options => new Patch(device, options)
const take = p => { p.clock.advance(0); return p.bytes.splice(0).flatMap(x => x.data) }
const send = (p, ...bytes) => { p.send(...bytes); return take(p) }
const probe = (p, pitch) => send(p, 144, pitch, 90, 128, pitch, 48)
const major = { root_note: 0, scale_mode: 1, scale_name: 'Major', scale_intervals: [0,2,4,5,7,9,11] }

test('the frozen file is MPE-enabled, displays the key and never writes the Set', () => {
  assert.equal(device.doc.patcher.is_mpe, 1)
  assert.ok(Object.keys(device.files).some(f => f.endsWith('.js')))
  const song = structuredClone(major), p = make({ live: { live_set: song } })
  assert.match(p.hero.paint(), /C Major/)
  assert.deepEqual(probe(p, 61), [144,60,90,128,60,48])
  p.set('source', 1).set('root', 8).set('share', 1)
  assert.deepEqual(song, major)
  assert.match(p.hero.paint(), /Ab Major/)
  assert.deepEqual(p.errors(), [])
})

test('Live reconnects, follows custom intervals and polls for missed notifications', () => {
  const p = make()
  assert.equal(probe(p, 61)[1], 61)
  p.live.objects.live_set = structuredClone(major)
  p.clock.advance(1100)
  assert.equal(probe(p, 61)[1], 60)
  p.live.set('live_set', 'root_note', 2)
  p.live.set('live_set', 'scale_intervals', [12,7,0,7,3])
  p.clock.advance(0)
  assert.equal(probe(p, 61)[1], 62)
  p.live.objects.live_set.scale_mode = 0
  p.clock.advance(1100)
  assert.equal(probe(p, 61)[1], 61)
  p.live.set('live_set', 'scale_mode', 1)
  p.live.set('live_set', 'scale_intervals', [0,99])
  p.clock.advance(0)
  assert.equal(probe(p, 61)[1], 61)
})

test('the Live API may return individual properties as scalar values', () => {
  const p = make()
  const values = { ...major, root_note: 2, scale_intervals: [0,3,7] }
  const logic = p.find('v8.codebox').find(n => n.box.varname === 'script').script.g
  logic.reader = { id: 1, get: id => values[id] }
  p.clock.advance(1100)
  assert.equal(probe(p,61)[1],62)
  values.scale_mode = 0
  p.clock.advance(1100)
  assert.equal(probe(p,61)[1],61)
})

test('two patches share keys over the real send/receive wiring in either load order', () => {
  for (const first of [true,false]) {
    const bus = {names:new Map(),ports:{}}
    const rx = () => make({bus}).set('source',2).set('share',1)
    const tx = () => make({bus}).set('source',1).set('snap',3).set('share',1)
    const [r,s] = first ? [rx(),tx()] : (() => { const s = tx(); return [rx(),s] })()
    assert.equal(probe(s,61)[1],61)
    assert.equal(probe(r,61)[1],60)
    s.set('root',2)
    assert.equal(probe(r,61)[1],61)
    s.set('root',0)
    assert.equal(probe(r,61)[1],60)
    s.power(false)
    assert.equal(probe(r,61)[1],61)
    s.power(true); s.clock.advance(1)
    assert.equal(probe(r,61)[1],60)
    s.free()
    assert.equal(probe(r,61)[1],61)
  }
})

test('same-channel collisions hold until the final release despite a scale change', () => {
  const p = make().set('source',1)
  assert.deepEqual(send(p,144,60,90,61,102),[144,60,90])
  p.set('root',2)
  assert.deepEqual(send(p,128,60,40),[])
  assert.deepEqual(send(p,160,61,75),[160,60,75])
  assert.deepEqual(send(p,128,61,82),[128,60,82])
  assert.deepEqual(send(p,144,61,70),[144,61,70])
  p.set('shift',12)
  assert.deepEqual(send(p,144,61,85,61,0,61,0),[144,73,85,144,61,0,144,73,0])
})

test('MPE channels keep independent pressure, bend, CC, velocity and releases', () => {
  const p = make().set('source',1).set('snap',2)
  assert.deepEqual(send(p,145,61,88,146,61,102),[145,62,88,146,62,102])
  const expression = [209,70,178,74,90,226,2,66]
  assert.deepEqual(send(p,161,61,53,...expression),[161,62,53,...expression])
  assert.deepEqual(send(p,129,61,47,130,61,34),[129,62,47,130,62,34])
})

test('stopping, channel panic, bypass and deletion release held notes and sustain', () => {
  for (const action of ['stop','panic','power','free']) {
    const p = make().set('source',1)
    p.setSong('is_playing',1)
    send(p,177,64,127,145,61,99)
    p.clock.advance(100)
    if (action === 'stop') p.setSong('is_playing',0)
    if (action === 'panic') p.send(177,123,0)
    if (action === 'power') p.power(false)
    if (action === 'free') p.free()
    assert.deepEqual(take(p), [177,64,0,129,60,64,...(action === 'panic' ? [177,123,0] : [])], action)
  }
})

test('all pitches and shifts stay in range, even at the ends of the keyboard', () => {
  const p = make().set('source',1).set('root',1).set('scale',7)
  for (const shift of [-12,0,12]) for (const snap of [0,1,2,3]) {
    p.set('shift',shift).set('snap',snap)
    for (let key=0;key<128;key++) {
      const out = probe(p,key), q = out[1]
      assert.deepEqual(out,[144,q,90,128,q,48])
      assert.ok(q>=0 && q<=127)
      if (snap===3) assert.equal(q,key)
      else assert.ok([1,3,5,8,10].includes(q%12))
    }
  }
})
