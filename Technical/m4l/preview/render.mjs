// Draws a built device's presentation view as SVG. An approximation for reviewing layout, not a Max screenshot.
// The hero is real: its own script runs here against a recording mgraphics.
// Usage: node render.mjs <out folder> <slug>...
import fs from 'node:fs'
import path from 'node:path'
import { open, boxes } from '../js_harness/amxd.mjs'
import { Patch } from '../js_harness/patch.mjs'

const css = ([r, g, b, a = 1]) => `rgba(${[r, g, b].map(v => Math.round(v * 255))},${a})`
const esc = s => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
const NOTE = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B']
export function show(v, x) {
  if (v.parameter_type === 2) return v.parameter_enum[Math.round(x)]
  const n = v.parameter_type === 1 ? String(Math.round(x)) : Math.abs(x) >= 100 ? x.toFixed(0) : Math.abs(x) >= 10 ? x.toFixed(1) : x.toFixed(2)
  return { 2: x >= 1000 ? `${(x / 1000).toFixed(2)} s` : `${n} ms`, 3: x >= 1000 ? `${(x / 1000).toFixed(2)} kHz` : `${n} Hz`, 4: `${x.toFixed(1)} dB`, 5: `${x.toFixed(0)} %`, 6: x === 0 ? 'C' : `${Math.abs(x)}${x < 0 ? 'L' : 'R'}`, 7: `${x > 0 ? '+' : ''}${n} st`, 8: `${NOTE[x % 12]}${Math.floor(x / 12) - 2}`, 9: `${n} ${v.parameter_units}` }[v.parameter_unitstyle] ?? n
}
function draw(b, patch) {
  const [x, y, w, h] = b.presentation_rect, v = b.saved_attribute_attributes?.valueof, val = v?.parameter_initial[0], fs_ = b.fontsize ?? 10
  const t = (s, tx, ty, anchor = 'start', c = b.textcolor, size = fs_) => `<text x="${tx}" y="${ty}"${b.fontface ? ' font-weight="700"' : ''} font-size="${size}" text-anchor="${anchor}" fill="${css(c)}">${esc(s)}</text>`
  const r = (c, stroke, rx = 0) => `<rect x="${x + (stroke ? 0.5 : 0)}" y="${y + (stroke ? 0.5 : 0)}" width="${w - (stroke ? 1 : 0)}" height="${h - (stroke ? 1 : 0)}" rx="${rx}" fill="${css(c)}"${stroke ? ` stroke="${css(stroke)}"` : ''}/>`
  const span = v && (v.parameter_mmax ?? 127) - (v.parameter_mmin ?? 0), zero = v ? -(v.parameter_mmin ?? 0) / span : 0, pos = v ? ((val - (v.parameter_mmin ?? 0)) / span) ** (1 / (v.parameter_exponent ?? 1)) : 0
  switch (b.maxclass) {
    case 'panel': return r(b.bgcolor, null, b.rounded)
    case 'live.comment': return t(b.text, x + 2, y + h / 2 + fs_ * 0.36)
    case 'v8ui': case 'jsui': return `<g transform="translate(${x} ${y})">${patch.hero.paint()}</g>`
    case 'live.menu': return r(b.activebgcolor, b.bordercolor) + t(show(v, val), x + 4, y + h / 2 + 3.6) + `<path d="M${x + w - 10} ${y + h / 2 - 2}h6l-3 4z" fill="${css(b.tricolor)}"/>`
    case 'live.text': return r(val ? b.activebgoncolor : b.activebgcolor, b.bordercolor) + t(val ? b.texton : b.text, x + w / 2, y + h / 2 + 3.6, 'middle')
    case 'live.numbox': return r(b.activebgcolor, b.bordercolor) + `<rect x="${x + 1 + (b.appearance === 3 ? (w - 2) * Math.min(pos, zero) : 0)}" y="${y + 1}" width="${(w - 2) * (b.appearance === 3 ? Math.abs(pos - zero) : pos)}" height="${h - 2}" fill="${css(b.activeslidercolor)}"/>` + t(show(v, val), x + w / 2, y + h / 2 + 3.6, 'middle')
    case 'live.tab': return v.parameter_enum.map((s, i) => { const cw = w / v.parameter_enum.length; return `<rect x="${x + i * cw + 0.5}" y="${y + 0.5}" width="${cw - 1}" height="${h - 1}" fill="${css(i === patch.page ? b.activebgoncolor : b.activebgcolor)}" stroke="${css(b.bordercolor)}"/>` + t(s, x + (i + 0.5) * cw, y + h / 2 + 3.6, 'middle') }).join('')
    case 'live.dial': {
      const cx = x + w / 2, cy = y + 26, R = 9.5, p = f => { const a = (0.75 + 1.5 * f) * Math.PI; return [cx + R * Math.cos(a), cy + R * Math.sin(a)] }
      const arc = (f, g) => `M${p(f).map(q => q.toFixed(2))}A${R} ${R} 0 ${(g - f) * 1.5 > 1 ? 1 : 0} 1 ${p(g).map(q => q.toFixed(2))}`, from = v.parameter_mmin < 0 && v.parameter_mmax > 0 ? -v.parameter_mmin / span : 0
      return t(v.parameter_shortname, cx, y + 10, 'middle') + `<path d="${arc(0, 1)}" fill="none" stroke="${css(b.activefgdialcolor)}" stroke-width="2.5"/>` + (pos !== from ? `<path d="${arc(Math.min(from, pos), Math.max(from, pos))}" fill="none" stroke="${css(b.activedialcolor)}" stroke-width="2.5"/>` : '') +
        `<path d="M${cx} ${cy}L${p(pos).map(q => q.toFixed(2)).join(' ')}" stroke="${css(b.activeneedlecolor)}" stroke-width="2"/>` + t(show(v, val), cx, y + 47, 'middle')
    }
  }
  throw new Error(`cannot draw ${b.maxclass}`)
}
function render(slug) {
  const dev = open(slug), p = dev.doc.patcher, [, , W, H] = p.openrect, ui = boxes(p).filter(b => b.presentation)
  const tab = ui.find(b => b.maxclass === 'live.tab'), pages = tab?.saved_attribute_attributes.valueof.parameter_enum ?? [''], patch = new Patch(dev), gap = 16, wide = Math.max(pages.length * (W + gap) - gap, 360)
const file = path.join(process.env.CT_DEVICES ?? path.join(import.meta.dirname, '../devices'), slug, 'example.json'), ex = fs.existsSync(file) ? JSON.parse(fs.readFileSync(file, 'utf8')) : {}
  // MIDI Tools really run, on the device's own example if it has one, so the display shows a true result. A generator starts from an empty clip.
  if (dev.entry.type === 'midi_transformation') patch.apply((ex.notes ?? Array.from({ length: 16 }, (_, i) => [42, i * 0.25, 0.2, i % 4 ? 80 : 110])).map(([pitch, start_time, duration, velocity], i) => ({ note_id: i + 1, pitch, start_time, duration, velocity })), ex.context)
  if (dev.entry.type === 'midi_generator') patch.apply([], ex.context)
  for (const m of ex.send ?? []) patch.send(...m)
  for (const m of ex.osc ?? []) patch.emit(patch.udp, 0, m)
  if (ex.send || ex.osc) patch.clock.advance(200)
  if (patch.errors().length) throw new Error(`${slug}: ${patch.errors().join('; ')}`)
  const maps = pager => pager ? JSON.parse(/var PAGES = (.*);/.exec(pager.code)[1]) : []
  const names = maps(boxes(p).find(b => b.varname === 'pager'))
  if (patch.hero && dev.entry.type === 'audio_effect') Object.assign(patch.hero.g.M, { echo: 0.35, level: 0.35 })
  const views = pages.map((_, i) => {
    patch.page = i; if (tab) patch.set('page', i)
    const on = b => { const g = names.findIndex(l => l.includes(b.varname)); return g < 0 || g === i }
    return `<g transform="translate(${i * (W + gap)} 0)">${[...ui.filter(b => b.maxclass === 'panel'), ...ui.filter(b => b.maxclass !== 'panel')].filter(on).map(b => draw(b, patch)).join('\n')}</g>`
  })
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${wide}" height="${H + 20}" viewBox="0 0 ${wide} ${H + 20}" font-family="'Ableton Sans Medium', Inter, Arial, sans-serif" font-weight="500">\n${views.join('\n')}\n<text x="0" y="${H + 14}" font-size="9" fill="#4A5753">${esc(p.description ? dev.entry.name : slug)}: layout preview, not a Max screenshot. Fonts and knobs are approximate.</text>\n</svg>\n`
}
const [dir, ...slugs] = process.argv.slice(2)
fs.mkdirSync(dir, { recursive: true })
for (const s of slugs) fs.writeFileSync(path.join(dir, `${s}.svg`), render(s))
