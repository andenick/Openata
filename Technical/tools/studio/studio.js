'use strict'
const $ = s=>document.querySelector(s)
function add(parent,tag,text) {
  const node=document.createElement(tag)
  node.textContent=text
  parent.append(node)
  return node
}
const warn=text=>{ $('#notice').textContent=text }
const sliders=[['accent','Accent',-32,32,12],['arc','Swell',-30,30,0],['ramp','Rise',-30,30,0],['amount','Mix %',0,100,80]]
for (const [id,name,min,max,value] of sliders) {
  const label=add($('#sliders'),'label',name)
  add(label,'output',value).htmlFor=id
  Object.assign(add(label,'input',''),{type:'range',min,max,value,id})
}
$('#choose').onclick=()=>$('#file').click()
function showGrid() {
  if(!$('#step').open)return
  const lanes=$('#lanes'), info=$('#layout')
  lanes.replaceChildren()
  if(!values){info.textContent='Check cycle and grouping.';return}
  const {track,pitch,cycle,origin,followMeter}=settings()
  if(followMeter && !clock.single) {
    info.textContent='The file changes meter or has gaps in its meter map. Choose Manual grid for a single fixed step layout.'
    return
  }
  const selected=previewNotes().filter(n=>(!track||n.track===track)&&(pitch===''||n.pitch===Number(pitch)))
  const report=Midi.layout(selected,cycle,Number($('#division').value),origin)
  if(!report){info.textContent='Choose a whole number of steps per cycle, up to 128.';return}
  info.textContent=report.rows.length?'Use size '+report.size+' and set each active row to '+report.steps+' steps per cycle.':'No notes in this selection.'
  for(const r of report.rows.slice(0,128))add(lanes,'div','Track / pitch '+r.key+'  ·  '+r.hits+' attacks  ·  '+r.offsets+' off grid  ·  '+r.collisions+' collisions')
  if(report.rows.length>128)add(lanes,'small','Showing 128 lanes. Choose a track for a smaller list.')
}
$('#division').onchange=showGrid
$('#step').ontoggle=showGrid
document.addEventListener('updated',showGrid)
let file,values,timing,section='dynamics'
let pendingRead=null
const config=Study.defaults()
const emptyPattern=$('#pattern').textContent
const drums = new Map(), lanes = new Map()
function numeric(id) {
  const input=$('#'+id)
  if (!input.value || !input.validity.valid) throw Error('Check '+input.closest('label').textContent.trim()+'.')
  return Number(input.value)
}
function download(name,body,type) {
  const a=document.createElement('a')
  a.href=URL.createObjectURL(new Blob([body],{type}))
  a.download=name
  a.click();setTimeout(()=>URL.revokeObjectURL(a.href),30000)
}
const saveJSON=(name,obj)=>download(name+'.json',JSON.stringify(obj,null,2),'application/json')
const basename=()=>file.name.replace(/\.midi?$/i,'')
const choices=(sel,current)=>{
  for (const unit of [1,2,4,8,16,32,64,128]) sel.add(new Option('1/'+unit,unit))
  sel.value=current
}
choices($('#unit'),4)
function laneName(n) { return 'Track '+n.track+' · '+n.pitch }
function previewNotes() {
  return file.notes.map((n,i)=>({...n,beat:n.beat+(timing.shifts[i]?timing.shifts[i]/file.ppq:0)}))
}
// MIDI time is authoritative for export. These choices only interpret it.
let clock
const followMeter=()=>$('#meterMode').value==='file'
const tempoOverride=()=>$('#tempoMode').value==='manual'?numeric('bpm'):null
const manualGrid=()=>({cycle:$('#cycle').value,unit:$('#unit').value,origin:$('#origin').value})
function readClock(){
  const {tempos=[],meters=[]}=file
  const first=meters.find(m=>m.unit), grid=first && {unit:first.unit,cycle:first.beats*4/first.unit,origin:0}
  const complete=!!first && first.tick===0 && meters.every(m=>m.unit)
  $('#clock').hidden=!!file.sample||!file.ppq
  $('#marks').replaceChildren()
  function list(title,events,format){
    const out=add($('#marks'),'div','')
    add(out,'b',title)
    if(!events.length || events[0].tick>0)add(out,'div','0 · Unknown')
    for(const e of events.slice(0,128))add(out,'div',decimal(e.tick/file.ppq)+' · '+format(e))
    if(events.length>128)add(out,'small','First 128 marks shown.')
    if(!events.length)return 'No '+title.toLowerCase()
    const labels=events.slice(0,3).map(format)
    if(events[0].tick>0)labels.unshift('Unknown')
    if(events.length>3)labels.push('… ('+events.length+' marks)')
    if(events.length>3 && events.some(e=>e.unit===null || e.quarterBpm===null))labels.push('includes unknown timing')
    return labels.join(' → ')
  }
  const rates=list('Tempo',tempos,e=>e.quarterBpm?decimal(e.quarterBpm)+' BPM':'Unknown')
  const signatures=list('Time signature',meters,e=>e.unit?e.beats+'/'+e.unit:'Unknown')
  const tempo=tempos[0]?.tick===0 ? tempos[0].quarterBpm : null
  const meterA=first && first.beats<=99 ? {groups:[first.beats],unit:first.unit,phase:0} : config.meters[0]
  const single=complete && meters.every(m=>m.unit===first.unit && m.beats===first.beats &&
    Number.isInteger(m.tick/(grid.cycle*file.ppq)))
  clock={grid,complete,single,tempo,seconds:Midi.duration(file),meterA,
    info:'MIDI · '+rates+' · '+signatures}
  $('#meterMode').options[0].disabled=!first
  $('#measureFollowLabel').hidden=!first
  $('#meterGroups0').value=meterA.groups.join('+')
  $('#meterUnit0').value=meterA.unit
  $('#meterPhase0').value=0
}
function showTempo(){
  const auto=$('#tempoMode').value==='file'
  $('#bpm').disabled=auto
  $('#bpm').value=auto?(clock.tempo?decimal(clock.tempo):''):clock.manualTempo
  const locked=followMeter() && clock.complete
  $('#mapInfo').textContent=clock.info+' · '+
    (locked?(clock.single?'One cycle per MIDI bar.':'Fields show the first bar. Changes follow the file.'):
      followMeter()?'Manual fields cover unknown meter intervals.':'Fixed manual grid.')+
    (auto?'':' Manual BPM affects the estimate and report only.')
}
function showClock(){
  showTempo()
  const locked=followMeter() && clock.complete
  const grid=locked?clock.grid:clock.manual
  for(const id of ['cycle','unit','origin']){
    $('#'+id).disabled=locked
    $('#'+id).value=grid[id]
  }
  syncMeasureGrid(followMeter())
}
function setClock(opts){
  clock.manual={cycle:opts.cycle,unit:opts.unit,origin:opts.origin}
  $('#meterMode').value=opts.followMeter && clock.grid?'file':'manual'
  $('#tempoMode').value=opts.manualBpm==null?'file':'manual'
  clock.manualTempo=opts.manualBpm??(clock.tempo && clock.tempo<=9999?decimal(clock.tempo):120)
  showClock()
}
function syncMeasureGrid(follow){
  $('#measureFollow').checked=follow
  const locked=follow && clock.complete
  for (const id of ['measureUnit','measureOrigin'])$('#'+id).disabled=locked
  $('#measureUnit').value=locked?clock.grid.unit:$('#unit').value
  $('#measureOrigin').value=locked?0:$('#origin').value
}
$('#meterMode').oninput=()=>{
  if(!$('#cycle').disabled)clock.manual=manualGrid()
  showClock();update();showMeasure()
}
$('#tempoMode').oninput=()=>{
  if(!$('#bpm').disabled)clock.manualTempo=$('#bpm').value
  showTempo();update();showMeasure()
}
$('#bpm').oninput=()=>{clock.manualTempo=$('#bpm').value;update();showMeasure()}
$('#measureFollow').onchange=()=>{syncMeasureGrid($('#measureFollow').checked);showMeasure()}

