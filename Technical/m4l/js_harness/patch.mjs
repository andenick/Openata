// Simulates a whole built device at message level: controls, prepend, trigger, qlim, MIDI objects, live.miditool, scripts and gen~.
// It follows Max's documented order (outlets right to left; several targets right to left, then bottom to top), so it
// catches wrong wiring and late replies. It models only the objects the builder writes; anything else throws.
import { open, boxes } from './amxd.mjs'
import { Script, Dict, Clock } from './script.mjs'
import { compile } from '../genexpr/genexpr.mjs'

const atom = s => s !== '' && !isNaN(s) ? Number(s) : s
const words = s => s.trim().split(/\s+/).map(atom)

export class Patch {
  /** device: a slug, or { doc, files }. Options: sr, seed, tempo, load (send start-up messages, default true). */
  constructor(device, { sr = 48000, seed = 1, tempo = 120, load = true, clock = new Clock(), voice, bus = { names: new Map(), ports: {} } } = {}) {
    const d = typeof device === 'string' ? open(device) : device
    Object.assign(this, { sr, seed, tempo, clock, voice, files: d.files, bus, log: [], midi: [], bytes: [], replies: [], nodes: new Map(), params: {}, outputs: new Map(), active: false })
    const p = d.doc.patcher
    for (const b of boxes(p)) this.nodes.set(b.id, this.make(b))
    for (const { patchline: l } of p.lines) { const n = this.nodes.get(l.source[0]); (n.out[l.source[1]] ??= []).push([this.nodes.get(l.destination[0]), l.destination[1]]) }
    for (const n of this.nodes.values()) for (const o of n.out) o?.sort(([a], [b]) => b.box.patching_rect[0] - a.box.patching_rect[0] || b.box.patching_rect[1] - a.box.patching_rect[1])
    if (load) { for (const id of Object.keys(this.params)) this.emit(this.params[id].node, 0, [this.params[id].value]); for (const n of this.nodes.values()) if (n.kind === 'live.thisdevice') this.emit(n, 0, ['bang']); this.clock.advance(100) }
  }
  emit(n, port, atoms) { for (const [to, inlet] of n.out[port] ?? []) to.in(atoms, inlet) }
  find(kind) { return [...this.nodes.values()].filter(n => n.kind === kind) }

