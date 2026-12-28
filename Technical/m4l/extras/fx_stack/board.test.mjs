// Exercise the frozen Max device, including its real patch cords and redraw tasks.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { ROOT, unpack } from '../../js_harness/amxd.mjs'
import { Patch } from '../../js_harness/patch.mjs'

const folder = process.env.FX_STACK_OUT ?? join(ROOT, '../../Outputs/Openata Extras/FX Stack')
const raw = readFileSync(join(folder, 'Openata FX Stack.amxd'))
const catalogue = JSON.parse(readFileSync(join(ROOT, '../stack/catalogue.json')))
const letters = [...'abcdef']
const liveId = id => id === 'mix' ? 'stack_mix' : id
const make = () => {
  const p = new Patch(unpack(raw))
  const byName = id => [...p.nodes.values()].find(n => n.box.varname === id)
  const board = byName('board').script.g
  const writes = []
  const set = p.dsp.set
  p.dsp.set = (id, v) => { writes.push([id, v]); set(id, v) }
  return { p, byName, board, writes, display: byName('path').script.g }
}
const snapshot = p => Object.fromEntries(Object.entries(p.params).filter(([, q]) => q.spec.parameter_invisible !== 2).map(([id, q]) => [id, q.value]))

test('all 33 IDs, 8 Push banks, 6 enable buttons and 4 local timing controls have fixed assignments', () => {
  const { p, byName, writes } = make()
  const { parameters, openrect } = unpack(raw).doc.patcher
  assert.equal(openrect[3], 169)
  const banks = Object.values(parameters.parameterbanks)
  assert.deepEqual(banks.map(b => b.name), ['Main','A','B','C','D','E','F','Timing'])
  const names = ids => ids.map(id => p.params[id].spec.parameter_longname)
  const first = catalogue.slots.slice(0, 8).map(s => liveId(s.id))
  assert.deepEqual(banks[0].parameters, names(first))
  assert.deepEqual(banks[0].buttons, ['-', ...names(letters.map(c => c + '_on')), '-'])
  for (const [i, c] of letters.entries()) {
    assert.deepEqual(banks[i+1].parameters, [...names(['effect','x','y','mix','on'].map(k => c+'_'+k)), '-', '-', '-'])
    assert.deepEqual(p.params[c+'_effect'].spec.parameter_enum, catalogue.effects)
    for (const k of ['earlier','later']) assert.equal(byName(c+'_'+k).box.parameter_enable, 0)
  }
  assert.deepEqual(banks[7].parameters, [...names(['follow_live','manual_bpm','manual_num','manual_den']), '-', '-', '-', '-'])
  assert.equal(Object.keys(snapshot(p)).length, 37)
  assert.equal(p.params.order.spec.parameter_invisible, 1)
  assert.equal(p.params.factory.spec.parameter_invisible, 2)
  for (const slot of catalogue.slots) {
    const q = p.params[liveId(slot.id)]
    assert.equal(q.spec.parameter_initial[0], slot.default)
    assert.equal(q.spec.parameter_mmin ?? 0, slot.min)
    assert.equal(q.spec.parameter_mmax, slot.max)
    assert.equal(q.spec.parameter_invisible !== 1, slot.automatable)
  }
  for (const [id, q] of Object.entries(p.params)) {
    if (id === 'factory') continue
    assert.ok(q.spec.parameter_shortname.length <= 9)
    writes.length = 0
    p.set(id, q.spec.parameter_mmax)
    assert.deepEqual(writes, [[id, q.spec.parameter_mmax]], id)
  }
  assert.deepEqual(p.errors(), [])
})