function openClip(clip) {
  file=clip
  $('#measureSource').value=''
  readClock()
  setClock({...config,...(clock.complete?clock.grid:{}),followMeter:true})
  $('#measureCells').value=4
  showExpression()
  drums.clear()
  lanes.clear()
  for (const n of file.notes) lanes.set(Midi.lane(n),n)
  drawDrums()
  for (const id of ['track','pitch']) {
    const sel=$('#'+id)
    sel.length=1
    for (const value of [...new Set(file.notes.map(n=>n[id]))].sort((a,b)=>a-b))
      sel.add(new Option((id==='track'?'Track ':'Pitch ')+value,value))
  }
  $('#source').textContent=file.name+' · '+file.notes.length.toLocaleString()+' attacks'+(file.ppq?' · '+file.ppq+' PPQ':'')
  update()
}
function settings() {
  return {followMeter:followMeter(),manualBpm:tempoOverride(),groups:Study.grouping($('#groups').value),cycle:numeric('cycle'),origin:numeric('origin'),
    unit:numeric('unit'),pitch:$('#pitch').value,track:Number($('#track').value),division:numeric('division'),
    lanes:[...drums.values()].map(d=>({...d,swing:numeric('swing-'+d.track+'-'+d.pitch),offset:numeric('offset-'+d.track+'-'+d.pitch),drift:numeric('drift-'+d.track+'-'+d.pitch)})),
    ...Object.fromEntries(sliders.map(([id])=>[id,Number($('#'+id).value)]))}
}
// The bars keep the whole clip in view. Summarize the actual track / pitch
// selection separately, retaining at most four individual attacks for text.
function showVoices(active,title,rows){
  $('#voiceKey').hidden=!active
  const label=$('#voiceText'),list=$('#voiceRows')
  if(label.textContent===title && list.textContent===rows.map(r=>r.text).join(''))return
  label.textContent=title
  list.replaceChildren()
  for(const r of rows) {
    const line=add(list,'div','')
    const split=r.text.lastIndexOf(' · ')+3
    line.append(r.text.slice(0,split))
    add(line,'span',r.text.slice(split))
    if(r.changed)line.className='changed'
  }
}
function draw() {
  if(section!=='dynamics')return
  const canvas=$('canvas'),w=canvas.clientWidth,h=canvas.clientHeight,ratio=window.devicePixelRatio||1
  canvas.width=w*ratio;canvas.height=h*ratio
  if(!values){showVoices(false,'Check controls to see the velocity preview.',[]);return}
  if(!w)return
  const ctx=canvas.getContext('2d');ctx.scale(ratio,ratio)
  const track=Number($('#track').value), pitch=$('#pitch').value, focus=!!track||pitch!==''
  // The 5.5 px circle has a 2 px outer stroke radius. Leave room for its
  // whole rim, the bottom tick labels and the widest bar at the first tick.
  const top=focus?10:0, axis=h-(focus?29:23), height=axis-top
  const left=focus?12:8, velocityY=value=>top+height*(1-value/128)
  const shifted=(n,i)=>n.beat+(timing.shifts[i]?timing.shifts[i]/file.ppq:0)
  let first=Infinity,last=-Infinity
  file.notes.forEach((n,i)=>{first=Math.min(first,n.beat,shifted(n,i));last=Math.max(last,n.beat,shifted(n,i))})
  const start=Math.floor(first),length=Math.max(1,Math.ceil(last+.125)-start)
  const step=Math.max(1,Math.ceil(length/(w/55))), xpos=t=>left+(t-start)*(w-left-14)/length
  ctx.font='12px system-ui';ctx.fillStyle='#9faeb4';ctx.strokeStyle='#394348'
  ctx.beginPath()
  for(let i=start;i<start+length;i+=step){
    const x=xpos(i)
    ctx.moveTo(x,top);ctx.lineTo(x,axis);ctx.fillText(String(i),x-3,h-4)
  }
  for(const level of [0,32,64,96,127]){
    const y=velocityY(level)
    ctx.moveTo(0,y);ctx.lineTo(w,y)
  }
  ctx.stroke()
  const width=Math.max(1,Math.min(18,w*.55/file.notes.length)), bars=new Map()
  let hits=0,lo=128,hi=0,loNext=128,hiNext=0
  const sample=[],examples=[]
  function describe(note,v,next){
    const channel=Number.isInteger(note.channel)?' · Channel '+note.channel:''
    const tick=Number.isInteger(note.tick)?' · Tick '+note.tick:''
    return {text:'Track '+note.track+' · Pitch '+note.pitch+channel+tick+' · '+v+' → '+next,changed:v!==next}
  }
  let changed=0
  // Each pixel column keeps just two peaks plus four extrema when filtered.
  function column(x){
    let row=bars.get(x)
    if(!row){row=focus?[0,0,128,0,128,0]:[0,0];bars.set(x,row)}
    return row
  }
  file.notes.forEach((note,i)=>{
    const x=Math.floor(xpos(note.beat)),y=Math.floor(xpos(shifted(note,i)))
    const a=column(x),b=column(y),v=note.velocity,next=values[i]
    a[0]=Math.max(a[0],v)
    b[1]=Math.max(b[1],next)
    if((track&&note.track!==track)||(pitch!==''&&note.pitch!==Number(pitch)))return
    if(focus){
      a[2]=Math.min(a[2],v);a[3]=Math.max(a[3],v)
      b[4]=Math.min(b[4],next);b[5]=Math.max(b[5],next)
    }
    lo=Math.min(lo,v);hi=Math.max(hi,v)
    loNext=Math.min(loNext,next);hiNext=Math.max(hiNext,next)
    if(v!==next){
      changed++
      // Include source channel and tick for simultaneous unisons. Never
      // build an unbounded list or allocate labels beyond the first two.
      if(examples.length<2)examples.push(describe(note,v,next))
    }
    if(++hits<=4)sample.push(describe(note,v,next))
  })
  ctx.strokeStyle='#bec9cf';ctx.fillStyle='#bdfa75'
  for(const [x,[a,b]] of bars) {
    ctx.fillRect(x-width/2,axis,width,-height*b/128)
    if(a)ctx.strokeRect(x-width/2-1,axis,width+2,-height*a/128)
  }
  if(focus){
    // Circle and diamond share the true time coordinate, even when equal.
    // The dark borders keep both markers visible over a bright peak.
    function mark(x,value,after){
      const y=velocityY(value)
      ctx.beginPath()
      if(after){
        ctx.moveTo(x,y-4);ctx.lineTo(x+4,y);ctx.lineTo(x,y+4);ctx.lineTo(x-4,y);ctx.closePath()
        ctx.fillStyle='#ffbb72';ctx.fill()
        ctx.strokeStyle='#10191d';ctx.lineWidth=1.5;ctx.stroke()
      }else{
        ctx.arc(x,y,5.5,0,2*Math.PI)
        ctx.strokeStyle='#10191d';ctx.lineWidth=4;ctx.stroke()
        ctx.strokeStyle='#95c9ff';ctx.lineWidth=2;ctx.stroke()
      }
    }
    for(const [x,bar] of bars){
      if(bar[3]){mark(x,bar[2],false);if(bar[3]!==bar[2])mark(x,bar[3],false)}
      if(bar[5]){mark(x,bar[4],true);if(bar[5]!==bar[4])mark(x,bar[5],true)}
    }
  }
  const range=(a,b)=>a===b?String(a):a+'–'+b
  const scope=(track?'Track '+track+' · ':'')+(pitch===''?'All pitches':'Pitch '+pitch)
  const counts=hits.toLocaleString()+(hits===1?' attack':' attacks')
  const summary=scope+' · '+counts+(hits?' · Original '+range(lo,hi)+' · Preview '+range(loNext,hiNext):'')
  const detail=hits>4?examples:hits>=2?sample:[]
  const changeLabel=changed.toLocaleString()+' changed'+(hits>4&&changed>2?' · First two changes shown':'')
  showVoices(focus&&hits>0,summary+' · '+changeLabel,detail)
}
function preview(next) {
  if(next.length!==file.notes.length||next.some(n=>!Number.isInteger(n)||n<1||n>127)) throw Error('Invalid velocity preview.')
  values=next
  const n=values.filter((v,i)=>v!==file.notes[i].velocity).length
  $('#stats').textContent=n.toLocaleString()+(n===1?' velocity changed':' velocities changed')+' · '+timing.moved.toLocaleString()+' moved · file peak '+values.reduce((a,b)=>Math.max(a,b),0)
  updateSave()
  drumStats();draw()
  document.dispatchEvent(new Event('updated'))
}
function update(){
  warn('')
  try{
    for(const [id] of sliders) $('output[for='+id+']').value=$('#'+id).value
    $('#duration').value='Unknown'
    const opts=settings()
    const seconds=opts.manualBpm===null?clock.seconds:Midi.duration(file,opts.manualBpm)
    if(seconds!==null)$('#duration').value=decimal(seconds)+' s'
    timing=Midi.groove(file,opts)
    preview(Midi.shape(file.notes,opts))
  }catch(e){
    values=timing=null
    $('#save').disabled=true
    $('#stats').textContent='Check controls'
    drumStats();draw();warn(e.message)
    document.dispatchEvent(new Event('updated'))
  }
}
function updateSave() {
  $('#save').disabled=!!pendingRead||!values||!file.bytes||!!file.sample
}
// File and recipe reads share one selection. An older completion must
// never replace the active clip, its settings or a more recent error.
function onSelection(id,read,apply) {
  $(id).onchange=async e=>{
    const input=e.target.files[0]
    if(!input)return
    e.target.value=''
    const request={id,clip:file}
    pendingRead=request
    updateSave()
    try {
      const data=await read(input)
      if(pendingRead===request && file===request.clip) apply(data,input.name)
    } catch(err) {
      if(pendingRead===request)warn(err.message)
    } finally {
      if(pendingRead===request){
        pendingRead=null
        updateSave()
      }
    }
  }
}
onSelection('#file',input=>{
  if(input.size>32*1024*1024)throw Error('File exceeds 32 MB.')
  return input.arrayBuffer()
},(data,name)=>openClip({...Midi.read(data),name}))
$('#save').onclick=()=>{
  try {
    if($('#save').disabled)return
    download(basename()+' - Dynamics.mid',Midi.write(file,values,settings()),'audio/midi')
  }catch(e){warn(e.message)}
}
function applyRecipe(s) {
  setClock(s)
  for(const id of ['track','pitch','division',...sliders.map(([id])=>id)]) $('#'+id).value=s[id]
  $('#groups').value=s.groups.join('+')
  $('#pattern').textContent=emptyPattern
  drums.clear()
  for (const d of s.lanes) drums.set(Midi.lane(d),{swing:50,...d})
  drawDrums()
  s.meters.forEach((m,i)=>{
    $('#meterGroups'+i).value=m.groups.join('+')
    $('#meterPhase'+i).value=m.phase
    $('#meterUnit'+i).value=m.unit
  })
  update()
}
$('#reset').onclick=()=>{
  if(pendingRead?.id==='#sideFile')pendingRead=null
  applyRecipe({...config,...(clock.complete?clock.grid:{}),amount:0,followMeter:true,meters:[clock.meterA,config.meters[1]]})
}
$('#loadRecipe').onclick=()=>$('#sideFile').click()
onSelection('#sideFile',input=>{
  if(input.size>128*1024)throw Error('Choose a recipe under 128 KB.')
  return input.text()
},(data,name)=>{
  const s=Study.recipe(data,file.notes,!!file.bytes)
  applyRecipe(s)
  $('#groove').open=!!s.lanes.length
  $('#pattern').textContent='Loaded '+name+'. '+(s.followMeter===undefined?'Older recipes use a fixed manual grid. ':
    s.followMeter && !clock.grid?'No MIDI meter was available. Using the stored manual grid. ':'')+'Review before saving.'
})
$('#exportRecipe').onclick=()=>{
  try {
    const recipe=Study.serialize({...settings(),meters:meters()})
    Study.recipe(JSON.stringify(recipe),file.notes,!!file.bytes)
    saveJSON(basename()+' - Dynamics',recipe)
  }catch(e){warn(e.message)}
}
for(const el of document.querySelectorAll('.fields input,.fields select:not(#drum)')) {
  if (!el.closest('#measure,#clock')) el.oninput=update
}
$('#groups').addEventListener('input',()=>{$('#pattern').textContent=emptyPattern})
window.addEventListener('resize',draw)

