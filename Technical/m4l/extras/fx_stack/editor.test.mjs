// Drive actual hit targets and cords in the frozen secondary view. Window
// creation, host undo and hardware mapping still require a real Live session.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { test } from 'node:test'
import { ROOT, unpack } from '../../js_harness/amxd.mjs'
import { Patch } from '../../js_harness/patch.mjs'

const folder = process.env.FX_STACK_OUT ?? join(ROOT, '../../Outputs/Openata Extras/FX Stack')
const raw = readFileSync(join(folder, 'Openata FX Stack.amxd'))
const pairs = [
  ['Drive','Tone'], ['Cutoff','Resonance'], ['Rate','Depth'],
  ['Time','Feedback'], ['Decay','Damping'], ['Period','Depth'],
  ['Width','Balance'], ['Threshold','Ratio'], ['Bits','Hold'],
]

function setup() {
  const p = new Patch(unpack(raw))
  const get = name => [...p.nodes.values()].find(n => n.box.varname === name)
  const sub = get('editor').patch
  const surface = sub.find('v8ui')[0].script, view = surface.g
  const writes = [], send = p.dsp.set
  p.dsp.set = (k,v) => { writes.push([k,v]); send(k,v) }
  function point(key, value) {
    surface.paint()
    const hit = view.hits.find(r => r.key === key && (value === undefined || r.value === value))
    assert.ok(hit, 'missing hit target ' + key)
    return [hit.x + hit.w / 2, hit.y + hit.h / 2]
  }
  function click(key,value) { view.onclick(...point(key,value),1,0,0) }
  function drag(key, dy, fine = false) {
    const [x,y] = point(key)
    view.onclick(x,y,1,0,0)
    view.ondrag(x,y-dy,1,0,+fine)
    view.ondrag(x,y-dy,0,0,+fine)
  }
  const expand = () => get('expand').click()
  return { p, sub, surface, view, writes, get, point, click, drag, expand }
}

test('Expand opens a local presentation view without adding or writing any parameter', () => {
  const a = setup(), b = setup()
  const front = a.sub.find('thispatcher')[0]
  assert.equal(front.frontRequests,0)
  assert.equal(a.get('expand').box.parameter_enable,0)
  assert.throws(() => a.get('a_x').in([0.1]),/unexpected control/)
  assert.equal(a.get('editor').box.patcher.openinpresentation,1)
  assert.deepEqual(a.surface.canvas.size,[1020,620])
  assert.deepEqual(a.sub.params,{})
  assert.equal(Object.keys(a.p.params).length,38)
  a.p.set('a_x',0.5)
  a.writes.length = 0
  const oldB = b.view.S.a_x
  a.expand()
  a.view.S.a_x = 0 // force a stale view, then verify the complete open snapshot
  a.expand()
  assert.equal(front.frontRequests,2)
  assert.equal(a.view.S.a_x,0.5)
  assert.deepEqual(a.writes,[])
  a.drag('a_x',16)
  assert.deepEqual(a.writes,[['a_x',0.6]])
  assert.equal(a.p.params.a_x.value,0.6)
  assert.equal(a.get('a_face').script.g.x,0.6)
  assert.equal(a.view.S.a_x,0.6)
  assert.equal(b.view.S.a_x,oldB)
  assert.equal(b.sub.find('thispatcher')[0].frontRequests,0)
  assert.deepEqual(b.writes,[])
  a.drag('a_x',16,true)
  assert.ok(Math.abs(a.view.S.a_x - 0.6125) < 1e-12)
  a.drag('a_x',900)
  assert.equal(a.view.S.a_x,1)
  a.view.ondblclick(...a.point('a_x'))
  assert.equal(a.view.S.a_x,a.p.params.a_x.spec.parameter_initial[0])
  a.p.free()
  assert.deepEqual(a.p.errors(),[])
})

