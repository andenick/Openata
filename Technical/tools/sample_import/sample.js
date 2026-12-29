// Local byte processing only. Match ct-core/src/media.rs without decoding through
// the browser's audio device, which could resample or downmix the input.
const Sample = (() => {
  const limit = 8 * 1024 * 1024
  const encoder = new TextEncoder()
  function clean(input) {
    if (input.byteLength > limit) throw Error('Choose a WAV of 8 MiB or less.')
    const b = input instanceof Uint8Array ? input : new Uint8Array(input)
    const view = new DataView(b.buffer, b.byteOffset, b.length)
    const u16 = i => view.getUint16(i, true), u32 = i => view.getUint32(i, true)
    const tag = i => String.fromCharCode(...b.subarray(i, i + 4))
    if (b.length < 12 || tag(0) !== 'RIFF' || tag(8) !== 'WAVE')
      throw Error('Choose an uncompressed RIFF WAV file.')
    const end = u32(4) + 8
    if (end < 12 || end > b.length) throw Error('The WAV header points outside the file.')
    let fmt, data, length
    const markers = []
    for (let i = 12; i < end;) {
      if (i + 8 > end) throw Error('Incomplete WAV chunk header.')
      const name = tag(i), n = u32(i + 4), start = i + 8
      if (start + n > end) throw Error('Incomplete WAV chunk.')
      if (name === 'fmt ') {
        if (fmt || n < 16) throw Error('Invalid or duplicate WAV format.')
        fmt = start
      } else if (name === 'data') {
        if (data) throw Error('Multiple audio chunks are unsupported.')
        data = start
        length = n
      } else if (name === 'cue ') {
        if (n < 4) throw Error('Incomplete WAV cue points.')
        const count = u32(start)
        if (count * 24 > n - 4) throw Error('Incomplete WAV cue points.')
        // Keep the earliest 63 unique positive offsets even across cue chunks.
        // Offsets beyond the recording sort last. Discard them once length is known.
        for (let k = 0; k < count; k++) {
          const offset = u32(start + 24 + k * 24)
          if (!offset || (markers.length === 63 && offset >= markers[62])) continue
          const at = markers.findIndex(x => x >= offset)
          if (at < 0) markers.push(offset)
          else if (markers[at] !== offset) markers.splice(at, 0, offset)
          if (markers.length > 63) markers.pop()
        }
      }
      i = start + n + (n & 1)
    }
    if (!fmt || !data) throw Error('Missing WAV format or audio data.')
    const kind = u16(fmt), channels = u16(fmt + 2), rate = u32(fmt + 4), bits = u16(fmt + 14)
    if (![1, 2].includes(channels) || rate < 1000 || rate > 384000 ||
        !(kind === 1 && [8, 16, 24, 32].includes(bits) || kind === 3 && bits === 32))
      throw Error('Use mono or stereo PCM 8, 16, 24 or 32-bit, or 32-bit float, at 1–384 kHz.')
    const width = bits / 8, stride = width * channels, frames = length / stride
    if (u16(fmt + 12) !== stride || !Number.isInteger(frames) || frames < 2 || frames > 3750000)
      throw Error('Check the frame alignment and choose between 2 and 3,750,000 frames.')
    // Float values must be finite. PCM24 uses a signed high byte. Peaks are display only.
    const peaks = new Float32Array(256)
    for (let i = 0; i < length; i += width) {
      const p = i + data
      const v = kind === 3 ? view.getFloat32(p, true)
        : bits === 8 ? (b[p] - 128) / 128
        : bits === 16 ? view.getInt16(p, true) / 32768
        : bits === 24 ? (u16(p) + view.getInt8(p + 2) * 65536) / 8388608
        : view.getInt32(p, true) / 2147483648
      if (!Number.isFinite(v)) throw Error('Invalid floating-point sample. Export a fresh WAV.')
      const bin = Math.floor(Math.floor(i / stride) * peaks.length / frames)
      peaks[bin] = Math.max(peaks[bin], Math.abs(v))
    }
    const cues = markers.filter(x => x < frames)
    const extra = cues.length ? 12 + cues.length * 24 : 0
    const wav = new Uint8Array(44 + extra + length + (length & 1))
    const out = new DataView(wav.buffer)
    const put = (i, v) => out.setUint32(i, v, true)
    const word = (i, text) => wav.set(encoder.encode(text), i)
    word(0, 'RIFF'); put(4, wav.length - 8); word(8, 'WAVEfmt '); put(16, 16)
    wav.set(b.subarray(fmt, fmt + 16), 20)
    put(28, rate * stride)
    if (extra) {
      word(36, 'cue '); put(40, extra - 8); put(44, cues.length)
      cues.forEach((frame, i) => {
        const at = 48 + i * 24
        put(at, i + 1); put(at + 4, frame); word(at + 8, 'data'); put(at + 20, frame)
      })
    }
    word(36 + extra, 'data'); put(40 + extra, length)
    wav.set(b.subarray(data, data + length), 44 + extra)
    return {wav, channels, rate, bits, frames, cues, peaks, format:kind === 3 ? 'Float' : 'PCM'}
  }

  // Two layers of hex. Lowercase WAV bytes in the JSON, uppercase JSON bytes in
  // the XML. Stream 80-column lines into gzip instead of making a giant DOM.
  const encoded = Array.from({length:256}, (_, n) => {
    const inner = n.toString(16).padStart(2, '0')
    return Array.from(inner, c => c.charCodeAt(0).toString(16).toUpperCase()).join('')
  })
  function* xml(frame, wav) {
    yield encoder.encode(frame.head + '\n')
    let carry = frame.prefix
    for (let i = 0; i < wav.length; i += 16384) {
      const end = Math.min(i + 16384, wav.length)
      let part = carry
      for (let j = i; j < end; j++) part += encoded[wav[j]]
      if (end === wav.length) part += '227D'  // closing quote and brace
      const cut = part.length - part.length % 80
      if (cut) yield encoder.encode(part.slice(0, cut).match(/.{80}/g).join('\n') + '\n')
      carry = part.slice(cut)
    }
    yield encoder.encode((carry ? carry + '\n' : '') + frame.tail)
  }
  async function rack(frame, wav) {
    if (typeof CompressionStream === 'undefined') throw Error('Use a recent browser with gzip support.')
    const chunks = xml(frame, wav)
    const source = new ReadableStream({
      pull(controller) {
        const next = chunks.next()
        if (next.done) controller.close()
        else controller.enqueue(next.value)
      }
    })
    return new Response(source.pipeThrough(new CompressionStream('gzip'))).blob()
  }
  function sfz(name) {
    // A single relative basename only. Never allow inserted opcodes or absolute paths.
    if (!/^[\p{L}\p{N}_()-][\p{L}\p{N}\p{M} _().-]*\.wav$/iu.test(name)) return null
    if (/^(?:con|prn|aux|nul|com[1-9¹²³]|lpt[1-9¹²³]) *\./i.test(name)) return null
    return '<region> lokey=0 hikey=127 pitch_keycenter=60 sample=' + name + '\n'
  }
  // All boundaries are sample frames, independent of channel count. Use the
  // native Sampler's equal-part rounding and its default first pad.
  function sliced(name, {frames, cues}, mode) {
    if (!sfz(name) || !Number.isSafeInteger(frames) || frames < 2 || frames > 3750000) return null
    let cuts
    if (mode === 'cues') {
      if (!Array.isArray(cues) || !cues.length || cues.length > 63) return null
      cuts = [0, ...cues, frames]
    } else {
      if (![4, 8, 16, 32, 64].includes(mode)) return null
      cuts = Array.from({length:mode+1}, (_,i) => Math.floor(i*frames/mode))
    }
    const regions = []
    for (let i=1; i<cuts.length; i++) {
      const start = cuts[i-1], stop = cuts[i]
      // SFZ end is inclusive. Some players treat end=0 as a silent region.
      if (!Number.isSafeInteger(stop) || stop-start < 2) return null
      regions.push('<region> key='+(35+i)+' offset='+start+' end='+(stop-1)+' loop_mode=one_shot sample='+name)
    }
    return {text:regions.join('\n')+'\n', cuts:cuts.slice(1,-1), last:35+regions.length}
  }
  return {limit, clean, rack, sfz, sliced}
})()
if (typeof module !== 'undefined') module.exports = Sample