function drawDrums(){
  showMeasure()
  const list=$('#drumRows'), choose=$('#drum')
  list.replaceChildren()
  choose.length=0
  for (const [id,n] of lanes) if (!drums.has(id)) choose.add(new Option(laneName(n),id))
  choose.disabled=$('#addDrum').disabled=!file.bytes||!choose.length||drums.size>=128
  for (const [id,d] of drums) {
    const row=add(list,'div','')
    row.className='drum'
    const suffix='-'+d.track+'-'+d.pitch
    const name=add(add(row,'label',laneName(d)),'input','')
    Object.assign(name,{value:d.name,maxLength:40,placeholder:'Role name'})
    name.oninput=()=>{d.name=name.value; compare()}
    name.onchange=showMeasure
    const check=add(add(row,'label','Pin '),'input','')
    Object.assign(check,{type:'checkbox',checked:d.pin})
    check.onchange=()=>{d.pin=check.checked;drawDrums();update()}
    for (const [key,text,min,max] of [['offset','Offset %',-50,50],['drift','Drift ± %',0,25],['swing','Swing %',25,75]]){
      const input=add(add(row,'label',text),'input','')
      Object.assign(input,{type:'number',step:'any',min,max,value:d[key],disabled:d.pin,id:key+suffix})
      input.oninput=()=>{if(input.validity.valid&&input.value)d[key]=+input.value;update()}
    }
    add(row,'small','').id='stats'+suffix
    const remove=add(row,'button','Remove')
    remove.setAttribute('aria-label','Remove '+laneName(d))
    remove.onclick=()=>{drums.delete(id);drawDrums();update()}
  }
}
function drumStats(){
  $('#grooveStatus').textContent=drums.size?' · '+drums.size+' rows'+(timing?.blocked?' · '+timing.blocked+' held':''):''
  const signed=n=>(n>0?'+':'')+n
  for(const [id,d] of drums) {
    const s=timing?.summary.get(id)
    $('#stats-'+d.track+'-'+d.pitch).textContent=!s?'Check controls':d.pin?'Pinned':s.moved+' / '+s.hits+' moved · '+
      signed(s.low)+(s.low===s.high?'':' to '+signed(s.high))+' ticks'+(s.blocked?' · '+s.blocked+' held':'')
  }
  $('#limits').textContent=!file.bytes?'Open a MIDI file for drum timing.':!timing?.blocked?'':'Kept at original time · '+
    Object.entries(timing.reasons).map(([k,v])=>v+' for '+k).join(' · ')
}
$('#addDrum').onclick=()=>{
  const id=$('#drum').value, {track,pitch}=lanes.get(id)
  drums.set(id,{track,pitch,name:'',pin:false,offset:0,drift:0,swing:50})
  drawDrums();update()
}
$('#timingOnly').onclick=()=>{
  for(const id of ['accent','arc','ramp'])$('#'+id).value=0
  $('#amount').value=100
  update()
}

