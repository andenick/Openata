// Render the codebox from the actual frozen device in the offline GenExpr model.
// Optional native comparison: cargo run --locked --offline -p openata-stack
// --example stack_reference -- NEW_FOLDER, then set FX_STACK_REFERENCE=NEW_FOLDER.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { test } from 'node:test'
import { boxes, ROOT, unpack } from '../../js_harness/amxd.mjs'
import { compile } from '../../genexpr/genexpr.mjs'
import { db, finite, impulse, maxStep, noise, peak, seam, silence } from '../../genexpr/measure.mjs'

const folder = process.env.FX_STACK_OUT ?? join(ROOT, '../../Outputs/Openata Extras/FX Stack')
const { doc } = unpack(readFileSync(join(folder, 'Openata FX Stack.amxd')))
const gen = boxes(doc.patcher).find(b => b.varname === 'dsp')
const code = boxes(gen.patcher).find(b => b.maxclass === 'codebox').code
const catalogue = JSON.parse(readFileSync(join(ROOT, '../stack/catalogue.json')))
const letters = [...'abcdef']
const settings = fn => Object.assign({}, ...letters.map(fn))
const silent = settings(k => ({ [k + '_on']: 0 }))
const make = (params = {}, sr = 48000) => compile(code, { sr, params })
const one = (kind, x, y, extra, sr) => make({
  ...silent, a_on: 1, a_mix: 1, a_effect: kind, a_x: x, a_y: y, ...extra,
}, sr)
const sound = ({ controls: { mix, ...fields } }) => ({ ...fields, stack_mix: mix })
const constant = (n, v) => silence(n).fill(v)
const di = (n, a = 0.5, b = 0) => [impulse(n, a), impulse(n, b)]
const pair = (n, a = 0.25, b = -0.25) => [constant(n, a), constant(n, b)]
const close = (a, b, tol = 1e-10, label = '') => {
  assert.ok(Math.abs(a - b) <= tol, label + ' expected ' + b + ', got ' + a)
}
const diff = (a, b) => {
  let d = 0
  for (let i = 0; i < a.length; i++) d = Math.max(d, Math.abs(a[i] - b[i]))
  return d
}

test('strict compiled stereo DSP has six peak outlets, native defaults and the complete control set', () => {
  const dsp = make()
  assert.equal(dsp.inputs, 3)
  assert.equal(dsp.outputs, 8)
  assert.deepEqual(dsp.warnings, [])
  const defaults = sound(catalogue.presets.find(p => p.name === 'Studio path'))
  assert.equal(Object.keys(defaults).length, 33)
  for (const [k, v] of Object.entries(defaults)) close(dsp.params[k].default, v, 1e-7, k)
  const timing = ['tempo', 'live_num', 'live_den', 'live_playing', 'live_beat', 'follow_live', 'manual_bpm', 'manual_num', 'manual_den']
  assert.deepEqual(Object.keys(dsp.params).sort(), [...Object.keys(defaults), ...timing].sort())
})

test('blank, dry and zero Wet are transparent including hot stereo, Output uses dB, excess wet peaks have a soft knee', () => {
  const input = [noise(4096, { amp: 1.3 }), noise(4096, { amp: 1.2, seed: 5 })]
  for (const p of [silent, { stack_mix: 0 }, settings(k => ({ [k + '_mix']: 0 }))]) {
    assert.deepEqual(make(p).process(input).slice(0, 2), input)
  }
  const trimmed = make({ ...silent, output: -6 }).process(input)
  close(trimmed[0][3], input[0][3] * 10 ** (-6 / 20))
  const widened = one(6, 1, 0.5).process(pair(1, 0.9, -0.9))
  close(widened[0][0], 1 + 0.2 * Math.tanh(4))
  close(widened[1][0], -widened[0][0])
  close(widened[2][0], 1.8)
  for (const meter of widened.slice(3)) assert.equal(peak(meter), 0)
})

