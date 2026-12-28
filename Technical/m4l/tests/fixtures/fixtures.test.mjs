import { test } from 'node:test'
import assert from 'node:assert/strict'
import { Patch } from '../../js_harness/patch.mjs'
import * as M from '../../genexpr/measure.mjs'

const hz = (y, sr = 48000) => { let first, last, n = 0; for (let i = 1; i < y.length; i++) if (y[i - 1] <= 0 && y[i] > 0) { const t = i - 1 + y[i - 1] / (y[i - 1] - y[i]); first ??= t; last = t; n++ } return sr * (n - 1) / (last - first) }
test('instrument: notes start in tune, voices add up, release frees them, bend and parameters reach every voice', () => {
  const p = new Patch('reed'); p.set('cutoff', 300); for (const v of p.poly.voices) assert.equal(v.dsp.params.cutoff.max, 15000)
  assert.equal(M.peak(p.process([], 4800)[0]), 0); p.note(69, 100); let y = p.process([], 48000)[0].subarray(4800); assert.ok(Math.abs(hz(y) - 440) < 0.5, `${hz(y)}`)
  p.emit(p.midiparse, 5, [96]); y = p.process([], 48000)[0].subarray(4800); assert.ok(Math.abs(hz(y) - 440 * 2 ** (1 / 12)) < 0.6, `${hz(y)}`); p.emit(p.midiparse, 5, [64])
  for (const n of [40, 45, 50]) p.note(n, 100); assert.equal(p.poly.voices.filter(v => v.active).length, 4); p.note(55, 100); p.process([], 4800)                    // a fifth note steals
  for (const n of [69, 40, 45, 50, 55]) p.note(n, 0); y = p.process([], 48000 * 4)[0]; assert.ok(M.peak(y, y.length - 4800) < 1e-5); assert.equal(p.poly.voices.filter(v => v.active).length, 0)
})
test('MIDI effect: notes are mirrored, releases match even after the centre moves, delay and clock work', () => {
  const p = new Patch('mirror'), out = () => p.midi.splice(0).map(m => [Math.round(m.time), ...m.data]), t = p.clock.now
  p.note(64, 90); p.set('centre', 50); p.note(64, 0); p.clock.advance(1); assert.deepEqual(out(), [[t, 64, 90], [t, 56, 90], [t, 64, 0], [t, 56, 0]])
  p.set('delay', 100); const u = Math.round(p.clock.now); p.note(60, 80); p.clock.advance(200); assert.deepEqual(out(), [[u, 60, 80], [u + 100, 40, 80]])
  p.play(0, 1, 0.25); assert.equal(p.hero.g.V.beat[0], 0.75); assert.match(p.hero.paint(), /Mirror/)
})
test('MIDI effect: a pitch that two keys share sounds until the last of them is up, and is struck again by each', () => {
  const p = new Patch('mirror'), out = () => { p.clock.advance(1); return p.midi.splice(0).map(m => m.data.slice(0, 2)) }; p.set('centre', 62)
  p.note(60, 90); assert.deepEqual(out(), [[60, 90], [64, 90]]); p.note(64, 70); assert.deepEqual(out(), [[64, 0], [64, 70], [60, 0], [60, 70]])
  p.note(60, 0); assert.deepEqual(out(), []); p.note(64, 0); assert.deepEqual(out(), [[64, 0], [60, 0]])
})
test('js engine: the frozen script answers in time', () => { const p = new Patch('late'); p.set('amount', 50); assert.equal(p.apply([{ pitch: 60, start_time: 0, duration: 1, velocity: 100 }])[0].velocity, 50) })