config.meters.forEach((meter,i)=>{
  const card=add($('#readings'),'div','')
  add(card,'h3','Meter '+(i?'B':'A'))
  const fields=add(card,'div','')
  fields.className='fields'
  const groups=add(add(fields,'label','Grouping'),'input','')
  Object.assign(groups,{id:'meterGroups'+i,value:meter.groups.join('+'),maxLength:255})
  const unit=add(add(fields,'label','Cell'),'select','')
  unit.id='meterUnit'+i
  choices(unit,meter.unit)
  const phase=add(add(fields,'label','Phase'),'input','')
  Object.assign(phase,{type:'number',min:0,max:127,id:'meterPhase'+i,value:meter.phase})
  fields.oninput=compare
  add(card,'div','').id='result'+i
})
function meters(){
  return [0,1].map(i=>({groups:Study.grouping($('#meterGroups'+i).value),unit:numeric('meterUnit'+i),phase:numeric('meterPhase'+i)}))
}
function compare(){
  if (!$('#compare').open)return
  $('#comparisonError').textContent=''
  $('#exportReport').disabled=true
  for (const i of [0,1]) $('#result'+i).replaceChildren()
  if(!values)return
  try {
    const notes=previewNotes(), origin=numeric('origin')
    const readings=meters().map(m=>Study.reading(notes,m,origin))
    readings.forEach((r,i)=>{
      const out=$('#result'+i)
      const chart=add(out,'div','')
      chart.className='pulses'
      const max=Math.max(...r.bins,1)
      let slot=0
      for(const group of r.meter.groups)for(let j=0;j<group;j++){
        const hits=r.bins[slot++],cell=add(chart,'span',hits||'·')
        if(!j)cell.className='edge'
        cell.title='Cell '+slot+' · '+hits+' attacks'
        cell.style.setProperty('--power',100*hits/max+'%')
      }
      add(out,'p',r.downbeats+' downbeat hits · '+r.accents+' group hits · '+r.offGrid+' off grid')
      add(out,'small',r.cycles+' cycles · '+(r.density*100).toFixed(1)+'% occupied · '+r.rests+' rests · '+r.together+' shared cells · '+r.handoffs+' handoffs')
      const roleTable=add(out,'div','')
      roleTable.className='roles'
      for(const row of r.roles.slice(0,128)) {
        const name=drums.get(row.id)?.name||'Track / pitch '+row.id
        add(roleTable,'div',name+' · '+row.hits+' hits · '+row.coincidences+' shared · '+row.handoffs+' handoffs')
      }
      if(r.roles.length>128)add(roleTable,'small','First 128 rows shown. Save the report for all rows.')
    })
    $('#exportReport').disabled=false
    $('#exportReport').onclick=()=>saveJSON(basename()+' - Meters',{
      format:'openata-meter-comparison',version:1,origin,readings,
      labels:Object.fromEntries([...drums].map(([id,d])=>[id,d.name])),
      method:'Quarter-note origin, phase in grid cells. Counts use nearest cells, handoffs require a different row in the next cell.'
    })
  }catch(e){$('#comparisonError').textContent=e.message}
}
$('#compare').ontoggle=compare
document.addEventListener('updated',compare)


