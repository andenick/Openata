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
let file,values,section='dynamics'
function openClip(clip) {
  file=clip
  for (const id of ['track','pitch']) {
    const sel=$('#'+id)
    sel.length=1
    for (const value of [...new Set(file.notes.map(n=>n[id]))].sort((a,b)=>a-b))
      sel.add(new Option((id==='track'?'Track ':'Pitch ')+value,value))
  }
  $('#source').textContent=file.name+' · '+file.notes.length.toLocaleString()+' attacks'
  update()
}
function settings() {
  const raw=$('#groups').value.trim(), cycle=Number($('#cycle').value)
  const groups=raw.split('+').map(Number)
  if (!/^[1-9]\d?(\+[1-9]\d?)*$/.test(raw) || groups.reduce((a,b)=>a+b,0)>128)
    throw Error('Enter positive groups adding up to 128 or less, such as 2+3+2.')
  if (!(cycle>=.25 && cycle<=1024)) throw Error('Choose a cycle of 0.25 to 1,024 quarter notes.')
  return {groups,cycle,pitch:$('#pitch').value,track:Number($('#track').value),
    ...Object.fromEntries(sliders.map(([id])=>[id,Number($('#'+id).value)]))}
}
function draw() {
  if(!values||section!=='dynamics') return
  const canvas=$('canvas'),w=canvas.clientWidth,h=canvas.clientHeight,ratio=window.devicePixelRatio||1
  canvas.width=w*ratio;canvas.height=h*ratio
  const ctx=canvas.getContext('2d');ctx.scale(ratio,ratio)
  const axis=h-23,start=Math.floor(file.notes[0].beat),length=Math.max(1,Math.ceil(file.notes.at(-1).beat+.125)-start)
  const step=Math.max(1,Math.ceil(length/(w/55))), xpos=t=>8+(t-start)*(w-22)/length
  ctx.font='12px system-ui';ctx.fillStyle='#9faeb4';ctx.strokeStyle='#394348'
  ctx.beginPath()
  for(let i=start;i<start+length;i+=step){
    const x=xpos(i)
    ctx.moveTo(x,0);ctx.lineTo(x,axis);ctx.fillText(String(i+1),x-3,h-4)
  }
  for(const level of [0,32,64,96,127]){
    const y=axis*(1-level/128)
    ctx.moveTo(0,y);ctx.lineTo(w,y)
  }
  ctx.stroke()
  const width=Math.max(1,Math.min(18,w*.55/file.notes.length)), bars=new Map()
  file.notes.forEach((note,i)=>{
    const x=Math.floor(xpos(note.beat)),[a,b]=bars.get(x)||[0,0]
    bars.set(x,[Math.max(a,note.velocity),Math.max(b,values[i])])
  })
  ctx.strokeStyle='#bec9cf';ctx.fillStyle='#bdfa75'
  for(const [x,[a,b]] of bars) {
    ctx.fillRect(x-width/2,axis,width,-axis*b/128)
    ctx.strokeRect(x-width/2-1,axis,width+2,-axis*a/128)
  }
}
function preview(next) {
  if(next.length!==file.notes.length||next.some(n=>!Number.isInteger(n)||n<1||n>127)) throw Error('Invalid velocity preview.')
  values=next
  const n=values.filter((v,i)=>v!==file.notes[i].velocity).length
  $('#stats').textContent=n.toLocaleString()+' changed · peak '+values.reduce((a,b)=>Math.max(a,b),0)
  $('#save').disabled=!file.bytes
  draw()
  document.dispatchEvent(new Event('updated'))
}
function update(){
  warn('')
  try{
    for(const [id] of sliders) $('output[for='+id+']').value=$('#'+id).value
    preview(Midi.shape(file.notes,settings()))
  }catch(e){values=null;$('#save').disabled=true;warn(e.message);document.dispatchEvent(new Event('updated'))}
}
$('#file').onchange=async e=>{
  const input=e.target.files[0]
  if(!input)return
  try{
    if(input.size>32*1024*1024) throw Error('File exceeds 32 MB.')
    openClip({...Midi.read(await input.arrayBuffer()),name:input.name})
  }catch(err){warn(err.message)}
  e.target.value=''
}
$('#save').onclick=()=>{
  const a=document.createElement('a')
  a.href=URL.createObjectURL(new Blob([Midi.write(file,values)],{type:'audio/midi'}))
  a.download=file.name.replace(/\.midi?$/i,'')+' - Dynamics.mid'
  a.click();setTimeout(()=>URL.revokeObjectURL(a.href),30000)
}
$('#reset').onclick=()=>{
  for(const [id,,, ,v] of sliders) $('#'+id).value=id==='amount'?0:v
  $('#pitch').value='';$('#track').value=0;$('#groups').value='3+3+2';$('#cycle').value=4
  $('#pattern').textContent='Group starts receive accents. The curve repeats once per cycle.'
  update()
}
for(const el of document.querySelectorAll('.fields input,.fields select')) el.oninput=update
window.addEventListener('resize',draw)
function tab(name){
  section=name;warn('')
  for(const b of document.querySelectorAll('nav button')) b.classList.toggle('on',b.dataset.tab===name)
  $('#library').hidden=name==='dynamics';$('#dynamics').hidden=name!=='dynamics'
  if(name==='dynamics'){draw();return}
  const r=name==='rhythms'
  $('#title').textContent=r?'Explore rhythms':'Find a sound'
  const s=$('#search'),f=$('#filter')
  s.value='';s.placeholder=r?'Place, name, instrument, feel or grouping…':'Preset, instrument, texture or tag…'
  f.length=0;f.add(new Option(r?'All families':'All plugins',''))
  for(const k of [...new Set(data[name].map(i=>r?i.family:i.plugin))].sort()) f.add(new Option(k,k))
  s.oninput=f.onchange=search
  search()
}
function search(){
  const r=section==='rhythms',terms=$('#search').value.trim().toLowerCase().split(/\s+/),filter=$('#filter').value
  const items=data[section].filter(x=>{
    if(filter&&filter!==(r?x.family:x.plugin))return false
    const text=[x.name,...(r?[x.people_or_place,x.countries,x.family,x.feel,x.other_names,x.roles,x.grouping.join('+')]:[x.plugin,x.target,x.group,x.tags,x.desc])].join(' ').toLowerCase()
    return terms.every(k=>text.includes(k))
  })
  $('#count').textContent=items.length.toLocaleString()+' matches'
  const results=$('#results');results.replaceChildren();results.scrollTop=0
  const article=$('article');article.replaceChildren()
  if(!items.length){add(article,'p','Try a different word or clear the filter.');return}
  for(const item of items){
    const b=add(results,'button',item.name)
    add(b,'small',r?item.grouping.join('+')+' · '+item.family:item.plugin+' · '+item.group)
    b.onclick=()=>{
      $('#results .on')?.classList.remove('on');b.classList.add('on')
      article.replaceChildren();article.scrollTop=0
      const row=(tag,text)=>add(article,tag,text)
      row('h2',item.name)
      if(!r){
        row('em',item.plugin+' / '+item.group+' · Rebuild destination · '+item.target)
        row('p',item.desc);row('small',item.tags.join(' · '))
        row('h3','Current controls')
        row('pre',Object.entries(item.values).map(([k,v])=>k+'   '+v).join('\n')||'See the plugin source for the settings.')
        if(item.movement){row('h3','Movement');row('pre',JSON.stringify(item.movement,null,2))}
        row('small','Native Openata settings. Other instruments may use different units or ranges.')
        return
      }
      row('em',item.people_or_place);row('p',item.what_it_is);row('p',item.feel)
      row('small',item.roles.join(' · '));row('p',item.care)
      row('h3','Grouping · '+item.grouping.join('+')+'   /   '+item.grid+' steps')
      row('small','Reported tempo range '+item.tempo.join(' · ')+' · '+item.certainty)
      if(item.usable){
        row('button','Use grouping in Dynamics →').onclick=()=>{
          $('#groups').value=item.grouping.join('+');$('#amount').value=80
          $('#pattern').textContent='Grouping from '+item.name+'. Set the cycle length to fit your performance. Only group accents are transferred.'
          tab('dynamics');update()
        }
      }else row('small',item.sacred?'Sacred context · reference only.':'Reference only · grouping or evidence needs review.')
      row('h3','Research sources')
      for(const s of item.sources){
        const p=row('p','')
        if(/^https?:\/\//i.test(s.url))Object.assign(add(p,'a',s.title),{href:s.url,target:'_blank',rel:'noopener noreferrer'})
        else add(p,'span',s.title)
        add(p,'small',s.how+' · '+s.gives)
      }
    }
  }
  results.firstChild.click()
}
document.querySelectorAll('nav button').forEach(b=>b.onclick=()=>tab(b.dataset.tab))
openClip({name:'Test grid · open MIDI to save',notes:Array.from({length:32},(_,i)=>({beat:i/4,pitch:60,velocity:68+Math.round(23*Math.sin(i*.61)),track:1}))})
$('#choose').onclick=()=>$('#file').click()
function showGrid() {
  if(!$('#step').open)return
  const lanes=$('#lanes'), info=$('#layout')
  lanes.replaceChildren()
  if(!values){info.textContent='Check cycle and grouping.';return}
  const {track,pitch,cycle}=settings()
  const selected=file.notes.filter(n=>(!track||n.track===track)&&(pitch===''||n.pitch===Number(pitch)))
  const report=Midi.layout(selected,cycle,Number($('#division').value))
  if(!report){info.textContent='Choose a whole number of steps per cycle, up to 128.';return}
  info.textContent=report.rows.length?'Use size '+report.size+' and set each active row to '+report.steps+' steps per cycle.':'No notes in this selection.'
  for(const r of report.rows.slice(0,128))add(lanes,'div','Track / pitch '+r.key+'  ·  '+r.hits+' attacks  ·  '+r.offsets+' off grid  ·  '+r.collisions+' collisions')
  if(report.rows.length>128)add(lanes,'small','Showing 128 lanes. Choose a track for a smaller list.')
}
$('#division').onchange=showGrid
$('#step').ontoggle=showGrid
document.addEventListener('updated',showGrid)
