// Simulates a whole built device at message level: controls, prepend, trigger, qlim, MIDI objects, live.miditool, scripts and gen~.
// It follows Max's documented order (outlets right to left; several targets right to left, then bottom to top), so it
// catches wrong wiring and late replies. It models only the objects the builder writes; anything else throws.
import { open, boxes } from './amxd.mjs'
import { Script, Dict, Clock, Live } from './script.mjs'
import { compile } from '../genexpr/genexpr.mjs'

const atom = s => s !== '' && !isNaN(s) ? Number(s) : s
const words = s => s.trim().split(/\s+/).map(atom)
/** The background of devices in Live's theme. Dark is what a public lab read in Max 9.2, light is an example. Without one a device keeps its saved colours. */
export const SURFACES = { dark: [0.22, 0.22, 0.22, 1], light: [0.84, 0.84, 0.84, 1] }

export class Patch {
  /** device: a slug, or { doc, files }. Options: sr, seed, tempo, surface (Live's theme: a name in SURFACES or [r, g, b, a]; CT_THEME sets it for the previews), live (path -> object: Live as scripts see it through LiveAPI; default: not there yet), load (send start-up messages, default true). */
  constructor(device, { sr = 48000, seed = 1, tempo = 120, load = true, live = {}, clock = new Clock(), voice, surface = process.env.CT_THEME, bus = { names: new Map(), ports: {} } } = {}) {
    const d = typeof device === 'string' ? open(device) : device
    this.colours = surface && { live_surface_bg: SURFACES[surface] ?? surface }
    Object.assign(this, { sr, seed, tempo, clock, voice, on: true, song: { tempo, current_song_time: 0, is_playing: 0, signature_numerator: 4, signature_denominator: 4 }, observers: [], live: live instanceof Live ? live : new Live(live), files: d.files, bus, log: [], midi: [], bytes: [], replies: [], nodes: new Map(), params: {}, outputs: new Map(), active: false })
    const p = d.doc.patcher
    for (const b of boxes(p)) this.nodes.set(b.id, this.make(b))
    for (const { patchline: l } of p.lines) { const n = this.nodes.get(l.source[0]); (n.out[l.source[1]] ??= []).push([this.nodes.get(l.destination[0]), l.destination[1]]) }
    for (const n of this.nodes.values()) for (const o of n.out) o?.sort(([a], [b]) => b.box.patching_rect[0] - a.box.patching_rect[0] || b.box.patching_rect[1] - a.box.patching_rect[1])
    if (load) { for (const id of Object.keys(this.params)) this.emit(this.params[id].node, 0, [this.params[id].value]); for (const n of this.nodes.values()) if (n.kind === 'live.thisdevice') this.emit(n, 0, ['bang']); this.clock.advance(100) }
  }
  emit(n, port, atoms) { for (const [to, inlet] of n.out[port] ?? []) to.in(atoms, inlet, n) }
  find(kind) { return [...this.nodes.values()].filter(n => n.kind === kind) }

