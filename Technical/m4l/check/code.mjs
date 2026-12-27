// Checks the code inside a device. Input on stdin: {js: [{name, code, engine, ports}], gen: [{name, code, ports}]}.
// vm.Script parses exactly what `node --check` parses for a classic script, in one process for the whole device.
import vm from 'node:vm'
import fs from 'node:fs'
import { parse, check } from '../genexpr/genexpr.mjs'

const job = JSON.parse(fs.readFileSync(0, 'utf8')), errors = [], warnings = []
const strip = s => s.replace(/\/\/[^\n]*|\/\*[\s\S]*?\*\/|"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*'/g, m => m[0] === '/' ? ' ' : '""')
for (const { name, code, engine, ports } of job.js) {
  try { new vm.Script(code, { filename: name }) } catch (e) { errors.push(`${name}: ${e.message} (${e.stack.split('\n')[0]})`); continue }
  const s = strip(code)
  const n = k => Number(/(?:^|\n|;)\s*(?:inlets|outlets)/.test(s) ? new RegExp(`\\b${k}\\s*=\\s*(\\d+)`).exec(s)?.[1] ?? 1 : 1)
  if (n('inlets') !== ports[0] || n('outlets') !== ports[1]) errors.push(`${name}: the script declares ${n('inlets')} inlets and ${n('outlets')} outlets, the box has ${ports}`)
  if (/\bMath\.random\b/.test(s)) errors.push(`${name}: Math.random cannot be repeated; use random(seed)`)
  if (/\b(require|import|fetch|setTimeout|setInterval|process|document|window)\b\s*\(?/.test(s)) errors.push(`${name}: uses "${RegExp.$1}", which Max does not offer in every version`)
  if (engine === 'js') { const m = /\b(let|const|class|async|await)\b|=>|`|\.\.\.|\*\*|\?\?|\?\./.exec(s); if (m) errors.push(`${name}: "${m[0]}" is newer than the js engine; write ES5`) }
}
for (const { name, code, ports } of job.gen) {
  let r; try { r = check(parse(code)) } catch (e) { errors.push(`${name}/gen~: ${e.message}`); continue }
  errors.push(...r.errors.map(e => `${name}/gen~: ${e}`)); warnings.push(...r.warnings.map(e => `${name}/gen~: ${e}`))
  if (r.outputs !== ports[1] || r.inputs > ports[0]) errors.push(`${name}/gen~: code uses ${r.inputs} inputs and ${r.outputs} outputs, the box has ${ports}`)
}
console.log(JSON.stringify({ errors, warnings }))