test('all 720 routes sound in lexicographic order, retaining distinct letter controls', () => {
  // Noncommuting width/balance matrices distinguish the permutations at the outputs.
  const widths = [0.31, 0.68, 0.97, 0.43, 0.77, 0.26]
  const pans = [0.23, 0.57, 0.64, 0.34, 0.79, 0.48]
  const dsp = make(settings((k, i) => ({
    [k + '_effect']: 6, [k + '_x']: widths[i], [k + '_y']: pans[i], [k + '_mix']: 1,
  })))
  function *permutations(xs) {
    if (xs.length === 0) yield []
    for (const x of xs) for (const p of permutations(xs.filter(i => i !== x))) yield [x, ...p]
  }
  const seen = new Set()
  const src = pair(544, 0.375, -0.25)
  let id = 0
  for (const route of permutations([0, 1, 2, 3, 4, 5])) {
    let l = src[0][0], r = src[1][0]
    for (const i of route) {
      const side = (l - r) * widths[i], mid = (l + r) / 2
      l = (mid + side) * Math.min(1, 2 - 2 * pans[i])
      r = (mid - side) * Math.min(1, 2 * pans[i])
    }
    dsp.set('order', id)
    const [a, b] = dsp.process(src)
    close(a.at(-1), l, 1e-10, 'left order ' + id)
    close(b.at(-1), r, 1e-10, 'right order ' + id)
    seen.add(l.toFixed(10) + '/' + r.toFixed(10))
    id++
  }
  assert.equal(id, 720)
  assert.equal(seen.size, 720)
})

test('each of the nine effects responds to both controls and each letter to its own Wet', () => {
  const input = [noise(12000, { amp: 0.6 }), noise(12000, { amp: 0.5, seed: 99 })]
  catalogue.effects.forEach((name, kind) => {
    const render = (x, y) => one(kind, x, y, { tempo: 480 }).process(input)[0]
    const normal = render(0.2, 0.23)
    assert.ok(diff(normal, input[0]) > 1e-4, name)
    assert.ok(diff(normal, render(0.65, 0.23)) > 1e-4, name + ' X')
    assert.ok(diff(normal, render(0.2, 0.8)) > 1e-4, name + ' Y')
  })
  const reference = make().process(input)[0]
  for (const k of letters) {
    const dry = make({ [k + '_mix']: 0 }).process(input)[0]
    const bypass = make({ [k + '_on']: 0 }).process(input)[0]
    assert.equal(diff(dry, bypass), 0, k)
    assert.ok(diff(reference, dry) > 1e-5, k)
  }
})

test('linked compressor, signed bit reduction and sample hold agree on both channels', () => {
  const [l, r] = one(7, 1, 1).process(pair(4800, -0.5, 0.05))
  const gain = (10 ** (-42 / 20) / 0.5) ** (11 / 12)
  close(l.at(-1), -0.5 * gain, 1e-9)
  close(r.at(-1), 0.05 * gain, 1e-9)
  const crushed = one(8, 1, 1).process(di(40, 0.1875, -0.0625))
  assert.deepEqual(crushed[0].slice(0, 32), constant(32, 0.25))
  assert.deepEqual(crushed[1].slice(0, 32), constant(32, -0.125))
  assert.equal(peak(crushed[0], 32), 0)
})

test('two reordered echoes retain their own histories, peaks and serial inputs', () => {
  const dsp = one(3, 0.5, 0, { a_mix: 0.5, b_on: 1, b_effect: 3, b_x: 0, b_y: 0, b_mix: 0.5 })
  const first = dsp.process(di(3000))
  close(first[0][0], 0.125)
  close(first[2][0], 0.25)
  close(first[3][0], 0.125)
  dsp.set('order', 120)
  const [l, r, meterA, meterB] = dsp.process([], 28000)
  close(l[6000 - 3000], 0.0625)
  close(l[24000 - 3000], 0.25)
  close(l[30000 - 3000], 0.0625)
  close(meterA[24000 - 3000], 0.25)
  assert.ok(meterB[24000 - 3000] < 0.005)
  assert.equal(peak(r), 0)
})