  make(b) {
    const text = b.maxclass === 'newobj' ? b.text : '', kind = b.maxclass === 'newobj' ? text.split(' ')[0] : b.maxclass, args = words(text.split(' @')[0]).slice(1)
    const n = { box: b, kind, out: [], in: () => {} }, out = (port, ...a) => this.emit(n, port, a), clock = this.clock
    const script = (code, size) => {
      n.script = new Script(code, (i, a) => this.emit(n, i, a), { clock, size, live: this.live, colours: this.colours, name: b.varname, patcher: { getnamed: v => [...this.nodes.values()].find(x => x.box.varname === v)?.box ?? null } })
      if (n.script.outlets !== b.numoutlets) throw new Error(`${b.varname}: script has ${n.script.outlets} outlets, box has ${b.numoutlets}`)
      n.in = (a, i) => n.script.receive(a, i)
    }
    // "textcolor 0.1 0.1 0.1 1." and the like. A panel keeps bgfillcolor under its older name bgcolor, as real files do.
    const tint = ([what, ...c]) => { const k = what === 'bgfillcolor' && kind === 'panel' ? 'bgcolor' : what; if (!/color$/.test(k) || !(k in b) || c.length !== 4 || c.some(x => !(x >= 0 && x <= 1))) fail(`${kind} ${b.varname ?? b.text ?? ''} got "${[what, ...c]}"`); b[k] = c }
    const type = kind.startsWith('live.') && b.parameter_enable ? 'control' : kind
    switch (type) {
      case 'control': {
        const v = b.saved_attribute_attributes.valueof
        this.params[b.varname] = { node: n, spec: v, value: v.parameter_initial[0] }
        n.in = (a, inlet, source) => {
          if (a[0] === 'set') this.params[b.varname].value = a[1]
          else if (typeof a[0] === 'string') tint(a)
          // An editor's routed numeric gesture, unlike 'set', emits the
          // updated control. Keep accidental direct writes from scripts fatal.
          else if (a.length === 1 && Number.isFinite(a[0]) && source?.kind === 'route' &&
                   this.find('p').some(sub => sub.out.some(cords => cords.some(([to]) => to === source))))
            this.set(b.varname, a[0])
          else fail(`${b.varname}: unexpected control message ${a}`)
        }
        break
      }
      case 'p': {
        // Pass messages through the embedded patch cords. Track requests to
        // open the editor separately from actual window creation in Max.
        const sub = n.patch = new Patch({ doc: { patcher: b.patcher }, files: this.files }, { load: false, clock })
        const inputs = sub.find('inlet').sort((a, b) => a.box.index - b.box.index)
        n.in = (a, i) => sub.emit(inputs[i], 0, a)
        for (const node of sub.find('outlet')) node.in = a => out(node.box.index - 1, ...a)
        break
      }
      case 'inlet': case 'outlet': break
      case 'thispatcher':
        n.frontRequests = 0
        n.in = ([cmd]) => { if (cmd !== 'front') fail('unsupported thispatcher message'); n.frontRequests++ }
        break
      case 'live.comment': case 'panel': n.in = tint; break
      case 'live.text': // Button mode without Parameter Mode. No event on load/recall.
        if (b.mode !== 0) fail('only momentary unbound live.text buttons are modelled')
        n.click = () => out(0, 'bang')
        n.in = tint; break
      case 'comment': case 'live.banks': case 'plugout~': case 'plugin~': case 'plugphasor~': case 'out~': break
      case 'live.thisdevice': case 'freebang': case 'in': case 'in~': break
      case 'prepend': n.in = a => out(0, ...args, ...a); break
      case 'message': n.in = (a, i) => { if (i) return; for (const m of b.text.split(',')) out(0, ...words(m.replace(/\$(\d)/g, (_, k) => a[k - 1] ?? 0))) }; break
      case 't': n.in = a => { for (let i = args.length - 1; i >= 0; i--) args[i] === 'b' ? out(i, 'bang') : args[i] === 'l' ? out(i, ...a) : out(i, typeof a[0] === 'number' ? a[0] : 0) }; break
      case 'qlim': { let last = -Infinity, wait; n.in = a => { const go = () => { last = clock.now; wait = null; out(0, ...a) }; if (wait) wait.off = true; clock.now - last >= args[0] ? go() : wait = clock.at(last + args[0] - clock.now, go) }; break }
      case 'v8.codebox': script(b.code); break
      case 'js': script(this.files[args[0]] ?? fail(`file ${args[0]} is not frozen in the device`)); break
      case 'v8ui': case 'jsui': script(this.files[b.filename] ?? fail(`file ${b.filename} is not frozen in the device`), b.presentation_rect.slice(2)); this.hero = n.script; break
      case 'gen~': {
        const code = boxes(b.patcher).find(x => x.maxclass === 'codebox').code
        n.dsp = compile(code, { sr: this.sr, seed: this.seed }); if (b.varname === 'shared') this.shared = n; else if (b.varname === 'bus') this.behind = n; else this.dsp = n.dsp
        n.in = ([name, v]) => name in n.dsp.params ? n.dsp.set(name, v) : fail(`gen~ has no Param "${name}"`); break
      }
      case 'snapshot~': n.sample = v => out(0, v); break
      case 'live.path': n.in = () => out(0, 'id', 1); break
      case 'live.observer': { let id = 0; n.in = (a, i) => { if (i === 1) id = a[1]; else if (a[0] === 'property' && a[1] in this.song && id) { this.observers.push([a[1], v => out(0, v)]); out(0, this.song[a[1]]) } else fail(id ? `live.observer: the simulator has no property "${a[1]}"` : 'live.observer needs an id before a property') }; break }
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
      case 'pipe': { const v = args.map(Number), waits = new Set(); n.in = (a, i) => { if (a[0] === 'clear') { for (const e of waits) e.off = true; return waits.clear() } a.forEach((x, k) => { v[i + k] = x }); if (i === 0) { const held = v.slice(0, -1), e = clock.at(v.at(-1), () => { waits.delete(e); for (let k = held.length - 1; k >= 0; k--) out(k, held[k]) }); waits.add(e) } }; break }
      // Passes pitch and velocity on and remembers which notes are open; bang ends them. One end for each, though a real flush may count starts.
      case 'flush': { const open = new Set(); let vel = 0; n.in = ([v], i) => { if (i === 1) vel = v; else if (v === 'bang') { for (const p of [...open]) { open.delete(p); out(1, 0); out(0, p) } } else { vel > 0 ? open.add(v) : open.delete(v); out(1, vel); out(0, v) } }; break }
      case 'delay': { let ms = args[0], e; n.in = ([v], i) => { if (i === 1) return ms = v; if (e) e.off = true; if (v === 'bang') e = clock.at(ms, () => out(0, 'bang')); else if (v !== 'stop') fail(`delay got "${v}"`) }; break }
      case 'pack': { const v = [...args]; n.in = (a, i) => { a.forEach((x, k) => { v[i + k] = x }); if (i === 0) out(0, ...v) }; break }
      case 'unpack': n.in = a => { for (let i = args.length - 1; i >= 0; i--) if (i in a) out(i, a[i]) }; break
      case 'sel': n.in = a => { const k = args.indexOf(a[0]); k < 0 ? out(args.length, ...a) : out(k, 'bang') }; break
      case 'route': n.in = a => { const k = args.indexOf(a[0]); k < 0 ? out(args.length, ...a) : out(k, ...a.slice(1)) }; break
      case 'counter': { let c = args[0] - 1; n.in = () => { c = c >= args[1] ? args[0] : c + 1; out(0, c) }; break }
      case '>': n.in = ([v]) => out(0, +(v > args[0])); break
      case '/': n.in = ([v]) => out(0, v / args[0]); break
      case 'change': { let l = 0; n.in = ([v]) => { if (v !== l) { l = v; out(0, v) } }; break }
      case 'expr': { const f = new Function('$f1', `return ${b.text.slice(5)}`); n.in = ([v]) => out(0, f(v)); break }
      // A number says busy or free and nothing else. "mute" switches the signal processing of this voice (Max reference, thispoly~).
      case 'thispoly~': n.in = ([v, m]) => { if (v === 'mute') this.muted = !!m; else if (typeof v === 'number') this.active = !!v; else fail(`thispoly~ got "${v}"`) }; break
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
          else if (n.voices[target - 1]) say(n.voices[target - 1], 1, a)      // one voice, for devices that hand out the voices themselves
          else fail(`poly~ got "${a}" ${target === null ? 'without a target, so only one voice would hear it' : `for voice ${target}, which it does not have`}`)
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
  errors() { return [...this.nodes.values()].flatMap(n => n.patch?.errors() ?? n.script?.errors ?? []) }
  /** Send a note into a MIDI effect or instrument. */
  note(pitch, velocity) { if (this.on) this.emit(this.midiparse, 0, [pitch, velocity]) }
  /** Send raw MIDI bytes into a device built with raw=True. What it sends back is in `bytes`. */
  send(...bytes) { if (this.on) for (const b of bytes) this.emit(this.midiin, 0, [b]) }
  /** Switch the device off or on in Live. Off: live.thisdevice says 0 from its middle outlet, keys and audio pass by. */
  power(on) { this.on = !!on; for (const n of this.find('live.thisdevice')) this.emit(n, 1, [on ? 1 : 0]) }
  /** Delete the device: freebang speaks while the patch is still whole. */
  free() { for (const n of this.find('freebang')) this.emit(n, 0, ['bang']); this.on = false }
  /** Change a property of the Set that live.observer boxes watch: tempo or is_playing. Scripts see `live`, which is separate. */
  setSong(name, v) { this.song[name] = v; if (name === 'tempo') this.tempo = v; for (const [k, tell] of this.observers) if (k === name) tell(v) }
  setTempo(v) { this.setSong('tempo', v) }
  /** Run a synced device's clock up to `beats`, in steps of `step` beats. */
  play(from, to, step) { for (let b = from; b < to - 1e-9; b += step) { this.beats = b; this.emit(this.metro, 0, ['bang']); this.clock.advance(step * 60000 / this.tempo) } }
  /** Process audio in blocks; the clock goes along. Meters (snapshot~) fire about 30 times a second. Muted voices rest. `ran` counts samples times voices. A gen~ behind poly~ (Device.bus) gets their sum. Returns the plug-out channels. */
  process(ins, n = ins[0]?.length ?? 0, block = 64) {
    const out = [new Float64Array(n), new Float64Array(n)], src = this.poly ? this.poly.voices : [this], every = Math.round((this.voice ? 0.02 : 0.033) * this.sr)
    for (let i = 0; i < n; i += block) {
      const m = Math.min(block, n - i), x = this.shared ? this.shared.dsp.process([], m) : ins.map(c => c.subarray(i, i + m))
      this.clock.advance(1000 * m / this.sr)
      for (const v of src) {
        if (v.muted) continue
        this.ran = (this.ran ?? 0) + m
        const y = v.dsp.process(x, m); for (const c of [0, 1]) for (let k = 0; k < m; k++) out[c][i + k] += y[c]?.[k] ?? 0
        v.count = (v.count ?? 0) + m
        if (v.count >= every || v !== this) { v.count = 0; v.look(v.find('gen~')[0], y) }
      }
      if (this.behind) {
        const y = this.behind.dsp.process(out.map(c => c.subarray(i, i + m)), m); for (const c of [0, 1]) out[c].set(y[c], i)
        this.count = (this.count ?? 0) + m; if (this.count >= every) { this.count = 0; this.look(this.behind, y) }
      }
    }
    return out
  }
  /** The meters behind a gen~ read the last sample of its outlets. */
  look(gen, y) { for (const s of this.find('snapshot~')) { const port = gen.out.findIndex(o => o?.some(([to]) => to === s)); if (port >= 0) s.sample(y[port].at(-1)) } }
}
function fail(m) { throw new Error(m) }
