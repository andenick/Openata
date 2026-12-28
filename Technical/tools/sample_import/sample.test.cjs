const {test}=require('node:test')
const assert=require('node:assert/strict')
const {clean, limit, sfz, rack}=require('./sample.js')
const {gunzipSync}=require('node:zlib')
const u16=n=>{const b=Buffer.alloc(2);b.writeUInt16LE(n);return b}
const u32=n=>{const b=Buffer.alloc(4);b.writeUInt32LE(n);return b}
const bytes=(...parts)=>Buffer.concat(parts.map(p=>typeof p==='string'?Buffer.from(p):p))
const chunk=(tag,...parts)=>{
  const body=bytes(...parts)
  return bytes(tag,u32(body.length),body,Buffer.alloc(body.length%2))
}
const wav=(...chunks)=>chunk('RIFF','WAVE',...chunks)
const fmt=(bits=16,channels=1,kind=1,rate=48000,stride=bits/8*channels,...extra)=>
  chunk('fmt ',u16(kind),u16(channels),u32(rate),u32(rate*stride),u16(stride),u16(bits),...extra)
const data=n=>chunk('data',Buffer.alloc(n))
const cue=(...markers)=>chunk('cue ',u32(markers.length),...markers.map(n=>bytes(Buffer.alloc(20,71),u32(n))))

test('all PCM widths and float32, mono and stereo preserve sample bytes, rate, length and padding',()=>{
  for (const [bits,kind] of [[8,1],[16,1],[24,1],[32,1],[32,3]]) for (const channels of [1,2]){
    const sample=Buffer.alloc(3*channels*bits/8,13)
    const original=wav(fmt(bits,channels,kind,44100),chunk('data',sample))
    const result=clean(original)
    assert.equal(result.rate,44100)
    assert.equal(result.frames,3)
    assert.equal(result.channels,channels)
    assert.deepEqual(Buffer.from(result.wav),original)
  }
})
test('strip recorder text, trailing data and extra format bytes, retain only sorted in-range cue positions',()=>{
  const source=bytes(wav(chunk('LIST','private'),chunk('bext','another field'),data(100),
    fmt(16,1,1,48000,2,Buffer.from('private format')),cue(33,0,9,9,50,87)),'tail')
  const held=source.slice().toString('hex')
  const c=clean(source)
  assert.deepEqual(c.cues,[9,33])
  const cleanCue=chunk('cue ',u32(2),...[9,33].map((n,i)=>bytes(u32(i+1),u32(n),'data',u32(0),u32(0),u32(n))))
  assert.deepEqual(Buffer.from(c.wav),wav(fmt(),cleanCue,data(100)))
  assert.equal(source.toString('hex'),held)
  assert.deepEqual(clean(c.wav).wav,c.wav)
  assert.equal(clean(wav(fmt(),data(200),cue(...Array.from({length:90},(_,i)=>i+1)))).cues.length,63)
})
test('reject truncated, malformed, compressed, empty and oversize WAVs plus invalid IEEE values',()=>{
  const good=wav(fmt(),data(8))
  for(let i=0;i<good.length;i++)assert.throws(()=>clean(good.subarray(0,i)))
  for(const input of [Buffer.alloc(limit+1),wav(fmt()),wav(data(8)),wav(fmt(),fmt(),data(8)),
    wav(fmt(),data(8),data(8)),wav(fmt(),data(3)),wav(fmt(),data(2)),wav(fmt(16,3),data(24)),
    wav(fmt(16,1,6),data(8)),wav(fmt(16,1,1,400000),data(8)),wav(fmt(),chunk('cue ',u32(3)),data(8)),
    wav(fmt(16,1,1,44100,1),data(8)),wav(fmt(8),data(3750001)),
    wav(fmt(32,1,3),chunk('data',u32(0x7fc00000),u32(0))),
    wav(fmt(32,1,3),chunk('data',u32(0xff800000),u32(0)))])assert.throws(()=>clean(input))
})
test('double hex remains exact and line-wrapped across streaming chunk boundaries',async()=>{
  const source=Buffer.alloc(256*129)
  for (let i=0;i<source.length;i++) source[i]=i%256
  const prefix=Buffer.from('{"embedded_wav":"').toString('hex').toUpperCase()
  const blob=await rack({head:'<state>',prefix,tail:'</state>'},source)
  const lines=gunzipSync(Buffer.from(await blob.arrayBuffer())).toString().split('\n')
  assert.equal(lines.shift(),'<state>'); assert.equal(lines.pop(),'</state>')
  assert.ok(lines.slice(0,-1).every(line=>line.length===80))
  const json=Buffer.from(lines.join(''),'hex').toString()
  assert.equal(JSON.parse(json).embedded_wav,source.toString('hex'))
})
test('SFZ points at a single original basename, rejects path traversal and injected opcodes',()=>{
  assert.equal(sfz('Udu 2.wav'),'<region> lokey=0 hikey=127 pitch_keycenter=60 sample=Udu 2.wav\n')
  for(const file of ['../take.wav','sub\\take.wav','take.wav\n<region> sample=x.wav','x volume=2.wav','/input.wav'])assert.equal(sfz(file),null)
})