test('Wet zero keeps the hidden echo, bypass and replacement erase it without erasing a neighbour', () => {
  const hidden = one(3, 0.5, 0, { a_mix: 0 })
  hidden.process(di(2000))
  hidden.set('a_mix', 1)
  close(hidden.process([], 22001)[0][22000], 0.5)
  for (const [id, value, restore] of [['a_on', 0, 1], ['a_effect', 4, 3]]) {
    const d = one(3, 0.5, 0, { a_mix: 0.5, b_on: 1, b_effect: 3, b_x: 0, b_y: 0, b_mix: 0.5 })
    d.process(di(1000))
    d.set(id, value)
    d.process([], 1024)
    d.set(id, restore)
    const [l, r] = d.process([], 30000)
    close(l[6000 - 2024], 0.125)
    assert.equal(peak(l, 5000), 0, id)
    assert.equal(peak(r), 0, id)
  }
})

test('all six Echo slots delay in series and stereo feedback crosses on the second repeat', () => {
  const echo = make(settings(k => ({
    [k + '_effect']: 3, [k + '_x']: 0, [k + '_y']: 0, [k + '_mix']: 1,
  })))
  const [l, r] = echo.process(di(36001, 0.5, -0.25))
  assert.equal(peak(l, 0, 36000), 0)
  assert.equal(peak(r, 0, 36000), 0)
  close(l[36000], 0.5)
  close(r[36000], -0.25)
  const [a, b] = one(3, 0, 1).process(di(18001))
  close(a[6000], 0.5)
  close(b[6000], 0)
  close(a[12000], 0)
  close(b[12000], 0.35)
  close(a[18000], 0.245)
})

test('fractional delay interpolation works at startup and across the ring boundary', () => {
  const d = one(3, 0, 0, {}, 44100)
  const edge = 4 * 44100 + 1
  const data = di(edge + 5514)
  data[0][edge] = -0.25
  const [l, r] = d.process(data)
  close(l[5512], 0.25)
  close(l[5513], 0.25)
  close(l[edge + 5512], -0.125)
  close(l[edge + 5513], -0.125)
  assert.equal(peak(r), 0)
})

test('Room has four original arrivals and cannot expose old Echo samples on replacement', () => {
  const [l, r] = one(4, 0.5, 0).process(di(2500, 0.5, -0.25))
  assert.equal(peak(l, 0, 1426), 0)
  assert.equal(peak(r, 0, 1781), 0)
  for (const i of [1426, 1973]) close(l[i], 0.2)
  for (const i of [1781, 2270]) close(r[i], -0.1)
  const d = one(3, 0, 0)
  d.process(pair(8000))
  d.set('a_effect', 4)
  const res = d.process([], 6000)
  for (const s of res.slice(0, 2)) assert.equal(peak(s, 256), 0)
})

test('Echo follows odd host or local bars with a hard four-second maximum', () => {
  for (const [config, n] of [
    [{ tempo: 90, live_num: 3, live_den: 4 }, 96000],
    [{ tempo: 120, live_num: 7, live_den: 8 }, 84000],
    [{ tempo: 120, live_num: 1, live_den: 64 }, 3000],
    [{ follow_live: 0, manual_bpm: 90, manual_num: 4, manual_den: 4, tempo: 140, live_num: 7, live_den: 8 }, 128000],
    [{ follow_live: 0, manual_bpm: 120, manual_num: 7, manual_den: 8, tempo: 90, live_num: 3 }, 84000],
    [{ tempo: 20, live_num: 7, live_den: 8 }, 192000],
  ]) {
    const [l] = one(3, 1, 0, config).process(di(n + 1))
    assert.equal(peak(l, 0, n), 0)
    close(l[n], 0.5)
  }
})