test('all 720 restored orders move complete pedal groups, with letter identity and alignment intact', () => {
  const { p, board, display, byName, writes } = make()
  assert.equal(Object.keys(board.RECTS).length, 66)
  const seen = new Set()
  for (let code = 0; code < 720; code++) {
    p.set('order', code)
    p.clock.advance(1)
    const row = display.order.toLowerCase()
    assert.equal(board.encode(row), code)
    assert.deepEqual([...row].sort(), letters)
    seen.add(row)
    for (const [name, rect] of Object.entries(board.RECTS)) {
      const b = byName(name).box
      const shift = (row.indexOf(name[0]) - letters.indexOf(name[0])) * board.PITCH
      assert.deepEqual([...b.presentation_rect], [rect[0] + shift, ...rect.slice(1)], name)
    }
  }
  assert.equal(seen.size, 720)
  assert.equal(writes.length, 720)
  assert.ok(writes.every(([id]) => id === 'order'))
  assert.equal(board.decode(120), 'bacdef')
  assert.equal(board.decode(6), 'abdcef')
  assert.equal(board.decode(5.99), 'abdcef')
  assert.equal(board.decode(-1), 'abcdef')
  assert.equal(board.decode(999), 'fedcba')
  assert.equal(board.encode('aaacde'), -1)
})

test('two echoes move once per arrow, preserve automation and reload without replaying the menu or a move', () => {
  const { p, writes, byName, display } = make()
  const click = id => byName(id).click()
  p.set('factory', 3).set('c_mix', 0.781).set('d_mix', 0.22)
  assert.equal(p.params.c_effect.value, 3)
  assert.equal(p.params.d_effect.value, 3)
  const old = snapshot(p)
  writes.length = 0
  click('a_earlier')
  click('f_later')
  click('d_earlier')
  assert.deepEqual(writes, [['order', 6]])
  assert.deepEqual(snapshot(p), { ...old, order: 6 })
  assert.equal(display.order, 'ABDCEF')
  click('d_later')
  click('c_later')
  p.clock.advance(1)
  assert.equal(display.order, 'ABDCEF')
  p.set('c_x', 0.05)
  assert.equal(p.params.d_x.value, old.d_x)
  assert.equal(p.params.factory.value, 0)
  const fresh = make()
  for (const [id, v] of Object.entries(snapshot(p)).reverse()) fresh.p.set(id, v)
  fresh.p.clock.advance(1)
  assert.deepEqual(snapshot(fresh.p), snapshot(p))
  assert.equal(fresh.display.order, 'ABDCEF')
  assert.equal(fresh.byName('c_face').script.g.x, 0.05)
})

test('a host that refuses to move presentation objects retains fixed controls and an accurate signal path', () => {
  const { p, byName, board, display } = make()
  for (const name of Object.keys(board.RECTS)) {
    const b = byName(name).box
    b.setattr = () => {}
    b.getattr = k => b[k]
  }
  byName('a_later').click()
  p.clock.advance(1)
  assert.equal(board.fixed, true)
  assert.equal(display.order, 'BACDEF')
  assert.equal(p.params.order.value, 120)
  for (const [name, r] of Object.entries(board.RECTS)) assert.deepEqual([...byName(name).box.presentation_rect], [...r])
  p.set('a_mix', 0.295)
  assert.equal(byName('a_face').script.g.wet, 0.295)
})

test('all seven factory starting points update 33 real controls and DSP together, with local timing preserved', () => {
  const { p, writes, display } = make()
  assert.equal(catalogue.presets.length, 7)
  p.set('follow_live', 0).set('manual_num', 7).set('manual_den', 8).set('manual_bpm', 72)
  for (const [i, preset] of catalogue.presets.entries()) {
    assert.equal(p.params.factory.spec.parameter_enum[i+1], preset.name)
    writes.length = 0
    p.set('factory', i+1)
    p.clock.advance(1)
    assert.equal(writes.length, 33)
    const changed = Object.fromEntries(writes)
    for (const [key, val] of Object.entries(preset.controls)) {
      const id = liveId(key)
      assert.equal(p.params[id].value, val, preset.name + ' ' + id)
      assert.equal(changed[id], val)
    }
    assert.equal(display.order, preset.name === 'Soft edges' ? 'BACDEF' : 'ABCDEF')
    assert.equal(p.params.factory.value, 0)
    assert.equal(p.params.manual_num.value, 7)
    assert.equal(p.params.manual_den.value, 8)
    assert.equal(p.params.manual_bpm.value, 72)
    assert.equal(p.params.follow_live.value, 0)
  }
  assert.deepEqual(p.errors(), [])
})

