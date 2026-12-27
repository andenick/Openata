// Reads a built .amxd, so that tests exercise the shipped file and not the sources.
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
export const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
export const OUT = process.env.CT_M4L_OUT ?? path.resolve(ROOT, '../../Outputs/max_for_live')

const json = b => { let s = b.toString('utf8'); return JSON.parse(s.slice(0, s.lastIndexOf('}') + 1)) }
/** Returns { doc, files: {name: text} } from .amxd bytes. */
export function unpack(b) {
  for (let i = 0; i + 8 <= b.length;) {
    const cc = b.toString('latin1', i, i + 4), n = b.readUInt32LE(i + 4), d = b.subarray(i + 8, i + 8 + n); i += 8 + n
    if (cc !== 'ptch') continue
    if (d.toString('latin1', 0, 4) !== 'mx@c') return { doc: json(d), files: {} }
    const files = {}; let main
    for (let p = d.readUInt32BE(12) + 8; p < d.length;) {
      const end = p + d.readUInt32BE(p + 4), e = {}; p += 8
      while (p < end) { const k = d.toString('latin1', p, p + 4), m = d.readUInt32BE(p + 4); e[k] = d.subarray(p + 8, p + m); p += m }
      const at = e.of32.readUInt32BE(0), body = d.subarray(at, at + e.sz32.readUInt32BE(0)), name = e.fnam.toString('utf8').split('\0')[0]
      if (!main) main = json(body); else files[name] = body.toString('utf8')
    }
    return { doc: main, files }
  }
  throw new Error('no ptch chunk')
}
/** Finds the built device by its slug through the index that build.py writes. */
export function open(slug) {
  const entry = JSON.parse(fs.readFileSync(path.join(OUT, 'index.json'))).devices.find(d => d.slug === slug)
  if (!entry) throw new Error(`"${slug}" is not built: run python3 build.py ${slug}`)
  return { ...unpack(fs.readFileSync(path.join(OUT, entry.file))), entry }
}
export const boxes = p => p.boxes.map(b => b.box)