  make(b) {
    const text = b.maxclass === 'newobj' ? b.text : '', kind = b.maxclass === 'newobj' ? text.split(' ')[0] : b.maxclass, args = words(text.split(' @')[0]).slice(1)
    const n = { box: b, kind, out: [], in: () => {} }, out = (port, ...a) => this.emit(n, port, a), clock = this.clock
    const script = (code, size) => {
      n.script = new Script(code, (i, a) => this.emit(n, i, a), { clock, size, name: b.varname, patcher: { getnamed: v => [...this.nodes.values()].find(x => x.box.varname === v)?.box ?? null } })
      if (n.script.outlets !== b.numoutlets) throw new Error(`${b.varname}: script has ${n.script.outlets} outlets, box has ${b.numoutlets}`)
      n.in = (a, i) => n.script.receive(a, i)
    }
    const type = kind.startsWith('live.') && b.parameter_enable ? 'control' : kind
    switch (type) {
      case 'control': { const v = b.saved_attribute_attributes.valueof; this.params[b.varname] = { node: n, spec: v, value: v.parameter_initial[0] }; n.in = a => a[0] === 'set' ? this.params[b.varname].value = a[1] : fail(`${b.varname}: a patch may only turn a control with "set"`); break }
      case 'comment': case 'live.comment': case 'panel': case 'live.banks': case 'plugout~': case 'plugin~': case 'plugphasor~': case 'out~': break
      case 'live.thisdevice': case 'in': break
      case 'prepend': n.in = a => out(0, ...args, ...a); break
      case 'message': n.in = (a, i) => { if (i) return; for (const m of b.text.split(',')) out(0, ...words(m.replace(/\$(\d)/g, (_, k) => a[k - 1] ?? 0))) }; break
      case 't': n.in = a => { for (let i = args.length - 1; i >= 0; i--) args[i] === 'b' ? out(i, 'bang') : args[i] === 'l' ? out(i, ...a) : out(i, typeof a[0] === 'number' ? a[0] : 0) }; break
      case 'qlim': { let last = -Infinity, wait; n.in = a => { const go = () => { last = clock.now; wait = null; out(0, ...a) }; if (wait) wait.off = true; clock.now - last >= args[0] ? go() : wait = clock.at(last + args[0] - clock.now, go) }; break }
      case 'v8.codebox': script(b.code); break
      case 'js': script(this.files[args[0]] ?? fail(`file ${args[0]} is not frozen in the device`)); break
      case 'v8ui': case 'jsui': script(this.files[b.filename] ?? fail(`file ${b.filename} is not frozen in the device`), b.presentation_rect.slice(2)); this.hero = n.script; break
      case 'gen~': {
        const code = boxes(b.patcher).find(x => x.maxclass === 'codebox').code
        n.dsp = compile(code, { sr: this.sr, seed: this.seed }); this.dsp = n.dsp
        n.in = ([name, v]) => name in n.dsp.params ? n.dsp.set(name, v) : fail(`gen~ has no Param "${name}"`); break
      }
      case 'snapshot~': n.sample = v => out(0, v); break
      case 'live.path': n.in = () => out(0, 'id', 1); break
      case 'live.observer': { let id = 0; n.in = (a, i) => { if (i === 1) id = a[1]; else if (a[0] === 'property' && a[1] === 'tempo' && id) out(0, this.tempo); else fail('live.observer needs an id before a property') }; this.setTempo = v => { this.tempo = v; out(0, v) }; break }
      case 'live.miditool.in': n.in = () => { if (!this.clip) return; const { notes, context } = this.clip, c = new Dict(), d = new Dict(); c.parse(JSON.stringify(context)); d.parse(JSON.stringify({ notes })); this.cycle = { replies: 0 }; out(1, 'dictionary', c.name); out(0, 'dictionary', d.name); if (this.cycle.replies !== 1) this.log.push(`Live would report: ${this.cycle.replies ? 'more than one reply' : 'did not receive a Note dictionary in time'}`); this.cycle = null }; break
      case 'live.miditool.out': n.in = a => { if (!this.cycle) return this.log.push('Live would report: received a Note dictionary asynchronously'); if (a[0] !== 'dictionary') return this.log.push(`Live would report: not a dictionary: ${a}`); this.cycle.replies++; this.replies.push(new Dict(a[1]).value.notes) }; break
      case 'midiin': this.midiin = n; break
      case 'midiparse': n.in = () => {}; this.midiparse = n; break
      case 'midiformat': n.in = (a, i) => this.midi.push({ time: clock.now, port: i, data: a }); break
      case 'midiout': n.in = a => this.bytes.push({ time: clock.now, data: a }); break
      case 'iter': n.in = a => { for (const x of a) out(0, x) }; break
      // Global names and UDP ports are shared by every device in Live, so patches that share a `bus` hear each other. One udpreceive holds the port.
      case 's': n.in = a => { for (const [p, r] of this.bus.names.get(args[0]) ?? []) p.emit(r, 0, a) }; break
      case 'r': this.bus.names.set(args[0], [...this.bus.names.get(args[0]) ?? [], [this, n]]); break
      case 'udpreceive': { this.udp = n; const bind = p => { this.bus.ports[p] ??= this }; bind(args[0]); n.in = a => a[0] === 'port' ? bind(a[1]) : fail(`udpreceive does not know "${a[0]}"`); break }
      case 'line~': { let from = 0, to = 0, t0 = 0, ms = 0; n.at = (t = clock.now) => t >= t0 + ms ? to : from + (to - from) * (t - t0) / ms; n.in = ([v, r = 0], i) => { if (i) fail('line~ ramp time inlet is not modelled'); from = n.at(); to = v; t0 = clock.now; ms = r }; break }
      case 'live.remote~': n.id = 0; n.in = (a, i) => i === 1 && a[0] === 'id' ? n.id = a[1] : fail(`live.remote~ got "${a}" in inlet ${i}`); break
      case 'pattr': n.value = [0]; n.in = a => { if (a[0] !== 'bang') n.value = a; out(0, ...n.value) }; break
      case 'pipe': { const v = args.map(Number); n.in = (a, i) => { a.forEach((x, k) => { v[i + k] = x }); if (i === 0) { const held = v.slice(0, -1); clock.at(v.at(-1), () => { for (let k = held.length - 1; k >= 0; k--) out(k, held[k]) }) } }; break }
      case 'pack': { const v = [...args]; n.in = (a, i) => { a.forEach((x, k) => { v[i + k] = x }); if (i === 0) out(0, ...v) }; break }
      case 'unpack': n.in = a => { for (let i = args.length - 1; i >= 0; i--) if (i in a) out(i, a[i]) }; break
      case 'sel': n.in = ([v]) => v === args[0] ? out(0, 'bang') : out(1, v); break
      case 'route': n.in = a => { const k = args.indexOf(a[0]); k < 0 ? out(args.length, ...a) : out(k, ...a.slice(1)) }; break
      case 'counter': { let c = args[0] - 1; n.in = () => { c = c >= args[1] ? args[0] : c + 1; out(0, c) }; break }
      case '>': n.in = ([v]) => out(0, +(v > args[0])); break
      case '/': n.in = ([v]) => out(0, v / args[0]); break
      case 'change': { let l = 0; n.in = ([v]) => { if (v !== l) { l = v; out(0, v) } }; break }
      case 'expr': { const f = new Function('$f1', `return ${b.text.slice(5)}`); n.in = ([v]) => out(0, f(v)); break }
      case 'thispoly~': n.in = ([v]) => { this.active = !!v }; break
      case 'node.script': n.sent = []; n.in = a => { n.sent.push(a); n.heard?.(a) }; this.node = n; break   // the test plays Node
      case 'metro': this.metro = n; break
      case 'transport': n.in = () => out(7, this.beats * 480); break
      case 'poly~': {
        const file = this.files[args[0]] ?? fail(`file ${args[0]} is not frozen in the device`)
        n.voices = Array.from({ length: args[1] }, (_, i) => new Patch({ doc: JSON.parse(file), files: {} }, { sr: this.sr, seed: i + 1, clock, load: false, voice: i + 1 }))
        let target = null, turn = 0; const say = (v, port, a) => { const e = v.find('in').find(x => x.box.text === `in ${port}`); v.emit(e, 0, a) }
        n.in = a => {
          if (a[0] === 'target') target = a[1]
          else if (a[0] === 'midinote') {
            const [, pitch, vel] = a; let v
            if (vel > 0) { v = n.voices.find(x => !x.active) ?? n.voices[turn++ % n.voices.length]; v.held = pitch } else { v = n.voices.find(x => x.held === pitch); if (!v) return; v.held = null }
            say(v, 1, [pitch, vel])
          } else if (target === 0) for (const v of n.voices) say(v, 1, a)
          else fail('poly~ got a parameter without "target 0", so only one voice would hear it')
        }
        this.poly = n; break
      }
      default: fail(`the patch simulator does not know "${kind}"`)
    }
    return n
  }

