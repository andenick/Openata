// GenExpr: parser, strict checker and compiler to JavaScript, so DSP can be measured without Max.
// Written from the behaviour table in Inputs/research/05_max_for_live.md (9.1 to 9.4), not from Cycling '74 code.
// It is a model. Only a capture from real gen~ can confirm it.

export class GenError extends Error {
  constructor(msg, pos, src) {
    const line = src ? src.slice(0, pos).split('\n').length : 0
    super(line ? `line ${line}: ${msg}` : msg); this.line = line
  }
}

// ---------------------------------------------------------------- tokens
const TOKEN = /(\s+|\/\/[^\n]*|\/\*[\s\S]*?\*\/)|(\d+\.?\d*(?:[eE][-+]?\d+)?|\.\d+(?:[eE][-+]?\d+)?)|([A-Za-z_]\w*)|("[^"]*")|(<<|>>|<=|>=|==|!=|&&|\|\||\^\^|\+=|-=|\*=|\/=|%=|\+\+|--|[-+*/%<>=!~?:;,.(){}&|^])/y

function tokenize(src) {
  const out = []
  for (let i = 0; i < src.length;) {
    TOKEN.lastIndex = i
    const m = TOKEN.exec(src)
    if (!m) throw new GenError(`unexpected character ${JSON.stringify(src[i])}`, i, src)
    if (!m[1]) out.push({ t: m[2] ? 'num' : m[3] ? 'id' : m[4] ? 'str' : 'op', v: m[4] ? m[4].slice(1, -1) : m[0], pos: i })
    i = TOKEN.lastIndex
  }
  out.push({ t: 'end', v: '<end>', pos: src.length })
  return out
}

// ---------------------------------------------------------------- parser
const DECL = new Set(['Param', 'History', 'Delay', 'Data', 'Buffer'])
const BINARY = [['||'], ['&&'], ['^^'], ['|'], ['^'], ['&'], ['==', '!='], ['<', '<=', '>', '>='], ['<<', '>>'], ['+', '-'], ['*', '/', '%']]