// Read the imported performance only. The two grids can differ without changing a recipe.
choices($('#measureUnit'),4)
for (let count=1;count<=16;count++) $('#measureCells').add(new Option(count,count))
$('#measureCells').value=4
const decimal=n=>Number(n.toFixed(3)).toString()
const positionText=n=>n===0?'On grid':(Math.abs(n)<.001?'<0.001':decimal(Math.abs(n)))+'% '+(n<0?'early':'late')
const metric=(n,suffix='')=>n===null?'—':decimal(n)+suffix

function measureDetail(parent,row) {
  const tempo=row.tempoQuarterBpm
  const tempoText=tempoOverride()!==null ? decimal(tempoOverride())+' manual quarter notes/min' : tempo ? decimal(tempo.min)+(tempo.min===tempo.max?'':'–'+decimal(tempo.max))+
    ' quarter notes/min · known at '+row.tempoCount+' of '+row.count+' hits' : 'No known tempo at these hits'
  add(parent,'p','Median '+decimal(row.medianTicks)+' ticks · '+tempoText)
  if(row.caveats.length)add(parent,'p',row.caveats.join(' · ')).className='review'
  const table=add(parent,'table','')
  const heading=add(add(table,'thead',''),'tr','')
  for (const label of ['Slot','Hits','Median','Spread','Velocity','Contrast'])
    add(heading,'th',label).scope='col'
  const body=add(table,'tbody','')
  for (const s of row.slots) {
    const tr=add(body,'tr','')
    add(tr,'th',s.slot).scope='row'
    for (const v of [s.count,positionText(s.medianBeatPercent),metric(s.spreadBeatPercent,'%'),
      decimal(s.medianVelocity),metric(s.velocityContrast)]) add(tr,'td',v)
  }
  add(parent,'small','Only played slots are shown. Velocity is the median attack velocity.').className='slotNote'
}

