// Runs one JavaScript object the way Max does, with the Max globals mocked. Mocked means: written from the documentation,
// not observed. Unknown globals throw, so a script that needs something we do not mock fails here instead of in Live.
import vm from 'node:vm'

export const dicts = new Map(); let next = 1
export class Dict {
  constructor(name) { this.name = name ?? `u${String(next++).padStart(9, '0')}`; if (!dicts.has(this.name)) dicts.set(this.name, {}) }
  get value() { return dicts.get(this.name) }
  parse(s) { dicts.set(this.name, JSON.parse(s)) }
  stringify() { return JSON.stringify(this.value) }
  get(k) { return k.split('::').reduce((o, x) => o?.[x], this.value) ?? null }
  set(k, v) { this.value[k] = v } replace(k, v) { this.value[k] = v }
  contains(k) { return this.get(k) === null ? 0 : 1 }
  getkeys() { const k = Object.keys(this.value); return k.length ? k : null }
  clear() { dicts.set(this.name, {}) } freepeer() {}
}
/** Virtual time shared by Task, qlim, delay, pipe and metro. A heap, ordered by time and then by who asked first. */
export class Clock {
  constructor() { this.now = 0; this.q = []; this.n = 0 }
  at(ms, f) {
    const e = { t: this.now + Math.max(0, ms), i: this.n++, f }, q = this.q; let k = q.push(e) - 1
    for (; k; ) { const up = k - 1 >> 1; if (before(q[up], e)) break; q[k] = q[up]; k = up } q[k] = e
    return e
  }
  next() {
    const q = this.q, top = q[0], e = q.pop(); if (!q.length) return top
    let k = 0; for (;;) { let c = 2 * k + 1; if (c >= q.length) break; if (c + 1 < q.length && before(q[c + 1], q[c])) c++; if (before(e, q[c])) break; q[k] = q[c]; k = c } q[k] = e
    return top
  }
  advance(ms) { const end = this.now + ms; while (this.q.length && this.q[0].t <= end) { const e = this.next(); this.now = e.t; if (!e.off) e.f() } this.now = end }
}
const before = (a, b) => a.t < b.t || (a.t === b.t && a.i < b.i)
/** Live's objects for LiveAPI: path -> properties. A change through set() reaches every observer, in every device that shares it. */
export class Live {
  constructor(objects = {}) { this.objects = objects; this.watchers = [] }
  set(path, k, v) { (this.objects[path] ??= {})[k] = v; for (const w of [...this.watchers]) if (w.path === path && w.p === k) w.tell() }
}
/** mgraphics that records drawing as SVG. */
export class Canvas {
  constructor(w, h) { this.size = [w, h]; this.svg = []; this.d = ''; this.c = '#000'; this.a = 1; this.lw = 1; this.fs = 10; this.p = [0, 0]; this.redraws = 0 }
  n(v) { if (!Number.isFinite(v)) throw new Error(`drawing with ${v}`); return +v.toFixed(2) }
  init() {} redraw() { this.redraws++ } select_font_face(f) { this.face = f } set_font_size(s) { this.fs = this.n(s) } set_line_cap(c) { this.cap = c } set_line_join() {} set_line_width(w) { this.lw = this.n(w) }
  set_source_rgba(r, g, b, a = 1) { if (Array.isArray(r)) [r, g, b, a = 1] = r; this.c = `rgb(${[r, g, b].map(v => Math.round(255 * this.n(v)))})`; this.a = this.n(a) }
  set_source_rgb(r, g, b) { this.set_source_rgba(r, g, b, 1) }
  new_path() { this.d = '' } move_to(x, y) { this.p = [x, y]; this.d += `M${this.n(x)} ${this.n(y)}` } line_to(x, y) { this.p = [x, y]; this.d += `${this.d ? 'L' : 'M'}${this.n(x)} ${this.n(y)}` } rel_line_to(x, y) { this.line_to(this.p[0] + x, this.p[1] + y) }
  curve_to(a, b, c, d, x, y) { this.p = [x, y]; this.d += `C${[a, b, c, d, x, y].map(v => this.n(v)).join(' ')}` } close_path() { this.d += 'Z' }
  rectangle(x, y, w, h) { this.d += `M${this.n(x)} ${this.n(y)}h${this.n(w)}v${this.n(h)}h${this.n(-w)}Z` }
  rectangle_rounded(x, y, w, h, ow, oh) { const r = this.n(Math.min(ow / 2, w / 2)), s = this.n(Math.min(oh / 2, h / 2)); this.d += `M${this.n(x) + r} ${y}h${w - 2 * r}a${r} ${s} 0 0 1 ${r} ${s}v${h - 2 * s}a${r} ${s} 0 0 1 ${-r} ${s}h${-(w - 2 * r)}a${r} ${s} 0 0 1 ${-r} ${-s}v${-(h - 2 * s)}a${r} ${s} 0 0 1 ${r} ${-s}Z` }
  ellipse(x, y, w, h) { const r = this.n(w / 2), s = this.n(h / 2); this.d += `M${this.n(x)} ${this.n(y + h / 2)}a${r} ${s} 0 1 1 ${2 * r} 0a${r} ${s} 0 1 1 ${-2 * r} 0Z` }
  arc(x, y, r, a, b) { const p = t => `${this.n(x + r * Math.cos(t))} ${this.n(y + r * Math.sin(t))}`; if (b - a >= 2 * Math.PI - 1e-6) return this.ellipse(x - r, y - r, 2 * r, 2 * r); this.d += `${this.d ? 'L' : 'M'}${p(a)}A${this.n(r)} ${this.n(r)} 0 ${b - a > Math.PI ? 1 : 0} 1 ${p(b)}` }
  fill() { this.svg.push(`<path d="${this.d}" fill="${this.c}" fill-opacity="${this.a}"/>`); this.d = '' }
  stroke() { this.svg.push(`<path d="${this.d}" fill="none" stroke="${this.c}" stroke-opacity="${this.a}" stroke-width="${this.lw}" stroke-linejoin="round"/>`); this.d = '' }
  text_measure(t) { let w = 0; for (const c of String(t)) w += /[0-9]/.test(c) ? 0.62 : /[mwMW%]/.test(c) ? 0.86 : /[A-Z]/.test(c) ? 0.68 : /[ .,:;ijltfr1|\/]/.test(c) ? 0.31 : 0.57; return [w * this.fs, this.fs * 1.2] }
  show_text(t) { this.svg.push(`<text x="${this.n(this.p[0])}" y="${this.n(this.p[1])}" font-size="${this.fs}" fill="${this.c}" fill-opacity="${this.a}">${String(t).replace(/&/g, '&amp;').replace(/</g, '&lt;')}</text>`); this.d = '' }
}