/** Parse GenExpr to { funcs, decls, body }. `order` records mixing errors for the strict checker. */
export function parse(src) {
  src = src.replace(/\r\n?/g, '\n')
  const T = tokenize(src); let p = 0
  const is = v => T[p].v === v && T[p].t !== 'str'
  const fail = m => { throw new GenError(m, T[p].pos, src) }
  const eat = v => is(v) ? T[p++] : fail(`expected "${v}" but found "${T[p].v}"`)
  const tryEat = v => is(v) && T[p++]
  const ident = () => T[p].t === 'id' ? T[p++].v : fail(`expected a name but found "${T[p].v}"`)
  const node = (k, o) => ({ k, pos: T[Math.min(p, T.length - 1)].pos, ...o })

  function args() {
    const pos = [], named = {}
    eat('(')
    while (!is(')')) {
      if (T[p].t === 'id' && T[p + 1].v === '=') { const n = ident(); eat('='); named[n] = expr() }
      else pos.push(expr())
      if (!tryEat(',')) break
    }
    eat(')')
    return { args: pos, named }
  }
  function primary() {
    const t = T[p]
    if (t.t === 'num') { p++; return { k: 'num', v: Number(t.v), pos: t.pos } }
    if (t.t === 'str') { p++; return { k: 'str', v: t.v, pos: t.pos } }
    if (tryEat('(')) { const e = expr(); eat(')'); return e }
    if (t.t === 'id') {
      p++
      if (is('.')) { p++; const method = ident(); return { k: 'method', obj: t.v, method, pos: t.pos, ...args() } }
      if (is('(')) return { k: 'call', name: t.v, pos: t.pos, ...args() }
      return { k: 'id', name: t.v, pos: t.pos }
    }
    fail(`unexpected "${t.v}"`)
  }
  function unary() {
    const pos = T[p].pos
    for (const op of ['-', '!', '~', '+']) if (tryEat(op)) return { k: 'un', op, a: unary(), pos }
    return primary()
  }
  function binary(level) {
    if (level === BINARY.length) return unary()
    let a = binary(level + 1)
    while (T[p].t === 'op' && BINARY[level].includes(T[p].v)) { const o = T[p++]; a = { k: 'bin', op: o.v, a, b: binary(level + 1), pos: o.pos } }
    return a
  }
  function expr() {
    const c = binary(0)
    if (!is('?')) return c
    const pos = T[p++].pos, a = expr(); eat(':')
    return { k: 'cond', c, a, b: expr(), pos }
  }
  const list = f => { const r = [f()]; while (tryEat(',')) r.push(f()); return r }

  function assignment() {                       // no trailing semicolon
    const pos = T[p].pos
    if (T[p].t === 'id' && (T[p + 1].v === '(' || T[p + 1].v === '.')) return { k: 'expr', e: primary(), pos }
    const names = list(ident), op = T[p].v
    if (op === '++' || op === '--') { p++; return { k: 'assign', names, op: op[0] + '=', values: [{ k: 'num', v: 1, pos }], pos } }
    if (!['=', '+=', '-=', '*=', '/=', '%='].includes(op)) fail(`expected an assignment but found "${op}"`)
    p++
    return { k: 'assign', names, op, values: list(expr), pos }
  }
  function block(allowBare = true) {
    if (!is('{')) { if (!allowBare) eat('{'); const s = statement(); return { k: 'block', bare: true, body: s ? [s] : [] } }
    eat('{'); const body = []
    while (!is('}')) { if (T[p].t === 'end') fail('missing "}"'); const s = statement(); if (s) body.push(...[].concat(s)) }
    eat('}')
    return { k: 'block', body }
  }
  const end = () => { if (!tryEat(';') && T[p].t !== 'end' && !is('}')) eat(';') }
  function decl() {
    const kind = ident(), pos = T[p].pos
    const items = list(() => { const at = T[p].pos, name = ident(); return { k: 'decl', kind, name, pos: at, ...(is('(') ? args() : { args: [], named: {} }) } })
    end()
    return items.map(d => ({ ...d, pos: d.pos ?? pos }))
  }
  function statement() {
    const pos = T[p].pos
    if (tryEat(';')) return null
    if (T[p].t === 'id' && DECL.has(T[p].v) && T[p + 1].t === 'id') return decl()
    if (is('if')) {
      p++; eat('('); const c = expr(); eat(')')
      const a = block(); let b = null
      if (tryEat('else')) b = is('if') ? { k: 'block', body: [statement()] } : block()
      return { k: 'if', c, a, b, pos }
    }
    if (is('while')) { p++; eat('('); const c = expr(); eat(')'); return { k: 'loop', c, body: block(), pos } }
    if (is('for')) {
      p++; eat('('); const init = is(';') ? null : assignment(); eat(';')
      const c = is(';') ? { k: 'num', v: 1, pos } : expr(); eat(';')
      const step = is(')') ? null : assignment(); eat(')')
      return { k: 'loop', init, c, step, body: block(), pos }
    }
    if (is('break') || is('continue')) { const v = T[p++].v; end(); return { k: v, pos } }
    if (is('return')) { p++; const values = is(';') || is('}') ? [] : list(expr); end(); return { k: 'return', values, pos } }
    const s = assignment(); end(); return s
  }
  function isFunction() {                        // name ( ... ) {
    if (T[p].t !== 'id' || T[p + 1].v !== '(' || ['if', 'while', 'for'].includes(T[p].v)) return false
    let d = 0, q = p + 1
    for (; T[q].t !== 'end'; q++) { if (T[q].v === '(') d++; if (T[q].v === ')' && --d === 0) break }
    return T[q + 1]?.v === '{'
  }
  const funcs = [], decls = [], body = [], order = []
  while (T[p].t !== 'end') {
    const pos = T[p].pos
    if (T[p].v === 'require' && T[p + 1].v === '(') fail('require() is not allowed: devices must be self-contained')
    if (isFunction()) {
      if (decls.length || body.length) order.push(['functions must come before declarations and statements', pos])
      const name = ident(); eat('('); const params = is(')') ? [] : list(ident); eat(')')
      const b = block().body
      funcs.push({ k: 'func', name, params, pos, decls: b.filter(s => s.k === 'decl'), body: b.filter(s => s.k !== 'decl') })
    } else for (const s of [].concat(statement() ?? [])) {
      if (s.k === 'decl') { if (body.length) order.push(['declarations must come before statements', s.pos]); decls.push(s) } else body.push(s)
    }
  }
  return { src, funcs, decls, body, order }
}