function measureRow(parent,row,cells) {
  const card=add(parent,'details',''), summary=add(card,'summary','')
  const title=add(summary,'span','')
  add(title,'b',row.role||'Track '+row.track+' · Pitch '+row.pitch)
  add(title,'small',(row.role?'Track '+row.track+' · Pitch '+row.pitch+' · ':'')+
    row.count+(row.count===1?' hit':' hits')+' · 1/'+row.beatDenominator+' beat')
  const scale=add(summary,'span','')
  scale.className='offsetScale'
  scale.setAttribute('aria-hidden','true')
  // The scale spans half of one subdivision on either side of the grid line.
  const x=n=>(50+cells*n)+'%'
  if (row.spreadBeatPercent!==null) {
    const range=add(scale,'span','')
    range.style.left=x(row.lowerBeatPercent)
    range.style.width=cells*row.spreadBeatPercent+'%'
  }
  add(scale,'i','').style.left=x(row.medianBeatPercent)
  const position=add(summary,'span',positionText(row.medianBeatPercent))
  add(position,'small','Spread '+metric(row.spreadBeatPercent,'%'))
  const extra=add(summary,'span','Contrast '+metric(row.velocityContrast))
  const review=add(extra,'small',row.confidence==='review'?'Review timing':'By slot')
  if(row.confidence==='review') review.className='review'
  card.ontoggle=()=>{
    if (card.open && !card.querySelector('table')) measureDetail(add(card,'div',''),row)
  }
}

