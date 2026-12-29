const test=require('node:test'), assert=require('node:assert/strict')
const m=require('./midi.js'), study=require('./study.js')
const vlq=n=>n<128?[n]:[...vlq(n>>>7).map(b=>b|128),n&127]
function track(events,tail=100){
  const e=events.flatMap(([delta,...event])=>[...vlq(delta),...event])
  e.push(...vlq(tail),255,47,0)
  return [77,84,114,107,0,e.length>>>16,(e.length>>>8)&255,e.length&255,...e]
}
const midi=(...tracks)=>Uint8Array.from([77,84,104,100,0,0,0,6,0,+(tracks.length>1),0,tracks.length,1,224,...tracks.flat()])
const role=(pitch,offset,more={})=>({track:1,pitch,offset,name:'',drift:0,pin:false,...more})
const setup=(...lanes)=>({...study.defaults(),accent:0,amount:100,lanes})
const edited=(f,opts)=>m.write(f,m.shape(f.notes,opts),opts)
const info=f=>f.notes.map(n=>[n.track,n.pitch,n.velocity,n.tick,n.off?.tick,n.channel])
test('groove keeps notes clear of split system messages and permits independent edits',()=>{
  const f=m.read(midi(track([[0,144,36,90],[4,128,36,0],[6,240,2,125,1],
    [20,247,2,2,247],[2,144,37,90],[4,128,37,0],[8,144,38,80],[4,128,38,0]])))
  const opts=setup(role(36,5),role(37,-2),role(38,5))
  const g=m.groove(f,opts)
  assert.deepEqual([...g.shifts],[0,0,24])
  assert.equal(g.reasons['system messages'],2)
  const copy=m.read(edited(f,opts))
  assert.deepEqual(copy.chunks[0].events.map(e=>[e.tick,e.status]),[
    [0,144],[4,128],[10,240],[30,247],[32,144],[36,128],[68,144],[72,128],[148,255]])
  assert.deepEqual(edited(f,{...opts,amount:0}),f.bytes)
})
test('guard both edges of a note, including packets in another track',()=>{
  const notes=track([[0,144,36,90],[20,128,36,0]])
  const opts=setup(role(36,5))
  for(const tick of [0,12,24,32,44]){
    const f=m.read(midi(notes,track([[tick,240,2,125,247]])))
    assert.deepEqual(edited(f,opts),f.bytes)
  }
  const after=m.read(midi(notes,track([[45,240,2,125,247]])))
  assert.equal(m.read(edited(after,opts)).notes[0].off.tick,44)
})
test('system and note order on a shared tick survives a shift',()=>{
  for(const [events,moved] of [
    [[[0,240,2,125,247],[0,144,36,90],[4,128,36,0]],1],
    [[[0,144,36,90],[0,240,2,125,247],[4,128,36,0]],0],
    [[[0,144,36,90],[4,128,36,0],[24,240,2,125,247]],1]
  ]) {
    const f=m.read(midi(track(events))),opts=setup(role(36,5))
    assert.equal(m.groove(f,opts).moved,moved)
    assert.deepEqual(m.read(edited(f,opts)).chunks[0].events.map(e=>e.status),f.chunks[0].events.map(e=>e.status))
  }
})
test('a missing end marker cannot shorten a track when its last release moves earlier',()=>{
  const raw=track([[24,144,38,70],[4,128,38,0],[22,144,36,90],[40,128,36,0]])
  raw.splice(-4)
  raw[7]-=4
  const f=m.read(midi(raw)),opts=setup(role(36,-5),role(38,1))
  const copy=m.read(edited(f,opts))
  assert.equal(copy.chunks[0].stop,90)
  assert.equal(copy.notes[0].tick,29)
  assert.equal(copy.notes[1].tick,50)
  assert.deepEqual(edited(f,{...opts,amount:0}),f.bytes)
})
test('zero mix preserves exact bytes, moving one drum respects lengths, running status and controllers',()=>{
  const original=midi(track([[0,144,36,98],[0,42,87],[8,145,39,78],[2,225,1,2],[3,255,1,2,90,91],
    [7,128,36,30],[0,42,80],[30,145,39,0],[18,240,2,12,247]]),track([[0,255,81,3,7,161,32],[25,144,44,99],[10,44,0]]))
  const f=m.read(original),opts=setup(role(42,10),role(36,-2,{pin:true}))
  assert.deepEqual(edited(f,{...opts,amount:0,arc:20}),original)
  const bytes=edited(f,opts), a=m.read(bytes)
  assert.deepEqual(info(a),[[1,36,98,0,20,1],[1,39,78,8,50,2],[2,44,99,25,35,1],[1,42,87,48,68,1]])
  const other=file=>file.chunks[0].events.filter(e=>e.status>=160).map(e=>[e.tick,...file.bytes.slice(e.start,e.end)])
  assert.deepEqual(other(a),other(f))
  assert.deepEqual(bytes.slice(a.chunks[1].start-8),original.slice(f.chunks[1].start-8))
  assert.equal(a.bytes[a.notes.at(-1).off.end-1],80)
  assert.deepEqual(f.bytes,original)
  assert.deepEqual(edited(f,opts),bytes)
  const withAccent=m.read(edited(f,{...opts,accent:15}))
  assert.equal(withAccent.notes[0].velocity,98)
  assert.equal(withAccent.notes.at(-1).velocity,102)
})
test('the same offset and drift repeat for 128 cycles including a last note crossing a cycle',()=>{
  const events=[]
  for(let i=0;i<128;i++) events.push([i?720:960,144,44,80],[60,44,0],[840,44,90],[300,44,0])
  const f=m.read(midi(track(events,500))), opts={...setup(role(44,-10,{drift:4})),origin:1,unit:8}
  const a=m.read(edited(f,opts))
  assert.equal(a.notes.length,256)
  const shifts=a.notes.map((n,i)=>n.tick-f.notes[i].tick)
  assert.ok(shifts[0]!==shifts[1] && shifts.every((x,i)=>x===shifts[i%2] && x<=-14 && x>=-34))
  a.notes.forEach((n,i)=>assert.equal(n.off.tick-n.tick,i%2?300:60))
  assert.equal(a.chunks[0].stop,f.chunks[0].stop)
})
test('hold unsafe endpoints and propagate collisions while leaving independent movements available',()=>{
  const f=m.read(midi(track([[0,144,36,90],[10,36,0],[30,36,90],[10,36,0],[30,36,90],[10,36,0],[0,38,90],[5,38,0]],6)))
  const opt=setup(role(36,10),role(38,-5)), timing=m.groove(f,opt)
  assert.deepEqual([...timing.shifts],[0,0,0,-24])
  assert.equal(timing.reasons['repeated notes'],2)
  assert.equal(timing.reasons['track boundaries'],1)
  assert.equal(m.groove(f,setup(role(36,-1))).shifts[0],0)
  assert.equal(m.read(edited(f,opt)).chunks[0].stop,101)
})
test('a release crossing a pedal change, missing releases and overlapping keys keep original timing',()=>{
  for(const events of [
    [[5,144,36,90],[10,36,0],[1,176,64,127]],
    [[0,144,36,90]],
    [[8,144,36,90],[1,36,80],[5,36,0],[1,36,0]],
    [[2,128,36,0],[5,144,36,90],[10,36,0]],
  ]) {
    const f=m.read(midi(track(events)))
    assert.deepEqual(edited(f,setup(role(36,2))),f.bytes)
  }
})
test('nonzero origin and beat unit affect the intended positions only',()=>{
  const f=m.read(midi(track([[480,144,42,81],[10,42,0],[0,144,38,88],[1,38,0]])))
  const o={...setup(role(42,10),role(38,-10)),origin:1,unit:8,accent:10,pitch:'42'}
  assert.deepEqual(m.shape(f.notes,o),[91,88])
  assert.deepEqual([...m.groove(f,o).shifts],[24,-24])
  assert.deepEqual(m.shape([{beat:0,velocity:90},{beat:4,velocity:90}],{...o,pitch:'',ramp:10}),[105,105])
  assert.equal(m.layout(f.notes,4,16,1).rows[0].offsets,0)
})
test('reading uses absolute cells for handoffs and coincidences and folds only the profile',()=>{
  const notes=[0,.5,.5,4,5].map((beat,i)=>({beat,pitch:[36,42,38,42,42][i],track:1}))
  const opts={groups:[2,2,2,2],unit:8,phase:0}
  const a=study.reading(notes,opts)
  assert.deepEqual([a.occupied,a.rests,a.together,a.handoffs,a.downbeats,a.accents],[4,12,1,1,2,3])
  assert.equal(a.bins[0],2)
  assert.equal(a.roles.find(r=>r.id==='1/36').handoffs,1)
  const b=study.reading(notes,{...opts,groups:[3,3,2],phase:1})
  assert.deepEqual([b.hits,b.together,b.bins[7],b.handoffs,b.accents],[5,1,2,1,2])
  assert.equal(study.reading([{...notes[0],beat:1.01}],opts,1).offGrid,1)
})
test('versioned recipe round-trip including pins and labels, refusing missing lanes and invalid controls',()=>{
  const s=setup(role(36,0,{pin:true,name:'Kick'}),role(42,-3.3,{drift:4}))
  const restore=v=>study.recipe(JSON.stringify(study.serialize(v)),s.lanes)
  assert.deepEqual(restore(s),s)
  for (const bad of [{cycle:0},{origin:null},{amount:101},{pitch:42},{pitch:'41'},{division:80},{unit:-4},
    {lanes:[...s.lanes,role(44,2)]},{lanes:[s.lanes[0],s.lanes[0]]},{lanes:[role(36,1,{drift:-1})]},
    {meters:[]},{groups:[0,2]},{groups:[99,99]},{extra:10}])assert.throws(()=>restore({...s,...bad}))
  assert.throws(()=>study.recipe(JSON.stringify({...study.serialize(s),version:2}),s.lanes))
  assert.throws(()=>study.recipe(JSON.stringify(study.serialize(s)),s.lanes,false))
  assert.equal(study.normalize('Á-é_B'),'a e b')
})
test('per-drum swing moves only beat interiors, blends with Mix and honours shifted origins',()=>{
  const f=m.read(midi(track([[0,144,42,90],[30,42,0],[210,42,90],[30,42,0],[210,42,90],[30,42,0]])))
  const o=setup(role(42,0,{swing:66.67}))
  assert.deepEqual([...m.groove(f,o).shifts],[0,80,0])
  assert.deepEqual([...m.groove(f,{...o,origin:.5,amount:50}).shifts],[40,0,40])
  assert.deepEqual(edited(f,{...o,amount:0}),f.bytes)
  const a=m.read(edited(f,o))
  assert.equal(a.notes[1].off.tick,350)
  assert.deepEqual(study.recipe(JSON.stringify(study.serialize(o)),f.notes),o)
  for(const swing of [null,24.99,76,'50']) {
    const bad=setup(role(42,0,{swing}))
    assert.throws(()=>study.recipe(JSON.stringify(study.serialize(bad)),f.notes))
  }
})
test('channel diagnostics handle running status, key pressure, shared gestures, resets and separate tracks',()=>{
  const f=m.read(midi(track([[0,145,60,90],[0,63,90],[1,209,15],[1,80],[0,177,74,12],
    [0,74,45],[0,161,63,127],[0,225,0,65],[1,177,123,0],[1,209,3]]),
    track([[0,145,61,90],[0,209,22],[1,129,61,7]])))
  const rows=m.expression(f)
  assert.deepEqual(rows[0],{track:1,channel:2,hits:2,peakKeys:2,pressure:3,polyPressure:1,slide:2,bend:1,shared:5})
  assert.equal(rows[1].shared,0)
  assert.equal(rows[1].pressure,1)
  assert.deepEqual(m.expression({notes:[]}),[])
})
test('overlapping strikes keep one pitch active until its final recorded release',()=>{
  for(const off of [[1,128,60,0],[1,144,60,0],[1,60,0]]){
    const f=m.read(midi(track([[0,144,60,92],[1,60,88],[1,208,13],[1,144,60,79],off,
      [1,128,60,5],[1,144,64,96],[1,208,20],[1,176,74,95],[1,224,32,72],
      [1,128,60,0],[1,208,25],[1,128,64,0]])))
    const [row]=m.expression(f)
    assert.equal(row.peakKeys,2)
    assert.equal(row.hits,4)
    assert.equal(row.shared,3)
  }
})
test('channel resets clear repeated strikes without affecting a neighboring channel',()=>{
  for(const cc of [120,123]){
    const f=m.read(midi(track([[0,144,60,80],[0,60,90],[0,145,60,80],[0,60,90],
      [1,176,cc,0],[1,129,60,0],[1,144,65,85],[0,145,65,83],[1,208,11],[0,209,11],
      [1,128,65,0],[0,129,65,0],[0,60,0]])))
    assert.deepEqual(m.expression(f).map(x=>[x.peakKeys,x.shared]),[[1,0],[2,1]])
  }
})