test('tempo changes crossfade stationary Echo taps over 15 ms', () => {
  const src = silence(16384)
  src.fill(0.125, 4384, 5105)
  src.fill(0.5, 10384, 11105)
  const d = one(3, 0, 0)
  d.process([src])
  d.set('tempo', 60)
  const [l] = d.process([], 721)
  for (let i = 0; i <= 720; i++) close(l[i], 0.5 + (0.125 - 0.5) * i / 720)
})

test('Pulse seeks, loops and resumes with the host, free-runs while stopped and honours local 7/8', () => {
  const d = one(5, 1, 1, { live_num: 3, live_playing: 1, live_beat: 1.5 })
  const block = (n, at) => d.process([...pair(n), Float64Array.from({ length: n }, (_, i) => (at + i / 24000) % 1)])[0]
  assert.ok(block(600, 1.5).at(-1) < 0.001)
  d.set('live_beat', 0)
  assert.ok(block(600, 0).at(-1) > 0.249)
  d.set('live_beat', 4.5)
  assert.ok(block(600, 4.5).at(-1) < 0.001)
  d.set('live_playing', 0)
  assert.ok(block(35400, 0).at(-1) > 0.249)
  d.set('live_playing', 1)
  assert.ok(block(600, 4.5).at(-1) < 0.001)
  const local = one(5, 1, 1, {
    follow_live: 0, manual_num: 7, manual_den: 8, manual_bpm: 120,
    tempo: 160, live_playing: 1, live_beat: 4.5,
  })
  const [y] = local.process(pair(84001))
  assert.ok(y[42000] < 1e-5 && y[84000] > 0.2499)
})

test('a short backward seek reanchors Pulse even without the plugphasor signal', () => {
  const d = one(5, 0, 1, { live_playing: 1, live_beat: 0.1 })
  assert.ok(d.process(pair(480))[0].at(-1) < 0.004)
  d.set('live_beat', 0)
  assert.ok(d.process(pair(480))[0].at(-1) > 0.23)
})

test('preset changes during playback leave the instance clock in place and restore a clean bypass', () => {
  const d = make({ follow_live: 0, manual_bpm: 240, manual_num: 3, manual_den: 8 })
  const src = [noise(4096, { amp: 0.21 }), noise(4096, { amp: 0.25, seed: 8 })]
  for (const preset of catalogue.presets) {
    for (const [key, value] of Object.entries(sound(preset))) d.set(key, value)
    const out = d.process(src)
    assert.ok(finite(...out), preset.name)
    assert.ok(peak(out[0]) <= 1.2 && peak(out[1]) <= 1.2)
  }
  for (const [key, value] of Object.entries(sound(catalogue.presets.find(p => p.name === 'Blank canvas')))) d.set(key, value)
  d.process([], 8192)
  assert.deepEqual(d.process(src).slice(0, 2), src)
  for (const [key, value] of Object.entries({ a_on: 1, a_effect: 3, a_x: 1, a_y: 0, a_mix: 1 })) d.set(key, value)
  d.process([], 8192)
  const [left] = d.process(di(18001))
  assert.equal(peak(left, 0, 18000), 0)
  close(left[18000], 0.5)
})

test('5 ms topology fades and rapid superseding edits keep an unbroken stereo signal', () => {
  const d = one(6, 0, 0.5)
  d.process(pair(64))
  d.set('a_on', 0)
  const [dry] = d.process(pair(544))
  for (let i = 0; i < dry.length; i++) close(dry[i], Math.min((i + 1) / 240, 1) * 0.25)
  d.set('a_on', 1)
  let last = d.process(pair(544))[0]
  assert.equal(last.at(-1), 0)
  assert.ok(maxStep(last) < 0.0011)
  for (const [key, value, n] of [
    ['a_effect', 7, 83], ['a_effect', 3, 37], ['order', 235, 97],
    ['a_on', 0, 403], ['order', 719, 41], ['a_effect', 0, 83], ['a_on', 1, 1000],
  ]) {
    d.set(key, value)
    const next = d.process(pair(n))[0]
    assert.ok(seam(last, next) < 0.005, key)
    last = next
  }
  assert.ok(last.at(-1) > 0.2)
})

