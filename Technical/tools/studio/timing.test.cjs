const test=require('node:test'), assert=require('node:assert/strict')
const Midi=require('./midi.js'), Study=require('./study.js')
const vlq=n=>n<128?[n]:[...vlq(n>>>7).map(b=>b|128),n&127]
function track(...events) {
  const bytes=events.flatMap(([delta,...data])=>[...vlq(delta),...data])
  bytes.push(60,255,47,0)
  return [77,84,114,107,0,0,bytes.length>>8,bytes.length&255,...bytes]
}
function read(...tracks) {
  return Midi.read([77,84,104,100,0,0,0,6,0,+(tracks.length>1),0,tracks.length,1,224,...tracks.flat()])
}
const meter=(delta,n,d)=>[delta,255,88,4,n,d,24,8]
const tempo=(delta,us)=>[delta,255,81,3,us>>16,(us>>8)&255,us&255]
const on=delta=>[delta,144,36,80],off=[60,128,36,0]
const marks=track(tempo(0,500000),meter(0,3,2),tempo(1440,1000000),meter(0,5,3))
const notes=track(on(0),off,on(420),off,on(900),off,on(60),off,on(1020),off)
const opts={...Study.defaults(),groups:[1],amount:100,followMeter:true,manualBpm:null,
  lanes:[{track:2,pitch:36,name:'Kick',offset:10,drift:0,swing:50,pin:false}]}

test('a conductor track sets bar starts, beat length and duration through changes',()=>{
  const f=read(marks,notes)
  assert.deepEqual(f.notes.map(n=>n.tick),[0,480,1440,1560,2640])
  assert.deepEqual(f.meters,[{tick:0,beats:3,unit:4},{tick:1440,beats:5,unit:8}])
  assert.deepEqual(f.notes.map(n=>n.meter.cycle),[3,3,2.5,2.5,2.5])
  assert.equal(Midi.duration(f),4.25)
  assert.equal(Midi.duration(f,120),2.875)
  assert.deepEqual(Midi.shape(f.notes,opts),[92,76,92,76,92])
  assert.deepEqual([...Midi.groove(f,opts).shifts],[48,48,24,24,24])
  const manual={...opts,followMeter:false,manualBpm:90}
  assert.deepEqual(Midi.shape(f.notes,manual),[92,76,76,76,76])
  assert.deepEqual([...Midi.groove(f,manual).shifts],[48,48,48,48,48])
  for(const setup of [manual,opts]){
    const a=Midi.read(Midi.write(f,Midi.shape(f.notes,setup),setup))
    assert.deepEqual(a.tempos,f.tempos)
    assert.deepEqual(a.meters,f.meters)
    assert.deepEqual(a.bytes.slice(0,a.chunks[0].end),f.bytes.slice(0,f.chunks[0].end))
    assert.equal(Midi.duration(a),4.25)
  }
})
test('the report separates beat units and labels tempo overrides without editing attacks',()=>{
  const f=read(marks,notes)
  const grid={unit:4,origin:0,subdivisions:4,followMeter:true}
  const report=Study.measure(f,grid)
  assert.deepEqual(report.rows.map(r=>[r.beatDenominator,r.cellTicks,r.count,r.tempoQuarterBpm.min]),[[4,120,2,120],[8,60,3,60]])
  assert.equal(report.grid.cellTicks,null)
  assert.equal(report.grid.originQuarters,null)
  const fixed=Study.measure(f,{...grid,followMeter:false,manualBpm:90})
  assert.equal(fixed.rows.length,1)
  assert.deepEqual(fixed.rows[0].tempoQuarterBpm,{min:90,max:90})
  assert.match(fixed.method.tempo,/Manual/)
  assert.equal(Study.measure(f,grid).rows[0].tempoQuarterBpm.min,120)
})
test('missing, delayed, malformed and conflicting marks never imply a tempo or meter',()=>{
  const bare=read(notes)
  assert.equal(Midi.duration(bare),null)
  assert.deepEqual(bare.meters,[])
  const damaged=read(track(tempo(10,500000),meter(0,3,2),meter(470,7,3),meter(960,5,3),
    [120,255,88,3,3,2,24],meter(1080,4,8)),track(on(0),off,meter(420,3,2),on(0),off,on(900),off,on(60),off,on(1020),off))
  assert.equal(Midi.duration(damaged),null)
  assert.deepEqual(damaged.notes.map(n=>n.meter?.unit),[undefined,undefined,8,undefined,undefined])
  assert.deepEqual([...Midi.groove(damaged,opts).shifts],[48,48,24,48,48])
  const conflict=read(track(tempo(0,500000),meter(0,3,2)),track(tempo(0,600000),meter(0,3,2),on(0),off))
  assert.equal(Midi.duration(conflict),null)
  assert.equal(conflict.notes[0].meter.cycle,3)
})
test('version 3 recipes carry choices and validate both timing sources',()=>{
  const f=read(marks,notes)
  const restore=s=>Study.recipe(JSON.stringify(Study.serialize(s)),f.notes)
  for (const s of [opts,{...opts,manualBpm:91.5,followMeter:false}]) {
    assert.equal(Study.serialize(s).version,3)
    assert.deepEqual(restore(s),s)
  }
  for(const bad of [{manualBpm:0},{manualBpm:'120'},{manualBpm:10000},{followMeter:null},{followMeter:1}])
    assert.throws(()=>restore({...opts,...bad}))
  const {manualBpm,followMeter,...old}=opts
  assert.equal(Study.serialize(old).version,2)
  assert.deepEqual(restore(old),old)
})
test('retiming notes in the conductor track keeps original mark bytes and positions',()=>{
  const f=read(track(tempo(0,500000),meter(0,3,2),on(0),off,on(1340),tempo(40,1000000),meter(0,5,3),off))
  const setup={...opts,lanes:[{...opts.lanes[0],track:1}]}
  const extract=file=>file.chunks[0].events.filter(e=>e.status===255)
    .map(e=>[e.tick,...file.bytes.slice(e.start,e.end)])
  const before=extract(f)
  const copy=Midi.read(Midi.write(f,Midi.shape(f.notes,setup),setup))
  assert.deepEqual(copy.notes.map(n=>n.tick),[48,1448])
  assert.deepEqual(extract(copy),before)
  assert.deepEqual(extract(f),before)
})
