// Exercise the actual embedded display code, replacing only the Max APIs.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import vm from 'node:vm'
import { join } from 'node:path'
import { deflateSync, crc32 } from 'node:zlib'
import { boxes, ROOT, unpack } from '../../../js_harness/amxd.mjs'

const out = join(ROOT, '../../Outputs/Openata FX Stack/Push Display Lab')
const patch = unpack(readFileSync(join(out, 'Openata FX Stack Display Lab.amxd'))).doc.patcher
const base = unpack(readFileSync(join(ROOT, '../../Outputs/Openata Extras/FX Stack/Openata FX Stack.amxd'))).doc.patcher
const objects = boxes(patch)
const find = name => objects.find(b => b.varname === name)
assert.equal(patch.minimum_live_version, '13.0')
assert.equal(patch.minimum_max_version, '9.2')
assert.deepEqual(patch.parameters, base.parameters)
assert.deepEqual(find('dsp'), boxes(base).find(b => b.varname === 'dsp'))
assert(!boxes(base).some(b => b.text?.startsWith('live.push')))
assert.equal(find('push_screen').text, 'live.push @display 0')
assert.equal(find('display_switch').parameter_enable, 0)
const driver = find('display_driver')
const edges = patch.lines.map(l => l.patchline)
const feeds = (a, b, i = 0) => edges.some(e => e.source[0] === a && e.source[1] === i && e.destination[0] === b)
const push = find('push_screen').id
assert(feeds(push, driver.id) && feeds(driver.id, push))
assert.equal(edges.filter(e => e.source[0] === driver.id).length, 1)
assert.equal(edges.filter(e => e.destination[0] === driver.id).length, 4)
let now = 0, made = 0, copies = 0, frame
const events = []
const ui = vm.createContext({
  Date: { now: () => now },
  outlet: (...m) => events.push(m),
  error: msg => { throw Error(msg) },
  JitterMatrix: class {
    constructor(...args) {
      assert.deepEqual(args,[4,'char',960,160])
      this.name = 'push'
      made++
    }
    copyarraytomatrix(pixels) {
      assert.equal(pixels.length, 960*160*4)
      frame = Buffer.from(pixels)
      copies++
    }
  },
})
vm.runInContext(driver.code, ui)
ui.bang()
assert.equal(made, 0)
ui.screen(1)
assert.deepEqual(events, [[0,'display',1],[0,'jit_matrix','push']])
const original = frame
for (let i=0; i<frame.length; i+=4) assert.equal(frame[i],255)
now = 100
ui.bang()
assert.equal(copies, 1)
assert.equal(events.length,3)
now += 100
ui.bang()
assert.equal(events.length,3)
now += 1200
ui.bang()
assert.equal(events.length,4)
assert.equal(copies,1)
assert.deepEqual(events.at(-1),[0,'jit_matrix','push'])
ui.param('order',6)
assert.equal(ui.path,'ABDCEF')
assert.equal(copies, 1)
ui.bang()
assert.notDeepEqual(frame, original)
assert.deepEqual(frame.subarray(960*100*4),original.subarray(960*100*4))
ui.param('d_mix',.65)
ui.bang()
assert.equal(copies,2)
now += 67
ui.bang()
assert.equal(copies,3)
assert.equal(ui.focus,'D')
assert.equal(made,1)
assert.notDeepEqual(frame.subarray(960*100*4),original.subarray(960*100*4))

// Write exactly the simulated ARGB payload as an RGB PNG for visual comparison.
function be(n) { const b=Buffer.alloc(4); b.writeUInt32BE(n); return b }
function chunk(tag,bytes) {
  const body=Buffer.concat([Buffer.from(tag),bytes])
  return Buffer.concat([be(bytes.length),body,be(crc32(body))])
}
function png(frame) {
  const rgb=Buffer.alloc(160*(960*3+1))
  for (let i=0; i<960*160; i++) frame.copy(rgb,i*3+Math.floor(i/960)+1,i*4+1,i*4+4)
  return Buffer.concat([Buffer.from('89504e470d0a1a0a','hex'),
    chunk('IHDR',Buffer.concat([be(960),be(160),Buffer.from([8,2,0,0,0])])),
    chunk('IDAT',deflateSync(rgb)),chunk('IEND',Buffer.alloc(0))])
}
if (process.argv.includes('--preview')) writeFileSync(join(out,'preview.png'),png(frame))
ui.screen(0)
assert.deepEqual(events.at(-1),[0,'display',0])
const seen = new Set()
for (let i=0;i<720;i++) {
  ui.param('order',i)
  assert.equal([...ui.path].sort().join(''),'ABCDEF')
  seen.add(ui.path)
  now+=100
  ui.bang()
}
assert.equal(seen.size,720)
assert.equal(copies,3)
ui.screen(1)
assert.equal(copies,4)
assert.equal(made,1)
ui.frame.copyarraytomatrix = () => { throw Error('missing matrix') }
ui.param('output',-36)
now+=100
assert.throws(()=>ui.bang(), /missing matrix/)
assert.deepEqual(events.at(-1),[0,'display',0])
ui.notifydeleted()
assert.equal(ui.pixels,null)
console.log('Display lab passed. Same audio and banks, 720 paths, ARGB, fixed Main labels, rate limit, idle, disconnect and error fallback.')
