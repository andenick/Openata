// The colours follow Live's theme (builder/theme.js). Every built device is opened in several themes, and every text is measured against what lies
// behind it. The background colours are examples; the last tests try all others. CT_SLUGS limits it to some devices.
import { test } from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { Patch, SURFACES } from './patch.mjs'
import { OUT, boxes, open } from './amxd.mjs'

const slugs = (process.env.CT_SLUGS ? JSON.parse(process.env.CT_SLUGS) : JSON.parse(fs.readFileSync(path.join(OUT, 'index.json'))).devices).map(d => d.slug)
const light = c => c.slice(0, 3).reduce((s, v, i) => s + [0.2126, 0.7152, 0.0722][i] * (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4), 0)
export const contrast = (a, b) => { const [x, y] = [light(a), light(b)]; return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05) }
const THEMES = { saved: undefined, ...SURFACES, black: [0, 0, 0, 1], 'middle dark': [0.36, 0.36, 0.36, 1], 'middle light': [0.55, 0.55, 0.55, 1], white: [1, 1, 1, 1], brown: [0.3, 0.2, 0.1, 1], blue: [0.1, 0.2, 0.45, 1] }

const drawer = p => [...p.nodes.values()].find(n => n.script?.g.palette_)
/** Every text of a device: [what, colour, colour behind it]. Panels lie behind everything, later ones over earlier ones. */
function texts(p) {
  const ui = [...p.nodes.values()].map(n => n.box).filter(b => b.presentation), panels = ui.filter(b => b.maxclass === 'panel'), out = [], marks = []
  for (const b of ui) {
    const [x, y, w, h] = b.presentation_rect, mx = x + w / 2, my = y + h / 2, behind = panels.findLast(q => { const [a, c, d, e] = q.presentation_rect; return a <= mx && mx <= a + d && c <= my && my <= c + e })?.bgcolor, name = b.varname ?? b.text, say = (what, a, c) => out.push([`${name}${what}`, a, c])
    switch (b.maxclass) {
      case 'live.comment': say('', b.textcolor, behind); break
      case 'live.dial': say('', b.textcolor, behind); marks.push([name, b.activedialcolor, behind], [name, b.activeneedlecolor, behind]); break
      case 'live.numbox': say('', b.textcolor, b.activebgcolor); say(' over the bar', b.textcolor, b.activeslidercolor); break
      case 'live.menu': say('', b.textcolor, b.activebgcolor); say(' chosen', b.textcolor, b.hltcolor); marks.push([name, b.tricolor, b.activebgcolor]); break
      case 'live.text': say(' off', b.activetextcolor, b.activebgcolor); say(' on', b.activetextoncolor, b.activebgoncolor); break
      case 'live.tab': say(' off', b.textcolor, b.activebgcolor); say(' on', b.textoncolor, b.activebgoncolor); break
      case 'panel': case 'v8ui': case 'jsui': break
      default: assert.fail(`no rule for ${b.maxclass}`)
    }
  }
  return { out, marks, ground: panels[0].bgcolor }
}
for (const [name, surface] of Object.entries(THEMES)) test(`${name}: every text of every device reads at 4.5 to 1 or better, every needle and arrow at 3 to 1`, () => {
  let least = Infinity, what, n = 0
  for (const slug of slugs) {
    const { out, marks, ground } = texts(new Patch(slug, { surface, live: {} }))
    for (const [t, a, b] of out) { const c = contrast(a, b); n++; if (c < least) { least = c; what = `${slug} ${t}` } assert.ok(c >= 4.5, `${slug}, ${t}: ${c.toFixed(2)}`) }
    for (const [t, a, b] of marks) assert.ok(contrast(a, b) >= 3, `${slug}, ${t}`)
    if (surface && open(slug).entry.type.startsWith('midi_') === false) assert.deepEqual(ground.slice(0, 3), (SURFACES[name] ?? surface).slice(0, 3), 'the ground is the colour of Live')
  }
  console.log(`# ${name}: ${n} texts on ${slugs.length} devices, least ${least.toFixed(2)} to 1 (${what})`)
})
test('any background Live could have: 9 steps of red, green and blue, for one device and one MIDI Tool of each family colour here', () => {
  const seen = new Set(), least = { text: 99, muted: 99, on: 99 }; let n = 0
  for (const slug of slugs) {
    const { entry } = open(slug), kind = `${entry.family} ${/transf|gener/.test(entry.type)}`; if (seen.has(kind)) continue; seen.add(kind)
    const g = drawer(new Patch(slug, { live: {} }))?.script.g; assert.ok(g, `${slug} does not follow the theme`)
    for (let i = 0; i < 729; i++) { const c = g.palette_([(i % 9) / 8, (Math.floor(i / 9) % 9) / 8, Math.floor(i / 81) / 8]); n++; least.text = Math.min(least.text, contrast(c.text, c.card)); least.muted = Math.min(least.muted, contrast(c.muted, c.card)); least.on = Math.min(least.on, contrast(c.text, c.glow)); for (const x of Object.values(c)) assert.ok(x.length === 3 && x.every(v => v >= 0 && v <= 1)) }
  }
  console.log(`# ${n} palettes, least: text ${least.text.toFixed(2)}, grey ${least.muted.toFixed(2)}, on the family colour ${least.on.toFixed(2)}`); assert.ok(least.text >= 7 && least.muted >= 4.5 && least.on >= 4.5)
})
const slug = slugs[0], look = p => JSON.stringify([...p.nodes.values()].filter(n => n.box.presentation).map(n => Object.entries(n.box).filter(([k]) => /color$/.test(k))))
test('no answer, or a senseless one, leaves the colours that are saved in the device', () => {
  const saved = look(new Patch(slug, { surface: undefined, live: {} }))
  for (const surface of [[0, 0, 0, 0], [NaN, 0, 0, 1], [2, 0, 0, 1], [], 'nothing']) assert.equal(look(new Patch(slug, { surface, live: {} })), saved, `${surface}`)
  const p = new Patch(slug, { surface: 'dark', live: {}, load: false }), g = drawer(p).script.g; let asked = 0; g.max.getcolor = () => { asked++; throw new Error('no such function') }; p.clock.advance(9000); assert.equal(look(p), saved); assert.equal(asked, 1, 'it does not ask again')
})
test('a change of the theme is followed within a second; a deleted device stops asking; a theme that stays costs no messages', () => {
  const p = new Patch(slug, { surface: 'light', live: {} }), a = look(p), node = drawer(p), g = node.script.g; p.clock.advance(5000); let sent = 0; const { emit } = p; p.emit = function (n, ...x) { if (n === node) sent++; return emit.call(this, n, ...x) }
  p.clock.advance(60000); assert.equal(sent, 0); p.colours.live_surface_bg = SURFACES.dark; p.clock.advance(1000); const b = look(p); assert.notEqual(b, a); p.colours.live_surface_bg = SURFACES.light; p.clock.advance(1000); assert.equal(look(p), a)
  g.notifydeleted(); p.colours.live_surface_bg = SURFACES.dark; p.clock.advance(9000); assert.equal(look(p), a)
})
