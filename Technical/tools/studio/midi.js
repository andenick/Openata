// Standard MIDI 0/1. Velocity edits patch the input; only timing edits rebuild affected tracks.
const Midi = (() => {
  const lane = n => n.track + '/' + n.pitch
  const mod = (x,n) => ((x%n)+n)%n
  // SMF type 1 can carry marks in several tracks. Two different marks at
  // one tick make that interval unknown. Avoid choosing by track order.
  function timeline(marks, key, invalid) {
    marks.sort((a,b)=>a.tick-b.tick)
    const out=[]
    for (let i=0;i<marks.length;) {
      const mark=marks[i++]
      let conflict=false
      while (i<marks.length && marks[i].tick===mark.tick)
        if (key(marks[i++])!==key(mark)) conflict=true
      out.push(conflict?{tick:mark.tick,...invalid}:mark)
    }
    return out
  }
  function read(data) {
    const bytes = new Uint8Array(data), view = new DataView(bytes.buffer)
    if (bytes.length > 32 * 1024 * 1024) throw Error('Choose a MIDI file under 32 MB.')
    let i = 0, end = bytes.length
    const need = n => { if (i + n > end) throw Error('Truncated MIDI chunk.') }
    const get = () => { need(1); return bytes[i++] }
    const tag = () => String.fromCharCode(get(), get(), get(), get())
    const num = n => { need(n); i += n; return n === 4 ? view.getUint32(i-n) : view.getUint16(i-n) }
    function variable() {
      let x = 0
      for (let k = 0; k < 4; ++k) {
        const b = get()
        x = x * 128 + (b & 127)
        if (b < 128) return x
      }
      throw Error('MIDI number exceeds four bytes.')
    }
    if (tag() !== 'MThd') throw Error('Choose a standard MIDI file (.mid).')
    const header = num(4)
    if (header < 6) throw Error('Invalid MIDI header.')
    const format = num(2), tracks = num(2), ppq = num(2)
    if (format > 1 || !tracks || (format === 0 && tracks !== 1) || ppq === 0 || ppq > 32767)
      throw Error('Use a beat-based MIDI file of type 0 or 1.')
    i = 8 + header
    const notes = [], chunks = [], controls = new Map(), uncertain = new Set(), rates = [], signatures = []
    const packets = new Map()
    let count = 0
    for (let track = 1; track <= tracks; track++) {
      if (tag() !== 'MTrk') throw Error('Expected a MIDI track.')
      const size = num(4), events = [], held = new Map()
      need(size)
      end = i + size
      const chunk = {start:i, end, events}
      chunks.push(chunk)
      let time = 0, running = 0
      while (i < end) {
        // Bound memory even for controller-only files made of tiny events.
        if (++count > 500000) throw Error('Select an excerpt of up to 500,000 events.')
        time += variable()
        need(1)
        const start = i, status = bytes[i] >= 128 ? get() : running
        if (!status) throw Error('Missing channel status.')
        const event = {tick:time, start, status}
        events.push(event)
        if (status >= 240) {
          running = 0
          let meta
          if (status === 255) {
            meta = get()
            if (meta === 47) chunk.stop = time
          } else if (status !== 240 && status !== 247) throw Error('Unsupported system status.')
          const n = variable()
          need(n); i += n
          // A system message can span several F0/F7 packets. Preserve their
          // order relative to every channel, even when tracks are merged.
          if (status === 240 || status === 247) {
            const group=packets.get(time)
            if (!group) packets.set(time,{track,first:start,last:start})
            else {
              group.last=start
              if (group.track!==track) group.track=0
            }
          }
          // Retain explicit set-tempo events for analysis. A malformed event interrupts
          // the known tempo until a valid event arrives. Do not assume 120 BPM.
          if (meta === 81) {
            const us=n===3 ? bytes[i-3]*65536+bytes[i-2]*256+bytes[i-1] : 0
            rates.push({tick:time,quarterBpm:us ? 60000000/us : null})
          } else if (meta === 88) {
            // The denominator is a power of two. Keep unusual or incomplete
            // events in the source even when the editor cannot follow them.
            const valid=n===4 && bytes[i-4]>0 && bytes[i-3]<=7 && bytes[i-1]===8
            signatures.push({tick:time,beats:valid?bytes[i-4]:null,unit:valid?2**bytes[i-3]:null})
          }
          if (chunk.stop !== undefined && (n || i !== end)) throw Error('Invalid end-of-track event.')
        } else {
          running = status
          const cmd = status >> 4, pitch = get(), v = cmd === 12 || cmd === 13 ? 0 : get()
          if (pitch > 127 || v > 127) throw Error('Invalid MIDI data byte.')
          const channel = 1 + (status & 15), key = channel * 128 + pitch
          if (cmd === 9 && v > 0) {
            if (notes.length >= 100000) throw Error('Select an excerpt of up to 100,000 notes.')
            const note = {beat:time / ppq, pitch, velocity:v, channel, track, offset:i-1, tick:time, on:event, key}
            notes.push(note)
            if (held.has(key)) uncertain.add(key)
            held.set(key, note)
          } else if (cmd === 8 || cmd === 9) {
            if (held.has(key)) held.get(key).off = event
            else uncertain.add(key)
            held.delete(key)
          } else {
            if (!controls.has(channel)) controls.set(channel, [])
            controls.get(channel).push(time)
          }
        }
        event.end = i
      }
      for (const key of held.keys()) uncertain.add(key)
      if (chunk.stop === undefined) {
        chunk.stop=time
        chunk.implicitEnd=true
      }
      end = bytes.length
    }
    if (!notes.length) throw Error('No sounding note attacks found.')
    for (const times of controls.values()) times.sort((a,b)=>a-b)
    notes.sort((a,b)=>a.tick-b.tick)
    // An SMF player can merge tracks. Do not guess how it pairs overlapping copies of the same key.
    const last = new Map()
    for (const n of notes) {
      if (last.get(n.key)?.off?.tick > n.tick) uncertain.add(n.key)
      last.set(n.key,n)
    }
    const tempos=timeline(rates,e=>e.quarterBpm,{quarterBpm:null})
    const meters=timeline(signatures,e=>e.beats+'/'+e.unit,{beats:null,unit:null})
    // Attach one shared segment per original attack. This keeps repeated
    // previews linear and prevents a nudge across a bar from changing grids.
    let segment=null, next=0
    for (const n of notes) {
      while(next<meters.length && meters[next].tick<=n.tick) {
        const m=meters[next++]
        segment=m.unit?{origin:m.tick/ppq,cycle:m.beats*4/m.unit,unit:m.unit}:null
      }
      if (segment) n.meter=segment
    }
    const packetTicks=[...packets.keys()].sort((a,b)=>a-b)
    return {notes, bytes, ppq, tracks, chunks, controls, uncertain, tempos, meters, packets, packetTicks}
  }

  // Seconds to the final track end. A gap without an unambiguous tempo
  // makes the total unknown. No synthetic tempo is ever written to the file.
  function duration(file, manualBpm=null) {
    if (!file.chunks) return null
    const end=file.chunks.reduce((last,c)=>Math.max(last,c.stop),0)
    if (manualBpm!==null) return end/file.ppq*60/manualBpm
    let tick=0, bpm=null, seconds=0
    for (const mark of file.tempos) {
      if (mark.tick>tick && !bpm) return null
      if (bpm) seconds+=(mark.tick-tick)/file.ppq*60/bpm
      tick=mark.tick
      bpm=mark.quarterBpm
    }
    if (end===tick) return seconds
    return bpm?seconds+(end-tick)/file.ppq*60/bpm:null
  }

  // Measure the original performance per track and channel. A channel-wide message
  // is shared only if two different keys are down at the instant it arrives.
  function expression({chunks,bytes}) {
    if (!chunks || !bytes) return []
    const rows=[]
    chunks.forEach(({events},track)=>{
      const channels=new Map()
      for(const e of events) {
        const cmd=e.status>>4, channel=(e.status&15)+1
        if(cmd===15||cmd===12) continue
        const p=bytes[e.start+(bytes[e.start]>=128?1:0)], v=bytes[e.end-1]
        if(cmd===11 && ![74,120,123].includes(p)) continue
        if(!channels.has(channel)) {
          const row={track:track+1,channel,hits:0,peakKeys:0,pressure:0,polyPressure:0,slide:0,bend:0,shared:0}
          channels.set(channel,{row,keys:new Map()})
          rows.push(row)
        }
        const {row,keys}=channels.get(channel)
        if(cmd===8 || cmd===9) {
          if(cmd===9 && v>0) {
            keys.set(p,(keys.get(p)||0)+1)
            row.hits++
            row.peakKeys=Math.max(row.peakKeys,keys.size)
          } else {
            const held=keys.get(p)||0
            if (held>1) keys.set(p,held-1)
            else keys.delete(p)
          }
        } else if(cmd===11 && p!==74) keys.clear()
        else if(cmd===10) row.polyPressure++
        else {
          row[cmd===13?'pressure':cmd===14?'bend':'slide']++
          if(keys.size>1) row.shared++
        }
      }
    })
    return rows
  }

  // Keep attacks and releases on the same side of channel expression, program and pedal changes.
  function crosses(times, tick, shift, interior=false) {
    if (!times) return false
    const left = Math.min(tick,tick+shift)+(interior?1:0)
    const right = Math.max(tick,tick+shift)-(interior?1:0)
    let lo=0, hi=times.length
    while (lo<hi) {
      const mid = (hi+lo)>>1
      if (times[mid]<left) lo=mid+1
      else hi=mid
    }
    return times[lo]<=right
  }

  function crossesPacket(file, track, event, shift) {
    if (!file.packetTicks.length) return false
    const {tick,start}=event
    if (crosses(file.packetTicks,tick,shift,true)) return true
    // Equal ticks in one track retain byte order in retime(). Ties across
    // tracks have no reliable order. Keep these notes where they were.
    const from=file.packets.get(tick), to=file.packets.get(tick+shift)
    if (to && to.track!==track) return true
    if (!from) return false
    return from.track!==track || (shift>0 ? start<from.last : start>from.first)
  }

  // Drift is a deterministic function of the original position within the cycle.
  // Repeated notes at the same phase move by identical whole ticks, even after 128 loops.
  function groove(file, options) {
    const {notes,ppq} = file, shifts = new Int32Array(notes.length)
    const {lanes=[], amount} = options
    const edits = new Map(lanes.map(d=>[lane(d),d]))
    const reasons = {}, summary = new Map()
    for (const id of edits.keys()) summary.set(id,{hits:0,moved:0,low:Infinity,high:-Infinity,blocked:0})
    const result = {shifts,reasons,summary,moved:0,blocked:0}
    if (!lanes.length) return result
    if (!file.chunks || !ppq) throw Error('Open a MIDI file for drum timing.')
    const held = new Set()
    function block(i, reason) {
      if (held.has(i)) return
      shifts[i]=0
      held.add(i)
      reasons[reason]=(reasons[reason]||0)+1
      result.blocked++
    }
    for (let i=0;i<notes.length;i++) {
      const n=notes[i], d=edits.get(lane(n))
      if (!d || d.pin || !amount || !(d.offset || d.drift || (d.swing??50)!==50)) continue
      const {cycle,unit,origin=0}=options.followMeter && n.meter || options
      const phase = Math.round(mod(n.beat-origin,cycle)/cycle*1e6)%1e6
      const wave = Math.sin(phase*12.9898 + n.pitch*78.233 + n.track*39.425)*43758.5453
      // Linearly warp each half of a beat around its midpoint. The downbeat
      // stays fixed and existing microtiming is continuous through the turn.
      const t=mod((n.beat-origin)*unit/4,1)
      const swing=((d.swing??50)-50)*2*Math.min(t,1-t)
      const delta = (swing+d.offset+d.drift*(2*(wave-Math.floor(wave))-1))*amount*ppq*4/(unit*10000)
      const shift = Math.sign(delta)*Math.round(Math.abs(delta))
      if (!Number.isFinite(shift) || Math.abs(shift)>4*ppq) throw Error('Invalid timing offset.')
      if (!shift) continue
      const chunk=file.chunks[n.track-1]
      if (file.uncertain.has(n.key) || !n.off) block(i,'ambiguous or missing releases')
      else if (n.tick+shift<0 || n.off.tick+shift>chunk.stop || (chunk.implicitEnd && n.off.tick===chunk.stop))
        block(i,'track boundaries')
      else if (crossesPacket(file,n.track,n.on,shift) || crossesPacket(file,n.track,n.off,shift))
        block(i,'system messages')
      else if (crosses(file.controls.get(n.channel),n.tick,shift) || crosses(file.controls.get(n.channel),n.off.tick,shift))
        block(i,'controller changes')
      else shifts[i]=shift
    }
    // Reject collisions in both directions. Restoring one pair can invalidate its other neighbour.
    // Each note can revert at most once, so this work is bounded even on long chains of repeats.
    const last = new Map(), prev = [], next = [], pending = []
    notes.forEach((n,i)=>{
      if (last.has(n.key)) {
        prev[i]=last.get(n.key)
        next[prev[i]]=i
        pending.push(i)
      }
      last.set(n.key,i)
    })
    while (pending.length) {
      const b=pending.pop(), a=prev[b]
      if (!shifts[a] && !shifts[b]) continue
      const left=notes[a], right=notes[b]
      const gap=right.tick+shifts[b]-left.off.tick-shifts[a]
      if (gap>0 || (gap===0 && left.track===right.track)) continue
      if (shifts[a]) { block(a,'repeated notes'); if (prev[a]!==undefined) pending.push(a) }
      if (shifts[b]) { block(b,'repeated notes'); if (next[b]!==undefined) pending.push(next[b]) }
    }
    notes.forEach((n,i)=>{
      const r=summary.get(lane(n))
      if (!r) return
      r.hits++
      if (held.has(i)) r.blocked++
      if (shifts[i]) {r.moved++; result.moved++}
      r.low=Math.min(r.low,shifts[i])
      r.high=Math.max(r.high,shifts[i])
    })
    return result
  }

  function deltaLength(n) {
    if (!Number.isInteger(n) || n<0 || n>0x0fffffff) throw Error('Timing produces a MIDI gap larger than four bytes.')
    return n<128 ? 1 : n<16384 ? 2 : n<2097152 ? 3 : 4
  }
  function retime(chunk, changes, source) {
    const events=chunk.events.map(e=>({event:e,tick:e.tick+(changes.get(e)??0)}))
    events.sort((a,b)=>a.tick-b.tick || a.event.start-b.event.start)
    let size=0, last=0
    for (const {event:e,tick} of events) {
      size+=deltaLength(tick-last)+(e.end-e.start)+(source[e.start]<128?1:0)
      last=tick
    }
    const out=new Uint8Array(8+size)
    out.set([77,84,114,107])
    new DataView(out.buffer).setUint32(4,size)
    let pos=8
    last=0
    for (const {event:e,tick} of events) {
      const delta=tick-last
      for (let k=(deltaLength(delta)-1)*7;k>0;k-=7) out[pos++]=128|((delta>>>k)&127)
      out[pos++]=delta&127
      // Make implicit running status explicit. Events may have crossed another channel or meta event.
      if (source[e.start]<128) out[pos++]=e.status
      out.set(source.subarray(e.start,e.end),pos)
      pos+=e.end-e.start
      last=tick
    }
    return out
  }

  function write(file, values, options={}) {
    if (!file.bytes || values.length !== file.notes.length) throw Error('This preview has no matching file.')
    const result = file.bytes.slice(), changes = new Map(), tracks = new Set()
    const {shifts}=groove(file,options)
    for (let i=0;i<file.notes.length;i++) {
      const n=file.notes[i], v=values[i]
      if (!Number.isInteger(v) || v < 1 || v > 127) throw Error('Invalid velocity.')
      result[n.offset] = v
      if (shifts[i]) {
        changes.set(n.on,shifts[i]); changes.set(n.off,shifts[i]); tracks.add(n.track)
      }
    }
    if (!changes.size) return result
    const parts=[result.subarray(0,file.chunks[0].start-8)]
    file.chunks.forEach((chunk,i)=>{
      parts.push(tracks.has(i+1)?retime(chunk,changes,result):result.subarray(chunk.start-8,chunk.end))
    })
    parts.push(result.subarray(file.chunks.at(-1).end))
    const out=new Uint8Array(parts.reduce((sum,p)=>sum+p.length,0))
    let at=0
    for (const p of parts) {out.set(p,at);at+=p.length}
    return out
  }
  function shape(notes, options) {
    const {groups,accent,arc,ramp,amount,track,pitch,lanes=[]} = options
    const pinned = new Set(lanes.filter(d=>d.pin).map(lane))
    const total = groups.reduce((x,y)=>x+y,0), edges = new Set()
    let n = 0
    for (const g of groups) { edges.add(n); n+=g }
    return notes.map(note => {
      if ((track && track !== note.track) || (pitch !== '' && Number(pitch) !== note.pitch) || pinned.has(lane(note))) return note.velocity
      const {cycle,origin=0}=options.followMeter && note.meter || options
      const phase = mod(note.beat-origin,cycle)/cycle, step = phase * total
      const near = Math.round(step)
      const strong = Math.abs(step-near) < 0.1 && edges.has(near%total)
      const offset = (strong ? accent : -accent * 0.3) + arc * Math.sin(2*Math.PI*phase-Math.PI/2) + ramp * (phase * 2 - 1)
      return Math.max(1,Math.min(127,Math.round(note.velocity+offset*amount/100)))
    })
  }
  // Estimate a straight step layout. Never quantize or write the source.
  function layout(notes, cycle, division, origin=0) {
    if (!Number.isFinite(cycle) || cycle<=0 || ![4,8,12,16,24,32,48,64].includes(division))
      throw Error('Unsupported step rate.')
    const steps=cycle*division/4
    const size=[8,16,32,64,128].find(n=>n>=steps)
    if (!size || !Number.isInteger(steps)) return null
    const rows=new Map()
    for (const {track,pitch,beat} of notes) {
      const key=track+' / '+pitch
      if (!rows.has(key))rows.set(key,{key,used:new Set(),hits:0,offsets:0,collisions:0})
      const r=rows.get(key), raw=(beat-origin)*division/4, i=Math.round(raw)
      r.hits++
      if (Math.abs(raw-i)>1e-6) r.offsets++
      if (r.used.has(i)) r.collisions++
      r.used.add(i)
    }
    return {size,steps,rows:[...rows.values()]}
  }
  return {read,write,shape,layout,groove,lane,expression,duration}
})()
if (typeof module !== 'undefined') module.exports = Midi
