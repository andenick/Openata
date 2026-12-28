// Front panels in their actual .amxd rectangles. v8ui paints its own illustrations.
// Host-supplied dials, menus and buttons are drawn approximately at the saved size.
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { unpack } from '../../js_harness/amxd.mjs'
import { Patch } from '../../js_harness/patch.mjs'

const folder = process.argv[2]
const data = unpack(readFileSync(join(folder, 'Openata FX Stack.amxd')))
const p = new Patch(data)
const [, , width, height] = data.doc.patcher.openrect
const ui = [...p.nodes.values()].filter(n => n.box.presentation)
// SVG paints back to front. Max stores background panels front to back.
const panels = ui.filter(n => n.kind === 'panel')
const paintOrder = ui.map(n => n.kind === 'panel' ? panels.pop() : n)
const esc = s => String(s).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;')
const rgb = c => '#' + c.slice(0,3).map(k => Math.round(k*255).toString(16).padStart(2, '0')).join('')
const text = (s, x, y, size=10, fill='#FCFAF3', align='middle', weight=500) =>
  '<text x="'+x+'" y="'+y+'" font-size="'+size+'" font-weight="'+weight+'" text-anchor="'+align+'" fill="'+fill+'">'+esc(s)+'</text>'
const box = (x,y,w,h,r,fill,stroke='none') =>
  '<rect x="'+x+'" y="'+y+'" width="'+w+'" height="'+h+'" rx="'+r+'" fill="'+fill+'" stroke="'+stroke+'"/>'

function render(n) {
  const b = n.box, [x,y,w,h] = b.presentation_rect, q = p.params[b.varname]
  const value = q?.value, spec = q?.spec, label = spec?.parameter_shortname
  const cx = x+w/2, base = y+h/2+3.6, ink = b.textcolor && rgb(b.textcolor)
  const plate = (lit = false) => box(x+.5,y+.5,w-1,h-1,3,rgb(lit ? b.activebgoncolor : b.activebgcolor),rgb(b.bordercolor))
  switch (n.kind) {
    case 'panel': return box(x,y,w,h,b.rounded,rgb(b.bgcolor))
    case 'live.comment': return text(b.text,x+2,base,b.fontsize,ink,'start',700)
    case 'v8ui': return '<g transform="translate('+x+' '+y+')">'+n.script.paint()+'</g>'
    case 'live.menu':
      return plate()+text(spec.parameter_enum[value],x+6,base,11,ink,'start',600)+
        '<path d="M'+(x+w-14)+' '+(base-6)+'l4 4 4 -4" stroke="'+ink+'" fill="none"/>'
    case 'live.numbox': return plate()+text(value,cx,base,11,ink)
    case 'live.text': return plate(!!value)+text(value ? b.texton : b.text,cx,base,10,rgb(value ? b.activetextoncolor : b.activetextcolor),'middle',600)
    case 'live.dial': {
      const pos = (value-spec.parameter_mmin)/(spec.parameter_mmax-spec.parameter_mmin)
      const r = b.showname === 0 ? 18 : 10, cy = y + h / 2 + (r === 10 ? 2 : 0)
      const end = v => [cx+r*Math.cos((.75+1.5*v)*Math.PI),cy+r*Math.sin((.75+1.5*v)*Math.PI)]
      const arc = (v, colour) => '<path d="M'+end(0)+'A'+r+' '+r+' 0 '+(v>2/3 ? 1 : 0)+' 1 '+end(v)+'" stroke="'+colour+'" stroke-width="2.4" fill="none"/>'
      const caption = spec.parameter_unitstyle===4 ? value.toFixed(1)+' dB' : value.toFixed(2)
      return (b.showname === 0 ? '' : text(label,cx,y+10,10,ink))+arc(1,rgb(b.activefgdialcolor))+arc(pos,ink)+
        '<path stroke="'+rgb(b.activeneedlecolor)+'" stroke-width="2" d="M'+cx+' '+cy+'L'+end(pos)+'"/>'+(b.shownumber === 0 ? '' : text(caption,cx,y+47,10,ink))
    }
    default: throw Error('Unexpected control '+n.kind)
  }
}

const rows = ['Studio path','Night radio','Breathing room','Two clocks']
const gap = 31, full = (height+gap)*rows.length+34
let svg = '<svg xmlns="http://www.w3.org/2000/svg" width="'+width+'" height="'+full+'" viewBox="0 0 '+width+' '+full+'" font-family="Arial, sans-serif">\n'
svg += box(0,0,width,full,0,'#101519')
for (const [i,title] of rows.entries()) {
  p.set('factory',p.params.factory.spec.parameter_enum.indexOf(title))
  const move = title === 'Two clocks'
  if (move) ui.find(n => n.box.varname==='d_earlier').click()
  p.clock.advance(1)
  const y = i*(gap+height)
  svg += text(title+(move ? '   ·   D moved before C' : ''),8,y+22,14,'#B3F9D8','start',600)
  svg += '<g transform="translate(0 '+(y+gap)+')">\n'+paintOrder.map(render).join('\n')+'\n</g>\n'
}
svg += text('Openata FX Stack    /    Frozen patch layout preview. Host controls and fonts are approximate. Meter inputs are silent.',8,full-12,12,'#C7D3D1','start')
if (p.errors().length) throw Error(p.errors().join('\n'))
writeFileSync(join(folder,'Pedals.svg'),svg+'</svg>\n')

// The larger view is painted entirely by the script in the frozen subpatch.
ui.find(n => n.box.varname === 'expand').click()
const surface = p.find('p')[0].patch.find('v8ui')[0].script
const [w, h] = surface.canvas.size
const expanded = '<svg xmlns="http://www.w3.org/2000/svg" width="'+w+'" height="'+h+'" viewBox="0 0 '+w+' '+h+'" font-family="Arial, sans-serif">\n'
writeFileSync(join(folder,'Expanded.svg'), expanded + surface.paint() + '\n</svg>\n')
