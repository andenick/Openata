// Manual session settings and descriptive measurements only. A recipe contains no MIDI events.
const Study = (() => {
  const units = [2,4,8,16,32]
  const defaults = () => ({
    groups:[3,3,2], cycle:4, origin:0, unit:4, pitch:'', track:0,
    accent:12, arc:0, ramp:0, amount:80, lanes:[], division:16,
    meters:[{groups:[2,2,2,2],unit:8,phase:0},{groups:[3,3,2],unit:8,phase:0}]
  })
  function sum(groups) { return groups.reduce((a,b)=>a+b,0) }
  function grouping(raw) {
    const groups = raw.trim().split('+').map(Number)
    if (!/^[1-9]\d?(\+[1-9]\d?)*$/.test(raw.trim()) || sum(groups)>128)
      throw Error('Enter positive groups adding up to 128 or less, such as 2+3+2.')
    return groups
  }
  const whole = (x,min,max) => Number.isInteger(x) && x>=min && x<=max
  const groupOK = g => Array.isArray(g) && g.length>0 && g.every(n=>whole(n,1,99)) && sum(g)<=128
  const keysOK = (x,keys) => x && typeof x==='object' && !Array.isArray(x) &&
    Object.keys(x).length===keys.length && keys.every(k=>Object.hasOwn(x,k))

  // Validate the whole file against the open clip before altering a single control.
  function recipe(text, notes, canMove=true) {
    const item=JSON.parse(text)
    if (!keysOK(item,['format','version','settings']) || item.format!=='openata-dynamics' || ![1,2].includes(item.version))
      throw Error('Choose an Openata Dynamics recipe, version 1 or 2.')
    const s=item.settings
    if (!keysOK(s,Object.keys(defaults())) || !groupOK(s.groups) || !Number.isFinite(s.cycle) ||
        s.cycle<.25 || s.cycle>1024 || !Number.isFinite(s.origin) || Math.abs(s.origin)>1000000 ||
        !units.includes(s.unit) || !whole(s.accent,-32,32) || !whole(s.arc,-30,30) || !whole(s.ramp,-30,30) ||
        !whole(s.amount,0,100) || !whole(s.track,0,65535) || ![4,8,12,16,24,32,48,64].includes(s.division) ||
        (s.pitch!=='' && (String(Number(s.pitch))!==s.pitch || !whole(Number(s.pitch),0,127))))
      throw Error('This recipe contains invalid controls.')
    if (!Array.isArray(s.meters) || s.meters.length!==2 || !s.meters.every(m=>
      keysOK(m,['groups','unit','phase']) && groupOK(m.groups) && units.includes(m.unit) && whole(m.phase,0,127)))
      throw Error('This recipe needs two valid meter readings.')
    if (!Array.isArray(s.lanes) || s.lanes.length>128) throw Error('Use up to 128 timing rows.')
    if (!canMove && s.lanes.length) throw Error('Open a MIDI file before loading drum timing.')
    if ((s.track || s.pitch!=='') && !notes.some(n=>(!s.track || n.track===s.track) && (s.pitch==='' || n.pitch===Number(s.pitch))))
      throw Error('The velocity selection in this recipe does not occur in this clip.')
    const available=new Set(notes.map(n=>n.track+'/'+n.pitch))
    for (const d of s.lanes) {
      const fields=['track','pitch','name','pin','offset','drift']
      if (item.version===2) fields.push('swing')
      if (!keysOK(d,fields) || (item.version===2 && (!Number.isFinite(d.swing) || d.swing<25 || d.swing>75)) || !whole(d.track,1,65535) || !whole(d.pitch,0,127) ||
          typeof d.name!=='string' || d.name.length>40 || /[\x00-\x1f]/.test(d.name) || typeof d.pin!=='boolean' ||
          !Number.isFinite(d.offset) || Math.abs(d.offset)>50 || !Number.isFinite(d.drift) || d.drift<0 || d.drift>25)
        throw Error('Invalid timing row in recipe.')
      if (!available.delete(d.track+'/'+d.pitch)) throw Error('A timing row is missing from this clip or repeated in the recipe.')
    }
    return s
  }
  function serialize(settings) {
    const swing=settings.lanes.some(d=>Object.hasOwn(d,'swing'))
    if (swing) settings={...settings,lanes:settings.lanes.map(d=>({swing:50,...d}))}
    return {format:'openata-dynamics',version:swing?2:1,settings}
  }

  // Fold only for display. Coincidences and handoffs must occur in the same performance,
  // never between two unrelated hits occupying the same phase in different cycles.
  function reading(notes, meter, origin=0) {
    const {groups,unit,phase}=meter, size=sum(groups)
    const boundaries=new Set(), bins=Array(size).fill(0), cells=new Map(), roles=new Map()
    let i=0, first=Infinity, last=-Infinity, offGrid=0, accents=0, downbeats=0
    for (const g of groups) {boundaries.add(i);i+=g}
    for (const n of notes) {
      const raw=(n.beat-origin)*unit/4-phase, cell=Math.round(raw)
      if (!Number.isSafeInteger(cell)) throw Error('The chosen meter exceeds the supported clip length.')
      const slot=((cell%size)+size)%size, cycle=Math.floor(cell/size)
      const id=n.track+'/'+n.pitch
      if (!roles.has(id)) roles.set(id,{id,hits:0,coincidences:0,handoffs:0})
      if (!cells.has(cell)) cells.set(cell,new Set())
      roles.get(id).hits++
      cells.get(cell).add(id)
      bins[slot]++
      if (Math.abs(raw-cell)>1e-6) offGrid++
      if (boundaries.has(slot)) accents++
      if (!slot) downbeats++
      first=Math.min(first,cycle)
      last=Math.max(last,cycle)
    }
    let together=0, handoffs=0
    for (const [cell,ids] of cells) {
      const next=cells.get(cell+1)
      if (ids.size>1) together++
      for (const id of ids) {
        const role=roles.get(id)
        if (ids.size>1) role.coincidences++
        if (next && !next.has(id)) {role.handoffs++; handoffs++}
      }
    }
    const cycles=notes.length ? last-first+1 : 0, total=cycles*size
    return {meter,cycles,hits:notes.length,bins,accents,downbeats,offGrid,occupied:cells.size,
      rests:total-cells.size,density:total?cells.size/total:0,together,handoffs,roles:[...roles.values()]}
  }
  const normalize = text => text.normalize('NFD').replace(/\p{M}/gu,'').toLowerCase().replace(/[-_]/g,' ')
  return {defaults,grouping,recipe,serialize,reading,normalize}
})()
if (typeof module !== 'undefined') module.exports = Study
