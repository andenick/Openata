const test=require('node:test'), assert=require('node:assert/strict'), m=require('./midi.js')
const track=events=>[77,84,114,107,0,0,0,events.length+4,...events,0,255,47,0]
const header=[77,84,104,100,0,0,0,6,0,1,0,2,1,224]
const raw=Uint8Array.from([...header,...track([0,255,81,3,7,161,32,0,240,2,1,247]),
  ...track([0,145,42,92,0,50,110,0,225,22,64,0,177,74,83,131,96,145,42,0,0,129,50,80,0,146,41,80])])
const options={groups:[3,3,2],cycle:4,accent:20,ramp:0,arc:0,amount:100,track:0,pitch:''}
test('simultaneous attacks and running status preserve controller, tempo, channel and release bytes',()=>{
  const f=m.read(raw)
  assert.deepEqual(f.notes.map(n=>[n.beat,n.channel,n.pitch]),[[0,2,42],[0,2,50],[1,3,41]])
  const copy=m.write(f,m.shape(f.notes,{...options,pitch:'42'}))
  assert.equal(copy[f.notes[0].offset],112)
  assert.equal(copy.filter((b,i)=>b!==raw[i]).length,1)
  assert.deepEqual(m.write(f,m.shape(f.notes,{...options,amount:0})),raw)
  assert.deepEqual(m.write(f,m.shape(f.notes,{...options,track:1})),raw)
})
test('type 0, group boundaries, velocity limits and cycle wrap',()=>{
  const data=Uint8Array.from([...header.slice(0,9),0,0,1,0,96,...track([0,144,60,120])])
  assert.equal(m.read(data).ppq,96)
  assert.deepEqual(m.shape([0,.5,1.5,3,4].map((beat,i)=>({beat,velocity:i===1?1:120})),options),[127,1,127,127,127])
})
test('reject malformed or unsupported files and out-of-range writes',()=>{
  for(let n=0;n<raw.length;n++)assert.throws(()=>m.read(raw.slice(0,n)))
  for(const [i,x] of [[9,2],[12,129],[0,21]])assert.throws(()=>m.read(raw.with(i,x)))
  for(const x of [0,128,-2,NaN,2.1])assert.throws(()=>m.write(m.read(raw),[90,x,88]))
})
test('step layout reports irregular cycles, overlaps within a pitch and grid errors',()=>{
  const events=[0,.03,1,1.5].map(beat=>({pitch:42,beat,track:1}))
  events.push({pitch:49,beat:1,track:1})
  const report=m.layout(events,3.5,16)
  assert.deepEqual([report.size,report.steps],[16,14])
  assert.deepEqual(report.rows.map(r=>[r.offsets,r.collisions]),[[1,1],[0,0]])
  assert.equal(m.layout(events,3.5,4),null)
  assert.equal(m.layout(events,9,64),null)
  assert.equal(m.layout(events,4,12).steps,12)
})
