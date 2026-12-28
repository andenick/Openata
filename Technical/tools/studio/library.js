const bookmarkKey = 'openata.studio.favourites.v1'
const favourites=new Set()
try{
  const stored=JSON.parse(localStorage.getItem(bookmarkKey)||'[]')
  const names=new Map(data.presets.map(p=>[p.plugin+'/'+p.name,p]))
  const aliases=new Map(data.presets.filter(p=>p.alias).map(p=>[p.alias,p]))
  for(const ref of stored){
    const item=aliases.get(ref.alias)||names.get(ref.name)
    if(item)favourites.add(item)
  }
}catch{ /* Local files can run without browser storage. */ }
function toggleFavourite(item) {
  if(favourites.has(item)) favourites.delete(item)
  else favourites.add(item)
  try{
    localStorage.setItem(bookmarkKey,JSON.stringify([...favourites].map(p=>({name:p.plugin+'/'+p.name,alias:p.alias}))))
  }catch{warn('Favourites are available in this tab only. Browser storage is unavailable.')}
}
const destination=$('#destination')
destination.add(new Option('All destinations',''))
for(const tool of [...new Set(data.presets.map(p=>p.target))].sort()) destination.add(new Option(tool,tool))
destination.onchange=search
$('#favourites').onclick=()=>{
  const active=$('#favourites').classList.toggle('on')
  $('#favourites').setAttribute('aria-pressed',String(active))
  search()
}
function tab(name){
  section=name;warn('')
  for(const b of document.querySelectorAll('nav button')) b.classList.toggle('on',b.dataset.tab===name)
  $('#library').hidden=name==='dynamics';$('#dynamics').hidden=name!=='dynamics'
  if(name==='dynamics'){draw();return}
  const r=name==='rhythms'
  destination.hidden=$('#favourites').hidden=r
  destination.value=''
  $('#favourites').classList.remove('on')
  $('#favourites').setAttribute('aria-pressed','false')
  $('#title').textContent=r?'Explore rhythms':'Find a sound'
  const s=$('#search'),f=$('#filter')
  s.value='';s.placeholder=r?'Place, name, instrument, feel or grouping…':'Preset, instrument, texture or tag…'
  f.length=0;f.add(new Option(r?'All families':'All plugins',''))
  for(const k of [...new Set(data[name].map(i=>r?i.family:i.plugin))].sort()) f.add(new Option(k,k))
  s.oninput=f.onchange=search
  search()
}
function search(){
  const r=section==='rhythms',terms=Study.normalize($('#search').value).trim().split(/\s+/),filter=$('#filter').value
  const saved=$('#favourites').classList.contains('on')
  const items=[], related=[]
  for(const x of data[section]){
    if(filter&&filter!==(r?x.family:x.plugin)) continue
    if(!r&&((destination.value&&x.target!==destination.value)||(saved&&!favourites.has(x)))) continue
    const text=Study.normalize([x.name,...(r?[x.people_or_place,x.countries,x.family,x.feel,x.other_names,x.roles,x.grouping.join('+')]:[x.plugin,x.target,x.group,x.tags,x.desc])].join(' '))
    if(terms.every(k=>text.includes(k))) items.push(x)
    else if(!r){
      const words=Study.normalize(data.words[x.target].join(' '))
      if(terms.every(k=>text.includes(k)||words.includes(k))) related.push(x)
    }
  }
  const direct=items.length
  items.push(...related)
  $('#count').textContent=items.length.toLocaleString()+' matches'
  const results=$('#results');results.replaceChildren();results.scrollTop=0
  const article=$('article');article.replaceChildren()
  if(!items.length){add(article,'p',saved?'No saved sounds match. Turn off Favourites and star a preset.':'Try a different word or clear the filter.');return}
  for(const [index,item] of items.entries()){
    const b=add(results,'button',item.name)
    add(b,'small',r?item.grouping.join('+')+' · '+item.family:item.plugin+' · '+item.group+(index>=direct?' · Tool keyword':''))
    if(!r)b.classList.toggle('star',favourites.has(item))
    b.onclick=()=>{
      $('#results .on')?.classList.remove('on');b.classList.add('on')
      article.replaceChildren();article.scrollTop=0
      const row=(tag,text)=>add(article,tag,text)
      row('h2',item.name)
      if(!r){
        row('em',item.plugin+' / '+item.group+' · Rebuild destination · '+item.target)
        row('p',item.desc);row('small',item.tags.join(' · '))
        const actions=row('div','')
        actions.className='actions'
        const star=add(actions,'button','')
        const display=()=>{
          star.textContent=favourites.has(item)?'★ Saved':'☆ Favourite'
          star.setAttribute('aria-pressed',String(favourites.has(item)))
          b.classList.toggle('star',favourites.has(item))
        }
        display()
        star.onclick=()=>{toggleFavourite(item);if(saved)search();else display()}
        add(actions,'button','Save settings ↓').onclick=()=>saveJSON(item.plugin+' - '+item.name.replace(/[^\p{L}\p{N} -]/gu,'_'),
          {format:'openata-source-preset',version:1,source:item,literalValuesOnly:true})
        if(item.levels){
          const {effect,normal,strong}=item.levels
          row('h3','Measured levels')
          const report=(label,reading)=>row('p',label+' · '+reading.lufs.toFixed(2)+' LUFS · '+reading.dbtp.toFixed(2)+' dBTP')
          report(effect?'Half input':'One key',normal)
          report(effect?'Full input':'Ten keys with pressure',strong)
          row('small','Four seconds at 48 kHz. '+(effect?'Decaying test tones and impulse.':'Keys held for one second, then released.')+' Other playing can peak higher.')
          if(Math.max(normal.dbtp,strong.dbtp)>-1)row('p','Less than 1 dB of peak headroom. Lower the track level before layering.')
        }
        row('h3','Current controls')
        row('pre',Object.entries(item.values).map(([k,v])=>k+'   '+v).join('\n')||'See the plugin source for the settings.')
        if(item.movement){row('h3','Movement');row('pre',JSON.stringify(item.movement,null,2))}
        row('small','Source settings include literal values only. Other instruments may use different units or ranges.')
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
        row('button','Compare as meter B →').onclick=()=>{
          $('#meterGroups1').value=item.grouping.join('+')
          tab('dynamics')
          $('#compare').open=true
          compare()
          $('#compare').scrollIntoView()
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