test('all 54 pedal/effect pairings show the actual roles with one real dial per destination', () => {
  const a = setup()
  a.expand()
  for (const c of 'abcdef') {
    for (const suffix of ['x','y','mix']) {
      const { box } = a.get(c+'_'+suffix)
      assert.equal(box.maxclass,'live.dial')
      assert.equal(box.showname,0)
      assert.equal(box.shownumber,0)
      const v = box.saved_attribute_attributes.valueof
      const letter = c.toUpperCase(), number = suffix === 'x' ? 1 : 2
      assert.equal(v.parameter_longname, suffix === 'mix' ? 'Wet '+letter : letter+' Control '+number)
      assert.equal(v.parameter_shortname, suffix === 'mix' ? 'Wet '+letter : letter+' Ctrl '+number)
    }
    const face = a.get(c+'_face').script
    for (const [kind,expected] of pairs.entries()) {
      const id = c+'_effect'
      a.click(id)
      a.writes.length = 0
      a.click(id,kind)
      assert.deepEqual(a.writes, [[id,kind]])
      assert.equal(a.view.S[id],kind)
      assert.equal(face.g.kind,kind)
      const compact = face.paint(), large = a.surface.paint()
      for (const label of [...face.g.names[kind], 'Wet']) assert.ok(compact.includes('>'+label+'<'))
      for (const label of [...expected, 'Wet']) assert.ok(large.includes('>'+label+'<'))
      for (const value of face.g.units()) assert.ok(compact.includes('>'+value+'<'))
      assert.doesNotMatch(large + compact, /Ctrl [12]|Control [12]|NaN|undefined/)
    }
  }
  assert.deepEqual(a.p.errors(),[])
})

test('a preset, move, bypass and subsequent automation keep letter identity in both directions', () => {
  const a = setup()
  a.expand()
  a.click('factory')
  a.click('factory',3)
  assert.equal(a.writes.length,33)
  assert.equal(a.view.S.c_effect,3)
  assert.equal(a.view.S.d_effect,3)
  const before = a.point('d_mix'), c = a.view.S.c_mix, d = a.view.S.d_mix
  a.writes.length = 0
  a.click('d',-1)
  assert.equal(a.view.S.order,6)
  assert.equal(a.view.orderOf(a.view.S.order),'abdcef')
  assert.notDeepEqual(a.point('d_mix'),before)
  a.drag('d_mix',16)
  assert.deepEqual(a.writes,[['order',6],['d_mix',d+0.1]])
  assert.equal(a.view.S.c_mix,c)
  assert.equal(a.p.params.d_mix.value,d+0.1)
  a.p.set('d_mix',0.51)
  assert.equal(a.view.S.d_mix,0.51)
  a.click('d_on')
  assert.equal(a.p.params.d_on.value,0)
  a.get('d_later').click()
  assert.equal(a.view.S.order,0)
  assert.deepEqual(a.point('d_mix'),before)
  for (let i=0; i<720; ++i) {
    a.p.set('order',i)
    assert.equal(a.view.orderOf(a.view.S.order), a.get('board').script.g.decode(i))
  }
  assert.deepEqual(a.p.errors(),[])
})

test('live clock fields stay read-only, local values and both master controls use the real knobs', () => {
  const a = setup()
  a.expand()
  a.p.setSong('signature_numerator',7)
  a.p.setSong('signature_denominator',8)
  a.p.setTempo(173)
  assert.match(a.surface.paint(),/>173 BPM</)
  assert.ok(!a.view.hits.some(h => h.key.startsWith('manual_')))
  a.click('follow_live')
  a.drag('manual_bpm',-120)
  a.drag('manual_num',12)
  a.drag('manual_den',16)
  a.p.setTempo(130)
  assert.match(a.surface.paint(),/>90 BPM</)
  assert.equal(a.p.params.manual_num.value,7)
  assert.equal(a.p.params.manual_den.value,8)
  a.click('follow_live')
  assert.match(a.surface.paint(),/>130 BPM</)
  a.drag('stack_mix',-80)
  a.drag('output',-80)
  assert.equal(a.p.params.stack_mix.value,0.5)
  assert.equal(a.p.params.output.value,-21)
  const writes = a.writes.length
  a.click('factory')
  a.surface.paint()
  a.view.onclick(5,5,1)
  assert.equal(a.view.picker,null)
  assert.equal(a.writes.length,writes)
  assert.deepEqual(a.p.errors(),[])
})