// ---------------------------------------------------------------- operators
// name: [min args, max args, stateful]. Anything not listed is an error, because gen~ fails silently in a device.
const f = Math
const pure = {
  abs: f.abs, sin: f.sin, cos: f.cos, tan: f.tan, asin: f.asin, acos: f.acos, atan: f.atan, atan2: f.atan2, sinh: f.sinh, cosh: f.cosh, tanh: f.tanh,
  exp: f.exp, exp2: x => 2 ** x, log: f.log, ln: f.log, log2: f.log2, log10: f.log10, sqrt: f.sqrt, hypot: (a, b) => f.sqrt(a * a + b * b),
  fastsin: f.sin, fastcos: f.cos, fasttan: f.tan, fastexp: f.exp,
  floor: f.floor, ceil: f.ceil, trunc: f.trunc, int: f.trunc, round: x => f.sign(x) * f.floor(f.abs(x) + 0.5), fract: x => x - f.trunc(x), sign: x => x > 0 ? 1 : x < 0 ? -1 : 0,
  min: (a, b) => a < b ? a : b, max: (a, b) => a > b ? a : b,
  pow: (a, b) => { const r = a ** b; return r !== r ? 0 : r }, fastpow: (a, b) => { const r = a ** b; return r !== r ? 0 : r },
  clip: (v, lo, hi) => f.min(f.max(v, lo), hi), clamp: (v, lo, hi) => f.min(f.max(v, lo), hi),
  wrap: (v, lo = 0, hi = 1) => { if (lo > hi) [lo, hi] = [hi, lo]; const r = hi - lo; if (r === 0) return lo; if (v >= lo && v < hi) return v; const w = v - r * f.floor((v - lo) / r); return w >= hi ? lo : w },
  fold: (v, lo = 0, hi = 1) => { if (lo > hi) [lo, hi] = [hi, lo]; const r = hi - lo; if (r === 0) return lo; let x = (v - lo) % (2 * r); if (x < 0) x += 2 * r; return lo + (x > r ? 2 * r - x : x) },
  mix: (x, y, a) => x + a * (y - x),
  scale: (v, il = 0, ih = 1, ol = 0, oh = 1, p = 1) => { const r = ih - il, t = r === 0 ? 0 : (v - il) / r; return ol + (oh - ol) * (p === 1 ? t : f.sign(t) * f.abs(t) ** p) },
  mtof: (m, t = 440) => t * f.exp(0.057762265046662105 * (m - 69)), ftom: (h, t = 440) => 69 + 17.31234049066756 * f.log(h / t),
  dbtoa: d => 10 ** (0.05 * d), atodb: a => a <= 0 ? -999 : 20 * f.log10(a),
  switch: (c, a, b = 0) => c ? a : b,
  isnan: x => +(x !== x), fixnan: x => x === x ? x : 0, fixdenorm: x => x,
  add: (a, b) => a + b, sub: (a, b) => a - b, mul: (a, b) => a * b, neg: a => -a,
  gtp: (a, b) => a > b ? a : 0, ltp: (a, b) => a < b ? a : 0, gtep: (a, b) => a >= b ? a : 0, ltep: (a, b) => a <= b ? a : 0,
}
const PURE_ARITY = { clip: [3, 3], clamp: [3, 3], wrap: [1, 3], fold: [1, 3], mix: [3, 3], scale: [1, 6], mtof: [1, 2], ftom: [1, 2], switch: [2, 3], min: [2, 2], max: [2, 2], pow: [2, 2], fastpow: [2, 2] }
const stateful = {
  phasor: [1, 2, R => { let p = 0, last = 0; return (hz, reset = 0) => { if (reset > 0 && last <= 0) p = 0; else p += hz / R.sr; last = reset; p -= f.floor(p); if (p >= 1) p = 0; return p } }],
  cycle: [1, 1, R => { let p = 0; return hz => { const y = f.cos(2 * f.PI * p); p += hz / R.sr; p -= f.floor(p); return y } }],
  noise: [0, 0, R => { let s = (R.seed = (R.seed * 1664525 + 1013904223) >>> 0) || 1; return () => { s ^= s << 13; s ^= s >>> 17; s ^= s << 5; return (s >>> 0) / 2147483648 - 1 } }],
  delta: [1, 1, () => { let l = 0; return x => { const d = x - l; l = x; return d } }],
  change: [1, 1, () => { let l = 0; return x => { const d = f.sign(x - l); l = x; return d } }],
  slide: [3, 3, () => { let y = 0; return (x, up, dn) => y += (x - y) / f.max(1, x > y ? up : dn) }],
  sah: [2, 3, () => { let y = 0, l = 0; return (x, t, thr = 0) => { if (l <= thr && t > thr) y = x; l = t; return y } }],
  dcblock: [1, 1, () => { let x1 = 0, y1 = 0; return x => { y1 = x - x1 + 0.9997 * y1; x1 = x; return y1 } }],
}
const special = { peek: [2, 3], poke: [3, 4], dim: [1, 1], channels: [1, 1], mstosamps: [1, 1], sampstoms: [1, 1] }
const NAMED = { peek: ['index', 'interp', 'boundmode'], poke: ['index', 'boundmode'], read: ['interp'] }
// "cubic" exists in gen~ but its formula is not confirmed, so it is refused.
const OPTION = { interp: ['none', 'linear', 'spline'], index: ['samples', 'phase'], boundmode: ['ignore', 'wrap', 'clip', 'clamp', 'mirror'] }
const CONST = { pi: f.PI, twopi: 2 * f.PI, halfpi: f.PI / 2, invpi: 1 / f.PI, e: f.E, degtorad: f.PI / 180, radtodeg: 180 / f.PI, sqrt2: f.SQRT2, sqrt1_2: f.SQRT1_2, ln2: f.LN2, ln10: f.LN10, log2e: f.LOG2E, log10e: f.LOG10E, phi: (1 + f.sqrt(5)) / 2 }
for (const k of Object.keys(CONST)) CONST[k.toUpperCase()] = CONST[k]
const ENV = new Set(['samplerate', 'SAMPLERATE', 'vectorsize', 'elapsed', 'mc_channel', 'mc_channelcount'])
const arityOf = n => pure[n] ? PURE_ARITY[n] ?? [pure[n].length, pure[n].length] : stateful[n] ?? special[n]
export const SUPPORTED = [...Object.keys(pure), ...Object.keys(stateful), ...Object.keys(special)].sort()
const PORT = /^(in|out)(\d+)$/
// Names of gen~ operators that this file does not run, and words of the language. As the name of a variable they may mean something else in Max than here, so
// they are refused. The list is put together from the gen~ operator reference as remembered, not read from Max. A name too many costs a rename, nothing else.
// "out" is allowed: a published device's codebox has a variable of that name.
const RESERVED = new Set(`absdiff accum acosh and asinh atanh bangbang bool buffer cartopol constant counter cubic cycle data declare degrees delay div else eq eqp expr f2i for
  function gate gen gt gte gteq history i2f if in interp latch lookup lt lte lteq mod modulo mulequals nearest neq neqp not or param phasewrap pass plusequals poltocar polysin
  radians rate rdiv receive return rmod rsub sample selector send setparam sinusoid smoothstep splat step subgraph swiz t60 t60time train triangle vec voice while wave xor`.split(/\s+/))
