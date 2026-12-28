import { test } from 'node:test'
import assert from 'node:assert/strict'
import { parse, check, compile, SUPPORTED } from './genexpr.mjs'
import * as M from './measure.mjs'

const near = (a, b, tol = 1e-9, m = '') => assert.ok(Math.abs(a - b) <= tol, `${m} got ${a}, expected ${b}`)
const run = (src, ins = [], n = 1, opt) => compile(src, opt).process(ins, n)
const value = (e, ins = []) => run(`out1 = ${e};`, ins.map(x => [x]))[0][0]
const errors = src => check(parse(src)).errors.join(' | ')

test('operator precedence follows C', () => {
  near(value('1 + 2 * 3'), 7); near(value('(1 + 2) * 3'), 9); near(value('2 - 3 - 4'), -5); near(value('1 + 2 < 4 && 0 || 1'), 1)
  near(value('-2 * -3'), 6); near(value('!0 + 1'), 2); near(value('1 > 2 ? 5 : 1 < 2 ? 6 : 7'), 6); near(value('1. + .5 + 1e-1'), 1.6); near(value('8 >> 1 << 2'), 16)
})
test('gen arithmetic: safe division, modulo keeps the sign, safe pow', () => {
  near(value('1 / 0'), 0); near(value('in1 / in2', [3, 0]), 0); near(value('-5.5 % 2'), -1.5); near(value('5.5 % -2'), 1.5); near(value('5 % 0'), 0); near(value('pow(-1, 0.5)'), 0)
})
test('range operators', () => {
  near(value('wrap(1.25, 0, 1)'), 0.25); near(value('wrap(-0.25, 0, 1)'), 0.75); near(value('wrap(1, 0, 1)'), 0); near(value('wrap(3, 2, 2)'), 2)
  near(value('fold(1.25, 0, 1)'), 0.75); near(value('fold(-0.25, 0, 1)'), 0.25); near(value('clamp(5, 0, 2)'), 2)
  near(value('scale(0.5, 0, 1, 10, 20)'), 15); near(value('scale(0.5, 0, 1, 0, 1, 2)'), 0.25); near(value('mix(2, 4, 0.25)'), 2.5)
})
test('conversions', () => {
  near(value('mtof(69)'), 440); near(value('mtof(81)'), 880, 1e-6); near(value('ftom(mtof(33.3))'), 33.3, 1e-9); near(value('dbtoa(-20)'), 0.1); near(value('atodb(0.1)'), -20, 1e-9); near(value('atodb(0)'), -999)
  near(value('mstosamps(10)'), 480); near(value('sampstoms(480)'), 10); near(value('samplerate'), 48000)
})
test('History reads last sample, then the new value once assigned', () => {
  assert.deepEqual([...run('History h(5);\na = h;\nh = in1;\nout1 = a;\nout2 = h;', [[1, 2, 3]], 3)[0]], [5, 1, 2])
  assert.deepEqual([...run('History h(5);\na = h;\nh = in1;\nout1 = a;\nout2 = h;', [[1, 2, 3]], 3)[1]], [1, 2, 3])
})
test('one-pole low-pass equals its closed form', () => {
  const a = 0.1, y = run('History y(0);\ny = mix(y, in1, 0.1);\nout1 = y;', [new Float64Array(50).fill(1)], 50)[0]
  y.forEach((v, n) => near(v, 1 - (1 - a) ** (n + 1), 1e-12))
  const ir = run('History y(0);\ny = mix(y, in1, 0.1);\nout1 = y;', [M.impulse(4096)], 4096)[0]
  for (const hz of [100, 1000, 10000]) { const w = 2 * Math.PI * hz / 48000, H = a / Math.hypot(1 - (1 - a) * Math.cos(w), (1 - a) * Math.sin(w)); near(M.response(ir, [hz])[0], M.db(H), 1e-6) }
})
test('Delay: whole and fractional times, feedback, minimum of one sample before writing, clamp at the maximum', () => {
  const at = (y, i, v) => near(y[i], v, 1e-12, `sample ${i}`)
  let y = run('Delay d(100);\nd.write(in1);\nout1 = d.read(7);', [M.impulse(20)], 20)[0]; at(y, 7, 1); near(M.rms(y) ** 2 * 20, 1)
  y = run('Delay d(100);\nd.write(in1);\nout1 = d.read(7.25);', [M.impulse(20)], 20)[0]; at(y, 7, 0.75); at(y, 8, 0.25)
  y = run('Delay d(100);\nx = d.read(10);\nd.write(in1 + x * 0.5);\nout1 = x;', [M.impulse(45)], 45)[0]; at(y, 10, 1); at(y, 20, 0.5); at(y, 40, 0.125)
  y = run('Delay d(100);\nx = d.read(0);\nd.write(in1);\nout1 = x;', [M.impulse(5)], 5)[0]; at(y, 1, 1)
  y = run('Delay d(10);\nd.write(in1);\nout1 = d.read(500);', [M.impulse(20)], 20)[0]; at(y, 10, 1)
})
test('spline and linear delay reads are exact on a straight line', () => {
  const ramp = Float64Array.from({ length: 64 }, (_, i) => i)
  for (const k of ['spline', 'linear']) near(run(`Delay d(32);\nd.write(in1);\nout1 = d.read(5.3, interp="${k}");`, [ramp], 64)[0][60], 60 - 5.3, 1e-9, k)
})
test('phasor counts cycles and cycle is a cosine', () => {
  const p = run('out1 = phasor(480);', [], 1000)[0]; near(p[0], 0.01, 1e-12); near(p[99], 0, 1e-9); assert.ok(p.every(v => v >= 0 && v < 1))
  const c = run('out1 = cycle(1000);', [], 48000)[0]; near(M.tone(c, 1000).amp, 1, 1e-6); near(c[0], 1); near(M.thd(c, 1000), 0, 1e-6)
})
test('noise is uniform, repeatable, and two calls differ', () => {
  const [a, b] = run('out1 = noise();\nout2 = noise();', [], 20000); near(M.mean(a), 0, 0.02); near(M.rms(a), 1 / Math.sqrt(3), 0.01); assert.notDeepEqual(a, b)
  assert.deepEqual(a, run('out1 = noise();\nout2 = noise();', [], 20000)[0])
})
test('slide, sah, delta, change, dcblock', () => {
  const one = new Float64Array(10).fill(1)
  near(run('out1 = slide(in1, 4, 1);', [one], 10)[0][2], 1 - 0.75 ** 3)
  assert.deepEqual([...run('out1 = sah(in1, in2);', [[1, 2, 3, 4], [0, 1, 1, 0]], 4)[0]], [0, 2, 2, 2])
  assert.deepEqual([...run('out1 = delta(in1);\nout2 = change(in1);', [[1, 3, 2]], 3)[0]], [1, 2, -1])
  near(M.mean(run('out1 = dcblock(in1 + 0.5);', [M.sine(1000, 96000)], 96000)[0], 48000), 0, 1e-4)
})
test('Data, loops, functions with their own state, multiple returns', () => {
  near(run('Data t(8);\nfor (i = 0; i < 8; i += 1) { poke(t, i * i, i); }\ns = 0;\nfor (i = 0; i < dim(t); i += 1) { s += peek(t, i); }\nout1 = s;', [], 1)[0][0], 140)
  near(run('Data t(4);\npoke(t, 1, 1);\npoke(t, 3, 2);\nout1 = peek(t, 1.5, 0, interp="linear");\nout2 = peek(t, 9);\nout3 = peek(t, 5, boundmode="wrap");', [], 1)[2][0], 1)
  const src = 'count(x) {\n History n(0);\n n = n + x;\n return n;\n}\nsum(a, b) {\n s = a + b;\n d = a - b;\n return s, d;\n}\nout1 = count(1);\nout2 = count(10);\np, q = sum(5, 3);\nout3 = p * 100 + q;'
  assert.deepEqual(run(src, [], 3).map(x => x[2]), [3, 30, 802])
})
test('Buffer reads supplied samples as 32-bit', () => near(run('Buffer b("x");\nout1 = peek(b, 1, 1);', [], 1, { buffers: { b: [[0, 0], [0, 0.1]] } })[0][0], Math.fround(0.1)))
test('Param defaults, limits, and changes between blocks', () => {
  const d = compile('Param g(0.5, min=0, max=2);\nout1 = in1 * g;'); near(d.process([[1]])[0][0], 0.5); d.set('g', 9); near(d.process([[1]])[0][0], 2)
})
test('voices compiled from the same source have their own sample rate, parameters, buffers and state', () => {
  const src = `Param g(mstosamps(1), min=samplerate/2000, max=samplerate/500);
    History h(0); Delay d(2); Data t(1); Buffer b("x");
    out1 = g; out2 = h; out3 = d.read(1); out4 = peek(t, 0); out5 = peek(b, 0); out6 = elapsed; out7 = noise();
    h = in1; d.write(in1); poke(t, in1, 0); poke(b, in1, 0);`
  const a = compile(src, { sr: 48000, seed: 7, params: { g: 123 }, buffers: { b: [[3]] } })
  const b = compile(src, { sr: 96000, seed: 8, buffers: { b: [[4]] } })
  const sample = (voice, x) => voice.process([[x]]).map(y => y[0])
  const first = sample(a, 11), other = sample(b, 22)
  assert.deepEqual(first.slice(0, 6), [96, 0, 0, 0, 3, 0])
  assert.deepEqual(other.slice(0, 6), [96, 0, 0, 0, 4, 0])
  assert.notEqual(first[6], other[6])
  a.params.g.max = 24; a.warnings.length = 0; a.set('g', 0); b.set('g', 999)
  assert.deepEqual(sample(a, 33).slice(0, 6), [24, 11, 11, 11, 11, 1])
  assert.deepEqual(sample(b, 44).slice(0, 6), [192, 22, 22, 22, 22, 1])
  const c = compile(src, { seed: 7 })
  assert.deepEqual(c.params.g, { default: 48, min: 24, max: 96 })
  assert.deepEqual(c.warnings, b.warnings); assert.equal(c.warnings.length, 1)
  assert.deepEqual(sample(c, 55), [48, 0, 0, 0, 0, 0, first[6]])
})
test('permissive compilation never bypasses later strict checks', () => {
  const src = 'Param unused(2); out1 = 3;'
  near(run(src, [], 1, { strict: false })[0][0], 3)
  assert.throws(() => compile(src), /never used/)
  near(run(src, [], 1, { strict: false })[0][0], 3)
})
test('runaway loops stop', () => near(run('i = 0;\nwhile (1) { i += 1; }\nout1 = i;', [], 1)[0][0], 100000))
test('the checker refuses what gen~ would drop, misread or fail on silently', () => {
  const bad = {
    'out1 = foo(1);': 'unknown function', 'out1 = x;': 'before it is assigned', 'if (in1) { x = 1; }\nout1 = x;': 'before it is assigned', 'if (in1) { out1 = phasor(1); }': 'keeps state',
    'g(x) {\n if (x) { return 1; }\n return 2;\n}\nout1 = g(in1);': 'last statement', 'x = 1;\nParam p(1);\nout1 = x * p;': 'declarations must come before', 'out1 = 1;\nf(x) { return x; }': 'functions must come before',
    'Param p(1);\nout1 = in1;': 'never used', 'History h(in1);\nout1 = h;': 'constant', 'f(x) { return f(x); }\nout1 = f(1);': 'calls itself', 'a, b = in1 + 1;\nout1 = a + b;': 'silently 0', 'Param p(0, 1, 0.5);\nout1 = p;': 'must be written',
    'out1 = clamp(1, 2);': 'takes 3 arguments', 'Delay d(10);\nout1 = d;': 'used as a value', 'if (in1) out1 = 1;': 'use braces', 'Delay d(10);\nd.write(in1);\nout1 = d.read(5, interp="cubic");': 'must be one of', 'delta = 1;\nout1 = delta;': 'reserved', 'step = 1;\nout1 = step;': 'reserved', 'f(e) { return 2 * e; }\nout1 = f(1);': 'argument "e" of f', 'f(x, round) { return x * round; }\nout1 = f(1, 2);': 'argument "round"',
    'f(x, in1) { return x + in1; }\nout1 = f(1, 2);': 'argument "in1"', 'f(x, x) { return x; }\nout1 = f(1, 2);': 'there twice', 'rate(x) { return x; }\nout1 = rate(1);': 'hides a gen operator', 'History voice(0);\nout1 = voice;': 'reserved', 'Param p(1);\nf(x) { return x * p; }\nout1 = f(1) * p;': 'before it is assigned',
  }
  for (const [src, want] of Object.entries(bad)) assert.match(errors(src), new RegExp(want), src)
  assert.throws(() => parse('require("lib");'), /self-contained/); assert.throws(() => parse('out1 = 1 + ;'), /line 1/)
  assert.equal(errors('if (in1 > 0) { x = 1; } else { x = 2; }\nout1 = x;'), '')
})
test('every operator named as supported compiles and is finite', () => {
  for (const n of SUPPORTED) for (let k = 1; k <= 6; k++) {
    const src = ['peek', 'dim', 'channels'].includes(n) ? `Data t(4);\nout1 = ${n}(t${n === 'peek' ? ', 1' : ''});` : n === 'poke' ? 'Data t(4);\npoke(t, 1, 1);\nout1 = peek(t, 1);' : `out1 = ${n}(${Array(k - (n === 'noise' ? k : 0)).fill('0.5')});`
    if (!check(parse(src)).errors.length) { assert.ok(M.finite(run(src, [], 4)[0]), n); break }
    assert.ok(k < 6, `${n} never compiled: ${errors(src)}`)
  }
})
test('measurement helpers agree with theory', () => {
  near(M.tone(M.sine(1000, 48000, { amp: 0.25 }), 1000).amp, 0.25, 1e-9)
  near(M.sweep(() => compile('out1 = in1 * 0.5;'), [1000])[0], -6.0206, 1e-3)
  near(M.tail(run('Delay d(4800);\nx = d.read(480);\nd.write(in1 + x * 0.5);\nout1 = x;', [M.impulse(48000)], 48000)[0]), 0.1 + 0.01 / 48, 0.011)
  near(M.thd(M.sine(100, 48000).map(x => x + 0.1 * Math.sin(0)), 100), 0, 1e-9)
})