test('the six meter wires address their own letter, including after a reorder', () => {
  const { p, byName } = make()
  p.set('order', 719)
  p.clock.advance(1)
  const zeros = Array.from({ length: 8 }, () => [0])
  for (const [i, c] of letters.entries()) {
    zeros[i+2][0] = 1.2
    p.look(p.find('gen~')[0], zeros)
    zeros[i+2][0] = 0
    for (const k of letters) assert.equal(byName(k+'_face').script.g.level, k === c ? 9 : 0)
  }
  const quiet = new Float64Array(1800)
  p.process([quiet.fill(0.1),quiet, new Float64Array(1800)])
  assert.ok(byName('a_face').script.g.level > 0)
})

test('all nine diagrams respond to both knobs, keep contrast and label physical units', () => {
  const { p, byName, board } = make()
  const face = byName('d_face').script
  const lum = c => c.slice(0,3).reduce((s,v,i) => s + [0.2126,0.7152,0.0722][i]*(v<=0.04045 ? v/12.92 : ((v+0.055)/1.055)**2.4), 0)
  const atHalf = [['12.0 dB','50%'],['1.05 k','50%'],['0.48 Hz','50%'],['1/4','35%'],['50%','50%'],
                  ['1/4','50%'],['100%','0%'],['-24 dB','6.5x'],['9','17 smp']]
  for (const [i, expected] of atHalf.entries()) {
    p.set('d_effect', i).set('d_x', 0.5).set('d_y', 0.5)
    assert.deepEqual([...face.g.units()], expected)
    const bg = byName('d_paint').box.bgcolor, fg = byName('d_letter').box.textcolor
    assert.deepEqual(bg, [...board.PALETTE[i]])
    const a = lum(bg), b = lum(fg)
    assert.ok((0.05 + Math.max(a,b)) / (0.05 + Math.min(a,b)) >= 4.5)
    const drawing = face.paint()
    assert.ok(drawing.includes(expected[0]) && drawing.includes(expected[1]))
    for (const knob of ['d_x','d_y']) {
      for (const v of [0,1]) {
        p.set(knob, v)
        assert.notEqual(face.paint(), drawing)
      }
      p.set(knob, 0.5)
    }
    assert.deepEqual(p.errors(), [])
  }
})

test('actual Set observers feed clock, meter, transport, seeks and the per-instance echo cap indicator', () => {
  const { p, byName, writes } = make()
  const face = byName('d_face').script.g
  p.set('d_x', 1)
  p.setSong('signature_numerator', 7)
  p.setSong('signature_denominator', 8)
  p.setSong('is_playing', 1)
  p.setSong('current_song_time', 12.375)
  p.setSong('current_song_time', 2)
  p.setSong('is_playing', 0)
  p.setTempo(120)
  assert.equal(face.bar * 60 / face.bpm, 1.75)
  assert.equal(face.units()[0], 'Bar')
  assert.deepEqual(writes.slice(-7), [['live_num',7],['live_den',8],['live_playing',1],
    ['live_beat',12.375],['live_beat',2],['live_playing',0],['tempo',120]])
  p.setTempo(45)
  assert.equal(face.units()[0], '4s cap')
  p.set('manual_num', 7).set('manual_den', 8).set('manual_bpm', 120).set('follow_live', 0)
  p.setTempo(90)
  assert.equal(face.bar * 60 / face.bpm, 1.75)
  p.set('follow_live', 1)
  assert.equal(face.bpm, 90)
  const link = p.find('plugphasor~')[0].out[0][0]
  assert.equal(link[0], p.find('gen~')[0])
  assert.equal(link[1], 2)
})

test('a partially rejected second move restores every box from the last confirmed path', () => {
  const { p, byName, board, display } = make()
  byName('a_later').click()
  p.clock.advance(1)
  assert.equal(board.lastPath,'bacdef')
  const coords = Object.keys(board.RECTS).map(k => [k, [...byName(k).box.presentation_rect]])
  byName('c_face').box.setattr = () => { throw Error('locked panel') }
  byName('b_earlier').click()
  byName('a_later').click()
  p.clock.advance(1)
  assert.equal(board.fixed,true)
  assert.equal(display.order,'BCADEF')
  for (const [name, rect] of coords) assert.deepEqual([...byName(name).box.presentation_rect],rect)
})