export class Script {
  /** emit(outlet, atoms) receives output. Options: clock, size [w, h] for v8ui, live (a Live, or path -> object) for LiveAPI, patcher, colours (name -> [r, g, b, a], what max.getcolor knows). max.time is the clock. */
  constructor(code, emit = () => {}, { clock = new Clock(), size, live = {}, patcher, colours, name = 'script.js' } = {}) {
    const self = this, set = live instanceof Live ? live : new Live(live); this.posts = []; this.errors = []; live = set.objects
    this.canvas = size && new Canvas(...size)
    const flat = a => a.flatMap(x => Array.isArray(x) || x?.constructor?.name === 'Array' ? [...x] : [x])
    class Task { constructor(f, obj, ...a) { this.f = f; this.o = obj; this.a = a; this.interval = 500; this.running = false }
      schedule(ms = 0) { this.cancel(); this.running = true; this.e = clock.at(ms, () => { this.running = false; this.f.apply(this.o, this.a) }) }
      repeat(n = Infinity, ms = 0) { this.cancel(); this.running = true; const step = () => { if (n-- <= 0) return this.running = false; this.e = clock.at(this.interval, step); this.f.apply(this.o, this.a) }; this.e = clock.at(ms, step) }
      execute() { this.f.apply(this.o, this.a) } cancel() { if (this.e) this.e.off = true; this.running = false } freepeer() { this.cancel() } }
    class LiveAPI { constructor(cb, p) { if (typeof cb === 'string') p = cb; else this.cb = cb; this.path = p; this.id = live[p] ? 1 : 0 } goto(p) { this.path = p; this.id = live[p] ? 1 : 0 } get(k) { return [].concat(live[this.path]?.[k] ?? []) } set(k, v) { set.set(this.path, k, v) } call() {} tell() { this.cb?.([this.p, ...this.get(this.p)]) } set property(k) { this.p = k; if (k && !set.watchers.includes(this)) set.watchers.push(this); if (k) this.tell() } get property() { return this.p } }
    this.g = vm.createContext({
      inlets: 1, outlets: 1, inlet: 0, autowatch: 0, jsarguments: [name], messagename: '', Dict, Task, LiveAPI, max: Object.defineProperty({ version: 919, ...(colours ? { getcolor: name => colours[name] } : {}) }, 'time', { get: () => clock.now, configurable: true, enumerable: true }), patcher, console,
      outlet(i, ...a) { if (!(i < self.g.outlets)) throw new Error(`outlet ${i} does not exist`); a = flat(a); if (a.some(x => x === undefined || (typeof x === 'object' && x !== null))) throw new Error(`outlet ${i} sent ${JSON.stringify(a)}: only numbers and strings can leave a script`); if (a.some(x => typeof x === 'number' && !Number.isFinite(x))) throw new Error(`outlet ${i} sent a number that is not finite`); emit(i, a) },
      post: (...a) => self.posts.push(a.join(' ')), error: (...a) => self.errors.push(a.join(' ')), arrayfromargs: (...a) => a.flatMap(x => Object.prototype.toString.call(x) === '[object Arguments]' ? [...x] : [x]), setinletassist() {}, setoutletassist() {}, messnamed() {}, notifyclients() {},
      ...(this.canvas ? { mgraphics: this.canvas, box: { rect: [0, 0, ...size] } } : {}),
    })
    vm.runInContext(code, this.g, { filename: name })
  }
  get inlets() { return this.g.inlets } get outlets() { return this.g.outlets }
  /** Deliver one Max message: a number, a list, or a selector with arguments. */
  receive(atoms, inlet = 0) {
    const [s, ...a] = atoms, g = this.g; g.inlet = inlet
    const name = typeof s === 'string' ? s : a.length ? 'list' : Number.isInteger(s) && g.msg_int ? 'msg_int' : 'msg_float'
    g.messagename = name
    const f = typeof g[name] === 'function' ? g[name] : g.anything
    if (typeof f !== 'function') throw new Error(`the script has no function "${name}"`)
    return f.apply(g, typeof s === 'string' ? a : atoms)
  }
  paint() { this.canvas.svg = []; this.canvas.d = ''; this.g.paint(); return this.canvas.svg.join('\n') }
}