const taken = n => arityOf(n) || n in CONST || ENV.has(n) || PORT.test(n) || RESERVED.has(n)

// ---------------------------------------------------------------- strict checker
/** House rules. Returns { errors, warnings, inputs, outputs }. A device with errors does not build. */
export function check(ast) {
  const errors = [], warnings = [], err = (m, n) => errors.push(new GenError(m, n?.pos ?? 0, ast.src).message)
  ast.order.forEach(([m, pos]) => err(m, { pos }))
  const funcs = new Map(ast.funcs.map(x => [x.name, x]))
  if (funcs.size !== ast.funcs.length) err('a function is defined twice')
  for (const fn of ast.funcs) {
    if (arityOf(fn.name) || RESERVED.has(fn.name)) err(`function "${fn.name}" hides a gen operator`, fn)
    // An argument called e would be read as 2.718.
    for (const [i, n] of fn.params.entries()) { if (taken(n)) err(`argument "${n}" of ${fn.name} is a reserved name`, fn); if (fn.params.indexOf(n) !== i) err(`argument "${n}" of ${fn.name} is there twice`, fn) }
  }
  let inputs = 0, outputs = 0
  const uses = new Set(), usesState = fn => fn.state ??= (fn.state = false, fn.decls.length > 0 || some(fn.body, n => n.k === 'call' && (stateful[n.name] || (funcs.has(n.name) && funcs.get(n.name) !== fn && usesState(funcs.get(n.name))))))
  const constant = n => !some([n], x => x.k === 'method' || (x.k === 'call' && !pure[x.name] && x.name !== 'mstosamps') || (x.k === 'id' && !(x.name in CONST) && !/^samplerate$/i.test(x.name)))

  function scope(decls, body, params, where) {
    const kinds = new Map(); let assignedNames = new Set(params)
    for (const d of decls) {
      if (kinds.has(d.name) || assignedNames.has(d.name)) err(`"${d.name}" is declared twice`, d)
      if (taken(d.name)) err(`"${d.name}" is a reserved name`, d)
      if (d.kind === 'Param' && where) err('Param is only allowed at the top level', d)
      if (d.kind === 'Buffer') warnings.push(`Buffer "${d.name}" needs a buffer~ in the patch, which the builder does not make`)
      if (d.kind === 'Param' && (d.args.length !== 1 || Object.keys(d.named).some(k => !['min', 'max'].includes(k)))) err(`Param "${d.name}" must be written name(default, min=a, max=b)`, d)
      if ((d.kind === 'Delay' || d.kind === 'Data') && !d.args.length) err(`${d.kind} "${d.name}" needs a size`, d)
      if (d.kind !== 'Buffer') for (const a of [...d.args, ...Object.values(d.named)]) if (!constant(a)) err(`${d.kind} "${d.name}" needs constant arguments`, d)
      kinds.set(d.name, d.kind)
    }
    const read = (n, set) => {
      const port = PORT.exec(n.name)
      if (port?.[1] === 'in') { if (where) err(`${n.name} cannot be read inside a function`, n); inputs = f.max(inputs, +port[2]); return }
      if (n.name in CONST || ENV.has(n.name)) return
      const kind = kinds.get(n.name)
      if (kind === 'Param' || kind === 'History') { uses.add(n.name); return }
      if (kind) return err(`${kind} "${n.name}" is used as a value`, n)
      if (!set.has(n.name)) err(funcs.has(n.name) ? `function "${n.name}" is used as a value` : `"${n.name}" is read before it is assigned on every path`, n)
    }
    const object = (n, set, allowed) => {
      if (n?.k !== 'id' || !allowed.includes(kinds.get(n.name))) err(`first argument must be a ${allowed.join(' or ')}`, n); else uses.add(n.name)
    }
    function expr(n, set, cond, single = true) {
      if (n.k === 'num') return 1
      if (n.k === 'str') return err('a string is only allowed as a named option', n), 1
      if (n.k === 'id') return read(n, set), 1
      if (n.k === 'un') return expr(n.a, set, cond)
      if (n.k === 'bin') return expr(n.a, set, cond), expr(n.b, set, cond), 1
      if (n.k === 'cond') return expr(n.c, set, cond), expr(n.a, set, cond), expr(n.b, set, cond), 1
      const named = NAMED[n.k === 'method' ? n.method : n.name] ?? []
      for (const [k, v] of Object.entries(n.named)) if (!named.includes(k)) err(`unknown option "${k}"`, n); else if (!OPTION[k]?.includes(v.v)) err(`option ${k} must be one of ${OPTION[k]?.join(', ')}`, n)
      if (n.k === 'method') {
        if (kinds.get(n.obj) !== 'Delay' || !['read', 'write'].includes(n.method)) err(`"${n.obj}.${n.method}" is not a Delay read or write`, n)
        if (n.args.length !== 1) err(`${n.method} takes one value`, n)
        uses.add(n.obj); n.args.forEach(a => expr(a, set, cond)); return 1
      }
      const fn = funcs.get(n.name), ar = fn ? [fn.params.length, fn.params.length] : arityOf(n.name)
      if (!ar) return err(`unknown function "${n.name}"`, n), 1
      if (n.args.length < ar[0] || n.args.length > ar[1]) err(`"${n.name}" takes ${ar[0] === ar[1] ? ar[0] : ar.slice(0, 2).join(' to ')} arguments, got ${n.args.length}`, n)
      if (cond && (stateful[n.name] || (fn && usesState(fn)))) err(`"${n.name}" keeps state, so it must not be called inside if or a loop`, n)
      let args = n.args
      if (['peek', 'poke', 'dim', 'channels'].includes(n.name)) { object(args[0], set, ['Data', 'Buffer']); args = args.slice(1) }
      args.forEach(a => expr(a, set, cond))
      const count = fn ? fn.body.at(-1)?.k === 'return' ? fn.body.at(-1).values.length : 0 : 1
      if (single && count === 0) err(`"${n.name}" returns nothing`, n)
      return count
    }
    function run(list, set, cond, loop, top) {
      list.forEach((s, i) => {
        if (s.k === 'decl') return err('declarations must not be inside a block', s)
        if (s.k === 'expr') {
          const e = s.e
          if (!(e.k === 'method' && e.method === 'write') && !(e.k === 'call' && (e.name === 'poke' || funcs.has(e.name)))) err('this statement has no effect', s)
          return expr(e, set, cond, false)
        }
        if (s.k === 'assign') {
          if (s.op !== '=') s.names.forEach(name => read({ name, pos: s.pos }, set))
          const n = s.values.map((v, j) => expr(v, set, cond, s.values.length > 1 || s.names.length === 1))
          if (s.values.length > s.names.length) err('more values than names', s)
          if (s.values.length === 1 && s.names.length > n[0] && !(s.values[0].k === 'num')) err(`${s.names.length} names but ${n[0]} value(s): the rest are silently 0`, s)
          for (const name of s.names) {
            const port = PORT.exec(name), kind = kinds.get(name)
            if (port?.[1] === 'in') err(`cannot assign to ${name}`, s)
            else if (port) { if (where) err(`${name} cannot be set inside a function`, s); outputs = f.max(outputs, +port[2]) }
            else if (kind && kind !== 'History') err(`cannot assign to ${kind} "${name}"`, s)
            else if (taken(name) || funcs.has(name)) err(`"${name}" is a reserved or function name`, s)
            set.add(name)
          }
          return
        }
        if (s.k === 'if') {
          expr(s.c, set, cond)
          const a = new Set(set), b = new Set(set)
          if (s.a.bare || s.b?.bare) err('use braces after if and else', s)
          run(s.a.body, a, true, loop); if (s.b) run(s.b.body, b, true, loop)
          for (const n of a) if (b.has(n)) set.add(n)
          return
        }
        if (s.k === 'loop') {
          if (s.init) run([s.init], set, cond, loop)
          expr(s.c, set, true); if (s.body.bare) err('use braces after for and while', s)
          const inner = new Set(set); run(s.body.body, inner, true, true); if (s.step) run([s.step], inner, true, true)
          return
        }
        if (s.k === 'return') {
          if (!where) err('return outside a function', s)
          else if (!top || i !== list.length - 1) err('return must be the last statement of the function (gen~ is reported to drop early returns)', s)
          return s.values.forEach(v => expr(v, set, cond))
        }
        if (!loop) err(`${s.k} outside a loop`, s)
      })
    }
    run(body, new Set(params), false, false, true)
    for (const d of decls) if (!uses.has(d.name)) (d.kind === 'Param' ? errors : warnings).push(`${d.kind} "${d.name}" is never used`)
  }
  for (const fn of ast.funcs) {
    if (reaches(fn, fn.name, funcs)) err(`function "${fn.name}" calls itself`, fn)
    else scope(fn.decls, fn.body, fn.params, fn)
  }
  if (!errors.length) scope(ast.decls, ast.body, [], null)
  return { errors, warnings, inputs, outputs }
}
function children(n) {
  if (!n || typeof n !== 'object') return []
  if (Array.isArray(n)) return n
  return Object.entries(n).filter(([k, v]) => v && typeof v === 'object').map(([k, v]) => k === 'named' ? Object.values(v) : v)
}
function some(list, test) { return list.some(n => n && typeof n === 'object' && (n.k && test(n) || some(children(n), test))) }
function reaches(fn, target, funcs, seen = new Set()) {
  return some(fn.body, n => n.k === 'call' && (n.name === target || (funcs.has(n.name) && !seen.has(n.name) && (seen.add(n.name), reaches(funcs.get(n.name), target, funcs, seen)))))
}