function showMeasure() {
  const panel=$('#measure'), out=$('#measured'), status=$('#measureGrid'), save=$('#saveMeasure')
  out.replaceChildren()
  save.disabled=true
  save.onclick=null
  if (!panel.open) return
  if (file.sample || !file.bytes) {
    status.textContent='Open a MIDI file to measure recorded timing.'
    return
  }
  try {
    const unit=numeric('measureUnit'), subdivisions=numeric('measureCells'), origin=numeric('measureOrigin')
    const report=Study.measure(file,{unit,subdivisions,origin,followMeter:$('#measureFollow').checked,manualBpm:tempoOverride()},drums)
    const {rows,grid}=report
    status.textContent=rows.length+(rows.length===1?' row':' rows')+' · '+(grid.cellTicks===null?'Multiple beat units':decimal(grid.cellTicks)+' ticks per cell')+' · '+file.ppq+' PPQ'+(grid.manualBpm===null?'':' · Manual BPM')
    const header=add(out,'div','')
    header.className='measureHeader'
    add(header,'span','Track / pitch')
    const axis=add(header,'span','')
    const extent=decimal(50/subdivisions)+'%'
    for(const label of ['−'+extent,'Grid','+'+extent])add(axis,'span',label)
    add(header,'span','Median timing')
    add(header,'span','Velocity')
    for(const r of rows.slice(0,128)) measureRow(out,r,subdivisions)
    if(rows.length>128)add(out,'small','Showing the first 128 rows. The report includes every row.')
    save.disabled=false
    save.onclick=()=>saveJSON('Groove report',{...report,source:$('#measureSource').value.trim()||null})
  } catch(e) {status.textContent=e.message}
}
$('#measure').ontoggle=showMeasure
for (const id of ['measureUnit','measureCells','measureOrigin']) $('#'+id).oninput=showMeasure
$('#copyBeat').onclick=()=>{
  syncMeasureGrid(followMeter())
  showMeasure()
}

