// Manual session settings and descriptive measurements only. A recipe contains no MIDI events.
const Study = (() => {
  const units = [1,2,4,8,16,32,64,128]
  const validTempo = v=>v===null || (Number.isFinite(v) && v>=1 && v<=9999)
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
    if (!keysOK(item,['format','version','settings']) || item.format!=='openata-dynamics' || ![1,2,3].includes(item.version))
      throw Error('Choose an Openata Dynamics recipe, version 1, 2 or 3.')
    const s=item.settings
    const fields=Object.keys(defaults())
    if (item.version===3) {
      fields.push('followMeter','manualBpm')
      if (typeof s?.followMeter!=='boolean' || !validTempo(s.manualBpm))
        throw Error('Invalid meter or tempo source in recipe.')
    }
    if (!keysOK(s,fields) || !groupOK(s.groups) || !Number.isFinite(s.cycle) ||
        s.cycle<(item.version===3?1/32:.25) || s.cycle>1024 || !Number.isFinite(s.origin) || Math.abs(s.origin)>1000000 ||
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
      if (item.version>=2) fields.push('swing')
      if (!keysOK(d,fields) || (item.version>=2 && (!Number.isFinite(d.swing) || d.swing<25 || d.swing>75)) || !whole(d.track,1,65535) || !whole(d.pitch,0,127) ||
          typeof d.name!=='string' || d.name.length>40 || /[\x00-\x1f]/.test(d.name) || typeof d.pin!=='boolean' ||
          !Number.isFinite(d.offset) || Math.abs(d.offset)>50 || !Number.isFinite(d.drift) || d.drift<0 || d.drift>25)
        throw Error('Invalid timing row in recipe.')
      if (!available.delete(d.track+'/'+d.pitch)) throw Error('A timing row is missing from this clip or repeated in the recipe.')
    }
    return s
  }
  function serialize(settings) {
    const timing=Object.hasOwn(settings,'followMeter') || Object.hasOwn(settings,'manualBpm')
    const swing=timing || settings.lanes.some(d=>Object.hasOwn(d,'swing'))
    if (swing) settings={...settings,lanes:settings.lanes.map(d=>({swing:50,...d}))}
    return {format:'openata-dynamics',version:timing?3:swing?2:1,settings}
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
  // Linear interpolation between neighbouring order statistics, including for an
  // even number of observations. Work only on newly collected, sorted arrays.
  function percentile(values, fraction) {
    const index=(values.length-1)*fraction, left=Math.floor(index)
    return values[left]+(values[Math.ceil(index)]-values[left])*(index-left)
  }
  function distribution(hits, beatTicks) {
    const ascending=(a,b)=>a-b
    const offsets=hits.map(h=>h.offset).sort(ascending), velocities=hits.map(h=>h.velocity).sort(ascending)
    const n=hits.length, median=percentile(offsets,.5)
    const q1=percentile(offsets,.25), q3=percentile(offsets,.75)
    const percent=v=>v*100/beatTicks
    return {
      count:n, medianTicks:median, medianBeatPercent:percent(median),
      spreadTicks:n>1?q3-q1:null, spreadBeatPercent:n>1?percent(q3-q1):null,
      lowerBeatPercent:n>1?percent(q1):null, upperBeatPercent:n>1?percent(q3):null,
      medianVelocity:percentile(velocities,.5),
      velocityContrast:n>1?percentile(velocities,.9)-percentile(velocities,.1):null
    }
  }
  // MIDI.read returns attacks and explicit tempos in tick order. No preview shifts,
  // inferred drum names, path, song metadata or individual events enter this report.
  function measure(file, grid, roles=new Map()) {
    const {unit,subdivisions,origin,source='',followMeter=false,manualBpm=null}=grid
    if (!validTempo(manualBpm) || !units.includes(unit) || !whole(subdivisions,1,16) || !Number.isFinite(origin) ||
        Math.abs(origin)>1e6 || !whole(file.ppq,1,32767) || !file.notes.length ||
        typeof source!=='string' || source.length>120)
      throw Error('Check the beat, subdivision, origin and source label.')
    const {ppq,tempos=[]}=file
    const groups=new Map(), usedUnits=new Set(), origins=new Set()
    let next=0, tempo=null
    for (const n of file.notes) {
      while (next<tempos.length && tempos[next].tick<=n.tick) {
        const e=tempos[next++]
        tempo=e.quarterBpm
        while (next<tempos.length && tempos[next].tick===e.tick)
          if (tempos[next++].quarterBpm!==tempo) tempo=null
      }
      const beat=followMeter && n.meter || grid
      usedUnits.add(beat.unit)
      origins.add(beat.origin)
      const beatTicks=4*ppq/beat.unit, relative=n.tick-beat.origin*ppq
      // Multiplying first keeps exact ticks exact for subdivisions such as sevenths.
      const raw=relative*subdivisions/beatTicks
      if (!Number.isSafeInteger(Math.round(raw))) throw Error('Choose a shorter excerpt or fewer subdivisions.')
      // Halfway between two cells, assign to the later cell consistently, including pickups.
      const cell=Math.round(raw), slot=((cell%subdivisions)+subdivisions)%subdivisions
      const offset=Math.abs(raw-cell)<1e-9 ? 0 : relative-cell*beatTicks/subdivisions
      const id=n.track+'/'+n.pitch
      // A tick offset means different beat percentages after a denominator
      // change. Report separate rows instead of averaging unlike units.
      const key=id+'/'+beat.unit
      if (!groups.has(key)) groups.set(key,{track:n.track,pitch:n.pitch,unit:beat.unit,role:roles.get(id)?.name?.trim()||null,hits:[],channels:new Set()})
      const group=groups.get(key)
      group.channels.add(n.channel)
      group.hits.push({slot,offset,velocity:n.velocity,tempo:manualBpm??tempo})
    }
    const rows=[]
    for (const {track,pitch,unit,role,hits,channels} of groups.values()) {
      const beatTicks=4*ppq/unit, cellTicks=beatTicks/subdivisions
      let low=Infinity, high=0, known=0, nearBoundary=0
      const bySlot=new Map(), caveats=[]
      for (const h of hits) {
        if (!bySlot.has(h.slot)) bySlot.set(h.slot,[])
        bySlot.get(h.slot).push(h)
        if (h.tempo!==null) {
          low=Math.min(low,h.tempo);high=Math.max(high,h.tempo);known++
        }
        if (Math.abs(h.offset)>=.4*cellTicks-1e-9) nearBoundary++
      }
      if (hits.length<8) caveats.push('Fewer than 8 hits')
      if (cellTicks<8) caveats.push('Fewer than 8 ticks per cell')
      if (channels.size>1) caveats.push('Multiple MIDI channels combined')
      if (nearBoundary) caveats.push(nearBoundary+' close to a cell boundary')
      if (hits.every(h=>!h.offset)) caveats.push('All hits on grid, possibly quantized')
      const slots=[...bySlot].sort(([a],[b])=>a-b).map(([slot,items])=>({slot:slot+1,...distribution(items,beatTicks)}))
      rows.push({track,pitch,role,beatDenominator:unit,cellTicks,...distribution(hits,beatTicks),nearBoundary,channelCount:channels.size,
        tempoCount:known,tempoQuarterBpm:known?{min:low,max:high}:null,slots,
        confidence:caveats.length?'review':'descriptive',caveats})
    }
    rows.sort((a,b)=>a.track-b.track || a.pitch-b.pitch)
    const denominator=usedUnits.size===1?[...usedUnits][0]:null
    return {
      format:'openata-groove-measurement',version:1,source:source.trim()||null,ppq,
      grid:{beatDenominator:denominator,subdivisionsPerBeat:subdivisions,originQuarters:origins.size===1?[...origins][0]:null,
        cellTicks:denominator?4*ppq/denominator/subdivisions:null,followMeter,manualBpm},
      method:{
        reference:'Original MIDI attacks by track and pitch, all channels combined. Slot 1 starts each beat.',
        timing:'Nearest subdivision, ties to the later cell. Negative is early, positive is late. Percent uses the whole beat.',
        spread:'75th minus 25th percentile. Percentiles use linear interpolation at (count - 1) times the fraction.',
        velocityContrast:'90th minus 10th percentile of MIDI attack velocity. Spread and contrast are unknown for single hits.',
        tempo:manualBpm===null?'Quarter notes per minute at attacks with explicit, unambiguous tempo. Missing tempo stays unknown.':'Manual quarter notes per minute for all attacks. The original MIDI timing is unchanged.',
        confidence:'Descriptive only. Review flags are heuristics. A boundary warning means at least 40% of a cell from its centre. Repeats may be copies.'
      },rows
    }
  }
  const normalize = text => text.normalize('NFD').replace(/\p{M}/gu,'').toLowerCase().replace(/[-_]/g,' ')
  return {defaults,grouping,recipe,serialize,reading,measure,normalize}
})()
if (typeof module !== 'undefined') module.exports = Study