  /** Turn a control, by id or by the long name Live shows. Value in display units; menus take an index. */
  set(id, value) {
    const p = this.params[id] ?? Object.values(this.params).find(x => x.spec.parameter_longname === id) ?? fail(`no parameter "${id}"`)
    const lo = p.spec.parameter_mmin ?? 0, hi = p.spec.parameter_mmax ?? 127
    p.value = Math.min(hi, Math.max(lo, p.spec.parameter_type === 0 ? value : Math.round(value))); this.emit(p.node, 0, [p.value]); return this
  }
  /** A MIDI Tool cycle, as when the user opens the tool on a clip. Returns the notes Live would write. */
  apply(notes = [], context = {}) {
    this.clip = { notes, context: { clip: { time_selection_start: 0, time_selection_end: 4 }, grid: { interval: 0.25, enabled: 1 }, scale: { scale_mode: 0, root_note: 0, scale_name: 'Major', scale_intervals: [0, 2, 4, 5, 7, 9, 11] }, seed: 0, ...context } }
    this.replies = []; this.find('live.miditool.in')[0].in(['bang'], 0)
    return this.result()
  }
  result() { if (this.log.length) throw new Error(this.log.join('; ')); const e = this.errors(); if (e.length) throw new Error(e.join('; ')); return this.replies.at(-1) }
  errors() { return [...this.nodes.values()].flatMap(n => n.script?.errors ?? []) }
  /** Send a note into a MIDI effect or instrument. */
  note(pitch, velocity) { this.emit(this.midiparse, 0, [pitch, velocity]) }
  /** Send raw MIDI bytes into a device built with raw=True. What it sends back is in `bytes`. */
  send(...bytes) { for (const b of bytes) this.emit(this.midiin, 0, [b]) }
  /** Run a synced device's clock up to `beats`, in steps of `step` beats. */
  play(from, to, step) { for (let b = from; b < to - 1e-9; b += step) { this.beats = b; this.emit(this.metro, 0, ['bang']); this.clock.advance(step * 60000 / this.tempo) } }
  /** Process audio in blocks. Meters (snapshot~) fire about 30 times a second. Returns the plug-out channels. */
  process(ins, n = ins[0]?.length ?? 0, block = 64) {
    const out = [new Float64Array(n), new Float64Array(n)], src = this.poly ? this.poly.voices : [this], every = Math.round((this.voice ? 0.02 : 0.033) * this.sr)
    for (let i = 0; i < n; i += block) {
      const m = Math.min(block, n - i), x = ins.map(c => c.subarray(i, i + m))
      for (const v of src) {
        const y = v.dsp.process(x, m); for (const c of [0, 1]) for (let k = 0; k < m; k++) out[c][i + k] += y[c]?.[k] ?? 0
        v.count = (v.count ?? 0) + m
        if (v.count >= every || v !== this) { v.count = 0; for (const s of v.find('snapshot~')) { const g = v.find('gen~')[0], port = g.out.findIndex(o => o?.some(([to]) => to === s)); s.sample(y[port][m - 1]) } }
      }
    }
    return out
  }
}
function fail(m) { throw new Error(m) }