function showExpression(){
  const out=$('#gestures'), button=$('#saveGestures')
  out.replaceChildren()
  button.disabled=true
  if(!$('#expression').open) return
  const rows=Midi.expression(file)
  if(!rows.length) {add(out,'p','Open a MIDI file to inspect its recorded channels.');return}
  for (const r of rows.slice(0,128)) {
    const line=add(out,'div','Track '+r.track+' · Channel '+r.channel+'  /  '+r.hits+' hits · '+r.peakKeys+' keys at once · '+
      r.pressure+' pressure · '+r.polyPressure+' per key · '+r.slide+' slide · '+r.bend+' bend · '+r.shared+' shared')
    if(r.shared) line.className='shared'
  }
  if(rows.length>128)add(out,'small','First 128 channels shown. Save the report for all channels.')
  button.disabled=false
  button.onclick=()=>saveJSON(basename()+' - Expression',{format:'openata-expression',version:1,rows})
}
$('#expression').ontoggle=showExpression

// Diagnostic grid with three distinct lanes. Run it through the same pair and timing checks as a file.
function sampleGrid(){
  const body=[]
  for (let i=0;i<32;i++){
    const p=[36,42,38,42][i%4]
    body.push(i?60:0,144,p,68+Math.round(23*Math.sin(i*.61)),60,128,p,0)
  }
  body.push(60,255,47,0)
  return Midi.read([77,84,104,100,0,0,0,6,0,0,0,1,1,224,77,84,114,107,0,0,body.length>>8,body.length&255,...body])
}
openClip({...sampleGrid(),name:'Test grid · open MIDI to save',sample:true})