// ---------------------------------------------------------------- runtime objects
class Delay {
  constructor(R, size) { this.max = f.max(1, f.ceil(size)); let n = 2; while (n < this.max + 8) n *= 2; this.b = new Float64Array(n); this.m = n - 1; this.w = 0; this.done = 0; R.delays.push(this) }
  write(x) { this.b[this.w] = x; this.done = 1; return x }
  at(i) { return this.b[(this.w - i) & this.m] }
  read(t, interp = 'linear') {
    const extra = interp === 'spline' ? 1 : 0
    const lo = (this.done ? 0 : 1) + extra; t = t !== t ? lo : t < lo ? lo : t > this.max ? this.max : t
    const i = f.floor(t), a = t - i
    if (interp === 'none') return this.at(i)
    if (!extra) return this.at(i) + a * (this.at(i + 1) - this.at(i))
    return spline(this.at(i - 1), this.at(i), this.at(i + 1), this.at(i + 2), a)
  }
  tick() { this.w = (this.w + 1) & this.m; this.done = 0; }
}
function spline(w, x, y, z, a) {                 // Catmull-Rom
  return x + 0.5 * a * (y - w + a * (2 * w - 5 * x + 4 * y - z + a * (3 * (x - y) + z - w)))
}
class Data {
  constructor(size, chans = 1, from) { this.n = f.max(1, f.floor(size)); this.c = f.max(1, f.floor(chans)); this.b = from ?? new Float64Array(this.n * this.c) }
  i(i, mode) { const n = this.n; if (i >= 0 && i < n) return i; if (mode === 'wrap') return ((i % n) + n) % n; if (mode === 'clip' || mode === 'clamp') return i < 0 ? 0 : n - 1; if (mode === 'mirror') return pure.fold(i, 0, n - 1); return -1 }
  at(i, c, mode) { const k = this.i(i, mode); return k < 0 || c < 0 || c >= this.c || c !== c ? 0 : this.b[k * this.c + c] }
  peek(x, c = 0, { index = 'samples', interp = 'none', boundmode = 'ignore' } = {}) {
    if (index === 'phase') x *= this.n; c = f.trunc(c)
    const i = f.floor(x), a = x - i
    if (interp === 'none') return this.at(f.trunc(x), c, boundmode)
    if (interp === 'linear') return this.at(i, c, boundmode) + a * (this.at(i + 1, c, boundmode) - this.at(i, c, boundmode))
    return spline(this.at(i - 1, c, boundmode), this.at(i, c, boundmode), this.at(i + 1, c, boundmode), this.at(i + 2, c, boundmode), a)
  }
  poke(v, x, c = 0, { index = 'samples', boundmode = 'ignore' } = {}) { if (index === 'phase') x *= this.n; const k = this.i(f.trunc(x), boundmode); c = f.trunc(c); if (k >= 0 && c >= 0 && c < this.c) this.b[k * this.c + c] = v }
}
const mod = (a, b) => { b = f.abs(b); return b < 1e-300 ? 0 : a % b }

