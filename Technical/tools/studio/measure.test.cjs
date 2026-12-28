const test=require('node:test')
const assert=require('node:assert/strict')
const Midi=require('./midi.js'), Study=require('./study.js')
const grid={unit:4,subdivisions:4,origin:0}
const vlq=n=>n<128?[n]:[...vlq(n>>>7).map(b=>b|128),n&127]
function track(...events) {
  const data=events.flatMap(([delta,...bytes])=>[...vlq(delta),...bytes])
  data.push(0,255,47,0)
  return [77,84,114,107,0,data.length>>>16,(data.length>>8)&255,data.length&255,...data]
}
function file(...tracks) {
  return Midi.read([77,84,104,100,0,0,0,6,0,+(tracks.length>1),0,tracks.length,1,224,...tracks.flat()])
}
const near=(a,b)=>assert.ok(Math.abs(a-b)<1e-8,a+' vs '+b)
test('median and interquartile spread cover early and late attacks, velocity contrast uses linear percentiles',()=>{
  const f=file(track([456,144,36,60],[138,36,80],[132,36,100],[138,36,120]))
  const report=Study.measure(f,grid), [r]=report.rows
  assert.equal(report.format,'openata-groove-measurement')
  assert.equal(report.grid.cellTicks,120)
  assert.equal(r.count,4)
  near(r.medianTicks,0)
  near(r.spreadTicks,21)
  near(r.spreadBeatPercent,4.375)
  near(r.velocityContrast,48)
  assert.equal(r.medianVelocity,90)
  assert.deepEqual(r.slots.map(s=>s.slot),[1,2,3,4])
  ;[-24,-6,6,24].forEach((v,i)=>near(r.slots[i].medianTicks,v))
  assert.ok(r.slots.every(s=>s.spreadTicks===null && s.velocityContrast===null))
  assert.equal(r.tempoQuarterBpm,null)
  assert.equal(report.source,null)
  assert.equal(r.confidence,'review')
})
test('pickups, exact ties, shifted origins, requested beat units and triplets use the specified grid',()=>{
  const f=file(track([0,144,38,90],[160,38,90],[160,38,90]))
  const measure=opts=>Study.measure(f,{...grid,...opts}).rows[0]
  const triplet=measure({subdivisions:3})
  assert.equal(triplet.medianTicks,0)
  assert.equal(triplet.spreadTicks,0)
  assert.ok(measure({}).spreadTicks>0)
  const shifted=measure({subdivisions:3,origin:1.125})
  near(shifted.medianTicks,-60)
  near(shifted.medianBeatPercent,-12.5)
  const tie=measure({subdivisions:3,origin:1/6})
  near(tie.medianTicks,-80)
  assert.equal(tie.nearBoundary,3)
  const smaller=measure({unit:8,subdivisions:3,origin:-.025})
  near(smaller.medianTicks,12)
  near(smaller.medianBeatPercent,5)
})
test('tempo follows the conductor track at attack times and stays unknown before a mark or between conflicting marks',()=>{
  const f=file(track([10,255,81,3,7,161,32],[90,255,81,3,15,66,64],[100,255,81,3,7,161,32],
    [50,255,81,3,0,0,0],[100,255,81,3,7,161,32]),
    track([0,144,36,100],[10,36,90],[90,36,90],[100,255,81,3,6,1,12],[1,144,42,88],[50,42,99],[99,36,71]))
  const [a,b]=Study.measure(f,grid).rows
  assert.deepEqual(a.tempoQuarterBpm,{min:60,max:120})
  assert.equal(a.tempoCount,3)
  assert.equal(a.count,4)
  assert.equal(b.tempoCount,0)
  assert.equal(b.tempoQuarterBpm,null)
  assert.deepEqual(Study.measure(file(track([0,255,81,2,7,161],[0,144,38,90])),grid).rows[0].tempoQuarterBpm,null)
})
test('roles separate tracks and pitches, combine channels with a warning, and omit filenames and event data',()=>{
  const f=file(track([0,144,36,61],[20,145,36,72],[30,36,98],[125,38,98]),track([7,144,36,72]))
  const bytes=f.bytes.slice()
  f.name='Private performance.mid'
  const roles=new Map([['1/36',{name:' Kick '}]])
  const report=Study.measure(f,{...grid,source:'  Player  '},roles)
  const rows=report.rows
  assert.deepEqual(rows.map(r=>[r.track,r.pitch,r.count,r.role]),[[1,36,3,'Kick'],[1,38,1,null],[2,36,1,null]])
  assert.equal(rows[0].channelCount,2)
  assert.ok(rows[0].caveats.includes('Multiple MIDI channels combined'))
  assert.equal(report.source,'Player')
  assert.doesNotMatch(JSON.stringify(report),/Private performance|"(bytes|notes|on|off|tick|velocity|channel)"\s*:/)
  assert.deepEqual(Midi.write(f,f.notes.map(n=>n.velocity)),bytes)
  assert.deepEqual(f.bytes,bytes)
})
test('straight and swung subdivisions stay distinct even when a row median hides the shift',()=>{
  const events=[]
  for(let i=0;i<12;i++)events.push([i?192:0,144,42,90],[288,42,70])
  const f=file(track(...events))
  const r=Study.measure(f,{...grid,subdivisions:2}).rows[0]
  near(r.medianBeatPercent,5)
  near(r.slots[0].medianBeatPercent,0)
  near(r.slots[1].medianBeatPercent,10)
  assert.equal(r.velocityContrast,20)
  assert.equal(r.confidence,'descriptive')
  assert.equal(r.slots[0].count,12)
})
test('invalid controls fail before reporting, coarse timing is flagged and exact zero is distinct from unknown',()=>{
  const f=file(track([0,144,42,90],[1,42,90]))
  for(const bad of [{unit:3},{subdivisions:0},{subdivisions:1.5},{subdivisions:17},{origin:NaN},{origin:-1e7},{source:'x'.repeat(121)}])
    assert.throws(()=>Study.measure(f,{...grid,...bad}))
  const r=Study.measure({...f,ppq:4},grid).rows[0]
  assert.equal(r.velocityContrast,0)
  assert.equal(r.spreadTicks,0)
  assert.ok(r.caveats.includes('Fewer than 8 ticks per cell'))
  assert.ok(r.caveats.some(c=>c.includes('quantized')))
})
