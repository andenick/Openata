// Edit only attack velocities where they occur in the original byte stream.
// Track order, running status, expressive controllers, tempo and note-offs stay exact.
const Midi = (() => {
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
    const notes = []
    for (let track = 1; track <= tracks; track++) {
      if (tag() !== 'MTrk') throw Error('Expected a MIDI track.')
      const size = num(4)
      need(size)
      end = i + size
      let time = 0, running = 0
      while (i < end) {
        time += variable()
        need(1)
        const status = bytes[i] >= 128 ? get() : running
        if (!status) throw Error('Missing channel status.')
        if (status >= 240) {
          running = 0
          if (status === 255) get()
          else if (status !== 240 && status !== 247) throw Error('Unsupported system status.')
          const n = variable()
          need(n); i += n
          continue
        }
        running = status
        const cmd = status >> 4, pitch = get(), v = cmd === 12 || cmd === 13 ? 0 : get()
        if (pitch > 127 || v > 127) throw Error('Invalid MIDI data byte.')
        if (cmd === 9 && v > 0) {
          if (notes.length >= 100000) throw Error('Select an excerpt of up to 100,000 notes.')
          notes.push({beat: time / ppq, pitch, velocity:v, channel:1 + (status & 15), track, offset:i-1})
        }
      }
      end = bytes.length
    }
    if (!notes.length) throw Error('No sounding note attacks found.')
    return {notes:notes.sort((a,b)=>a.beat-b.beat), bytes, ppq, tracks}
  }
  function write(file, values) {
    if (!file.bytes || values.length !== file.notes.length) throw Error('This preview has no matching file.')
    const result = file.bytes.slice()
    values.forEach((v,i) => {
      if (!Number.isInteger(v) || v < 1 || v > 127) throw Error('Invalid velocity.')
      result[file.notes[i].offset] = v
    })
    return result
  }
  function shape(notes, options) {
    const {groups,cycle,accent,arc,ramp,amount,track,pitch} = options
    const total = groups.reduce((x,y)=>x+y,0), edges = new Set()
    let n = 0
    for (const g of groups) { edges.add(n); n+=g }
    return notes.map(note => {
      if ((track && track !== note.track) || (pitch !== '' && Number(pitch) !== note.pitch)) return note.velocity
      const phase = note.beat / cycle % 1, step = phase * total
      const near = Math.round(step)
      const strong = Math.abs(step-near) < 0.1 && edges.has(near%total)
      const offset = (strong ? accent : -accent * 0.3) + arc * Math.sin(2*Math.PI*phase-Math.PI/2) + ramp * (phase * 2 - 1)
      return Math.max(1,Math.min(127,Math.round(note.velocity+offset*amount/100)))
    })
  }
  // Estimate a straight, unshifted step layout. Never quantize or write the source.
  function layout(notes, cycle, division) {
    if (!Number.isFinite(cycle) || cycle<=0 || ![4,8,12,16,24,32,48,64].includes(division))
      throw Error('Unsupported step rate.')
    const steps=cycle*division/4
    const size=[8,16,32,64,128].find(n=>n>=steps)
    if (!size || !Number.isInteger(steps)) return null
    const rows=new Map()
    for (const {track,pitch,beat} of notes) {
      const key=track+' / '+pitch
      if (!rows.has(key))rows.set(key,{key,used:new Set(),hits:0,offsets:0,collisions:0})
      const r=rows.get(key), raw=beat*division/4, i=Math.round(raw)
      r.hits++
      if (Math.abs(raw-i)>1e-6) r.offsets++
      if (r.used.has(i)) r.collisions++
      r.used.add(i)
    }
    return {size,steps,rows:[...rows.values()]}
  }
  return {read,write,shape,layout}
})()
if (typeof module !== 'undefined') module.exports = Midi