// ---------------------------------------------------------------- compiler
// A poly~ patch compiles the same source for every voice. Share only the code that makes a voice.
const factories = new Map(), MAX_FACTORIES = 16
const ports = n => Array.from({ length: n }, (_, i) => i)
function factory(src, strict) {
  const hit = factories.get(src)
  if (hit) return hit
  const ast = parse(src), res = check(ast)
  if (strict && res.errors.length) throw new Error('GenExpr errors:\n  ' + res.errors.join('\n  '))
  const funcs = new Map(ast.funcs.map(x => [x.name, x])); let uid = 0
  const q = JSON.stringify

  function unit(decls, params, body, main) {     // one state-owning unit: the main body or one function
    const kinds = new Map(decls.map(d => [d.name, d.kind])), head = [], locals = new Set()
    const id = n => n in CONST ? String(CONST[n]) : /^samplerate$/i.test(n) ? 'R.sr' : n === 'elapsed' ? 'R.t' : n === 'vectorsize' ? '64' : n.startsWith('mc_channel') ? '1' : kinds.get(n) === 'Param' ? `P.${n}` : `$${n}`
    const opts = named => Object.keys(named).length ? `,{${Object.entries(named).map(([k, v]) => `${k}:${q(v.v)}`)}}` : ''
    const E = n => {
      switch (n.k) {
        case 'num': return `(${n.v})`
        case 'id': return id(n.name)
        case 'un': return n.op === '!' ? `(${E(n.a)}?0:1)` : `(${n.op}${E(n.a)})`
        case 'cond': return `R.sel(${E(n.c)},${E(n.a)},${E(n.b)})`
        case 'bin': {
          const a = E(n.a), b = E(n.b)
          if (n.op === '/') return `R.div(${a},${b})`
          if (n.op === '%') return `R.mod(${a},${b})`
          if (n.op === '&&') return `(((${a})!=0&(${b})!=0)|0)`
          if (n.op === '||') return `(((${a})!=0|(${b})!=0)|0)`
          if (n.op === '^^') return `(((${a})!=0)^((${b})!=0))`
          if (['<', '>', '<=', '>=', '==', '!='].includes(n.op)) return `(${a}${n.op}${b}?1:0)`
          return `(${a}${n.op}${b})`
        }
        case 'method': return `$${n.obj}.${n.method}(${E(n.args[0])}${n.named.interp ? ',' + q(n.named.interp.v) : ''})`
        case 'call': return call(n, true)
      }
    }
    function call(n, scalar) {
      const a = n.args.map(x => x.k === 'id' && ['Data', 'Buffer'].includes(kinds.get(x.name)) ? `$${x.name}` : E(x))
      if (n.name === 'peek' || n.name === 'poke') { const k = n.name === 'peek' ? 3 : 4; const o = opts(n.named); return `${a[0]}.${n.name}(${a.slice(1).concat(o ? Array(k - a.length).fill('0') : [])}${o})` }
      if (n.name === 'dim') return `${a[0]}.n`
      if (n.name === 'channels') return `${a[0]}.c`
      if (n.name === 'mstosamps') return `(${a[0]}*R.sr/1000)`
      if (n.name === 'sampstoms') return `(${a[0]}*1000/R.sr)`
      const s = `s${uid++}`, fn = funcs.get(n.name)
      if (fn) { head.push(`const ${s}=F.${n.name}();`); return `${s}(${a})${scalar && (fn.body.at(-1)?.values?.length ?? 0) > 1 ? '[0]' : ''}` }
      if (stateful[n.name]) { head.push(`const ${s}=S.${n.name}[2](R);`); return `${s}(${a})` }
      if (pure[n.name]) return `O.${n.name}(${a})`
      throw new Error(`unknown function "${n.name}"`)
    }
    const S = s => {
      switch (s.k) {
        case 'expr': return (s.e.k === 'call' ? call(s.e, false) : E(s.e)) + ';'
        case 'assign': {
          for (const n of s.names) if (!kinds.has(n) && !params.includes(n)) locals.add(n)
          if (s.names.length === 1) return `${id(s.names[0])}=${s.op === '=' ? E(s.values[0]) : E({ k: 'bin', op: s.op[0], a: { k: 'id', name: s.names[0] }, b: s.values[0] })};`
          const v = s.values, t = `t${uid++}`
          const fn = v.length === 1 && v[0].k === 'call' && funcs.get(v[0].name)
          const many = fn && fn.body.at(-1).values.length > 1
          return `{const ${t}=${many ? call(v[0], false) : `[${v.map(E)}]`};${s.names.map((n, i) => `${id(n)}=${t}[${i}]??0;`).join('')}}`
        }
        case 'if': return `if(${E(s.c)}){${s.a.body.map(S).join('')}}${s.b ? `else{${s.b.body.map(S).join('')}}` : ''}`
        case 'loop': { const g = `g${uid++}`; return `${s.init ? S(s.init) : ''}for(let ${g}=0;${g}<100000&&${E(s.c)};${g}++${s.step ? `,${S(s.step).replace(/;$/, '')}` : ''}){${s.body.body.map(S).join('')}}` }
        case 'return': return s.values.length > 1 ? `return[${s.values.map(E)}];` : `return ${s.values.length ? E(s.values[0]) : 0};`
        default: return s.k + ';'
      }
    }
    const code = body.map(S).join('\n')
    const state = decls.map(d => {
      const a = d.args.map(E), n = `$${d.name}`
      if (d.kind === 'History') return `let ${n}=${a[0] ?? 0};`
      if (d.kind === 'Delay') return `const ${n}=new R.Delay(R,${a[0] ?? 'R.sr'});`
      if (d.kind === 'Data') return `const ${n}=new R.Data(${a.length ? a : 1});`
      if (d.kind === 'Buffer') return `const ${n}=R.buffer(${q(d.name)});`
      return ''
    }).join('')
    const outs = [...locals]
    const zero = outs.length ? `let ${outs.map(n => `$${n}=0`)};` : ''
    return { state: state + head.join(''), zero, code }
  }

  // Defaults and limits can depend on the sample rate. Evaluate them when a voice is created.
  const defaults = [], num = n => n === undefined ? undefined : new Function('R', 'O', unit([], [], [{ k: 'return', values: [n] }]).code)
  for (const d of ast.decls.filter(d => d.kind === 'Param')) {
    defaults.push({ name: d.name, value: num(d.args[0]), min: num(d.named.min), max: num(d.named.max) })
  }
  const fsrc = ast.funcs.map(fn => { const u = unit(fn.decls, fn.params, fn.body); return `F.${fn.name}=()=>{${u.state}return(${fn.params.map(x => '$' + x)})=>{${u.zero}${u.code}}};` }).join('\n')
  const m = unit(ast.decls, [], ast.body, true), nin = res.inputs, nout = res.outputs
  const js = `"use strict";const F={};${fsrc}
${m.state}
return(I,N,X)=>{for(let i=0;i<N;i++){${ports(nin).map(k => `const $in${k + 1}=I[${k}]?I[${k}][i]:0;`).join('')}${m.zero}
${m.code}
${ports(nout).map(k => m.zero.includes(`$out${k + 1}=`) ? `X[${k}][i]=$out${k + 1};` : '').join('')}for(const d of R.delays)d.tick();R.t++}}`
  const result = { nin, nout, defaults, warnings: res.warnings, js, create: new Function('R', 'S', 'O', 'P', js) }
  // A permissive compile of invalid code must never let a later strict check pass.
  if (!res.errors.length) {
    if (factories.size >= MAX_FACTORIES) factories.delete(factories.keys().next().value)
    factories.set(src, result)
  }
  return result
}