test('six repeated effects remain finite at 44.1, 48, 96 and 192 kHz, including replacement and invalid samples', () => {
  for (const sr of [44100, 48000, 96000, 192000]) {
    const d = make({ tempo: 999, ...settings(k => ({
      [k + '_mix']: 1, [k + '_x']: 1, [k + '_y']: 1,
    })) }, sr)
    const n = Math.ceil(sr * 0.22)
    const src = [noise(n, { amp: 0.33 }), noise(n, { amp: 0.41, seed: 37 })]
    src[0][131] = NaN
    src[1][375] = Infinity
    for (const [kind, name] of catalogue.effects.entries()) {
      for (const k of letters) {
        d.set(k + '_effect', kind)
        d.set(k + '_x', kind === 3 ? 0 : 1)
      }
      d.process([], Math.ceil(0.15 * sr))
      const out = d.process(src)
      assert.ok(finite(...out), name + ' at ' + sr)
      assert.ok(peak(out[0]) <= 1.2 && peak(out[1]) <= 1.2, name)
      assert.ok(Math.max(peak(out[0]), peak(out[1])) > 1e-9, name + ' silent at ' + sr)
    }
  }
})

test('block splits preserve samples, fixed-letter meters and pending clock changes', () => {
  const src = [noise(28672, { amp: 0.3 }), noise(28672, { amp: 0.1, seed: 5 })]
  const render = n => {
    const d = make()
    const out = Array.from({ length: 8 }, () => silence(src[0].length))
    for (let i = 0; i < src[0].length;) {
      if (i === 10111) {
        d.set('tempo', 173)
        d.set('order', 120)
        d.set('f_mix', 0.1)
      }
      const end = Math.min(i + n, i < 10111 ? 10111 : src[0].length)
      d.process(src.map(x => x.subarray(i, end))).forEach((x, c) => out[c].set(x, i))
      i = end
    }
    return out
  }
  const reference = render(1024)
  for (const size of [64, 127, 256]) assert.deepEqual(render(size), reference)
})

const referenceDir = process.env.FX_STACK_REFERENCE
if (referenceDir) {
  function readStereo(name) {
    const bytes = readFileSync(join(referenceDir, name + '.f32'))
    assert.equal(bytes.length, 48000 * 2 * 4)
    return [0, 1].map(c => Float64Array.from({ length: 48000 }, (_, i) => bytes.readFloatLE(i * 8 + 4 * c)))
  }

  for (const [i, preset] of catalogue.presets.entries()) {
    test('native impulse and stereo sweep reference match ' + preset.name, () => {
      const p = sound(preset)
      const chorus = letters.some(k => p[k + '_on'] && p[k + '_effect'] === 2)
      for (const prefix of ['', 'tone-']) {
        const input = prefix ? readStereo('source') : di(48000, 0.5, -0.25)
        const reference = readStereo(prefix + i)
        const output = make(p).process(input)
        let worst = 0, error = 0, signal = 0
        for (let c = 0; c < 2; c++) {
          for (let j = 0; j < 48000; j++) {
            const e = output[c][j] - reference[c][j]
            worst = Math.max(worst, Math.abs(e))
            error += e * e
            signal += reference[c][j] ** 2
          }
        }
        assert.ok(signal > 0 && Number.isFinite(error))
        const relative = db(Math.sqrt(error / signal))
        // A 32-bit native chorus phase and a 64-bit Gen phase accumulate
        // slightly different fractional delay positions over one second.
        const limit = chorus ? (prefix ? 0.0035 : 1e-5) : 1e-6
        const maximumDb = chorus ? (prefix ? -59 : -80) : -120
        console.log(preset.name, prefix ? 'sweep' : 'impulse', 'peak error', worst.toExponential(3), 'relative RMS', relative.toFixed(2), 'dB')
        assert.ok(worst < limit && relative < maximumDb)
      }
    })
  }
}