/**
 * Compile GenExpr. Options: sr (48000), params {name: value}, seed, buffers {name: [channel arrays]}, strict (true).
 * Returns { inputs, outputs, params, set(name, value), process([in1, in2, ...], n) -> [out1, ...] }.
 * State carries over between process() calls, so automation is: set, process, set, process.
 */
export function compile(src, { sr = 48000, params = {}, seed = 1, buffers = {}, strict = true } = {}) {
  const { nin, nout, defaults, warnings, js, create } = factory(src, strict)
  const P = {}, spec = {}, constants = { sr, div: (a, b) => b === 0 ? 0 : a / b }
  for (const d of defaults) {
    spec[d.name] = { default: d.value?.(constants, pure) ?? 0, min: d.min?.(constants, pure) ?? -Infinity, max: d.max?.(constants, pure) ?? Infinity }
  }
  const R = { ...constants, seed, t: 0, delays: [], Delay, Data, mod, sel: (c, a, b) => c ? a : b,
    buffer: n => { const ch = buffers[n] ?? [new Float64Array(1)], N = ch[0].length, b = new Float64Array(N * ch.length); ch.forEach((x, c) => { for (let i = 0; i < N; i++) b[i * ch.length + c] = f.fround(x[i]) }); return new Data(N, ch.length, b) } }
  const set = (n, v) => { if (!spec[n]) throw new Error(`no Param "${n}"`); P[n] = f.min(f.max(v, spec[n].min), spec[n].max) }
  for (const n in spec) set(n, spec[n].default)
  for (const n in params) set(n, params[n])
  const run = create(R, stateful, pure, P)
  return {
    inputs: nin, outputs: nout, sr, params: spec, warnings: [...warnings], js, set,
    process(ins, n = ins[0]?.length ?? 0) { const X = ports(nout).map(() => new Float64Array(n)); run(ins, n, X); return X },
  }
}
