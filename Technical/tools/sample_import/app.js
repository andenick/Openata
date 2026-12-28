'use strict'
const el = id => document.getElementById(id)
const statusLine = (text, error = false) => {
  el('status').textContent = text
  el('status').className = error ? 'error' : ''
}
let revision = 0, sample, mapping, preview, cached
function clearSample() {
  revision++
  sample = mapping = cached = null
  const audio = el('listen')
  audio.onerror = null
  audio.pause()
  audio.removeAttribute('src')
  audio.load()
  if (preview) URL.revokeObjectURL(preview)
  preview = null
  el('name').textContent = 'Drop one WAV file here'
  el('choose').textContent = 'Choose WAV'
  el('info').hidden = el('audioNote').hidden = el('sfzNote').hidden = true
  el('rack').disabled = el('sfz').disabled = el('clear').disabled = true
  statusLine('Choose a recording you have permission to use. The original file stays untouched.')
}
function draw({peaks, cues, frames}) {
  const canvas = el('wave'), ctx = canvas.getContext('2d')
  const {width, height} = canvas
  ctx.clearRect(0, 0, width, height)
  ctx.fillStyle = '#556670'
  ctx.fillRect(0, height/2, width, 1)
  ctx.fillStyle = '#bdfa75'
  peaks.forEach((peak, i) => {
    const h = Math.min(1, peak) * (height - 6)
    ctx.fillRect(4*i, (height-h)/2, 3, h)
  })
  ctx.fillStyle = '#95c9ff'
  for (const cue of cues) ctx.fillRect(width*cue/frames, 0, 2, height)
}
async function choose(files) {
  clearSample()
  const rev = revision
  try {
    if (files.length !== 1) throw Error('Choose one WAV file at a time.')
    const file = files[0]
    if (file.size > Sample.limit) throw Error('Choose a WAV of 8 MiB or less.')
    statusLine('Checking the recording…')
    const buffer = await file.arrayBuffer()
    if (revision !== rev) return
    sample = Sample.clean(buffer)
    mapping = Sample.sfz(file.name)
    el('name').textContent = file.name
    el('info').hidden = false
    el('choose').textContent = 'Change WAV'
    const {rate, frames, channels, bits, format, cues, wav} = sample
    el('duration').textContent = (frames/rate).toFixed(3)+' s · '+(channels===1?'Mono':'Stereo')+' · '+rate+' Hz'
    el('format').textContent = format+' '+bits+'-bit · '+cues.length+' cue points'
    draw(sample)
    preview = URL.createObjectURL(new Blob([wav], {type:'audio/wav'}))
    el('listen').onerror = () => { if (rev === revision) el('audioNote').hidden = false }
    el('listen').src = preview
    el('rack').disabled = el('clear').disabled = false
    el('sfz').disabled = !mapping
    el('sfzNote').hidden = !!mapping
    statusLine('Ready to save · '+frames.toLocaleString()+' frames at the original sample rate.')
  } catch (e) {
    if (revision === rev) statusLine(e.message, true)
  }
}
function download(name, blob) {
  const link = document.createElement('a')
  link.href = URL.createObjectURL(blob)
  link.download = name
  link.click()
  setTimeout(() => URL.revokeObjectURL(link.href), 30000)
}
el('rack').onclick = async () => {
  const rev = revision
  el('rack').disabled = true
  statusLine('Packing the recording…')
  try {
    const result = cached || await Sample.rack(frame, sample.wav)
    if (rev !== revision) return
    cached = result
    download('Openata Sample.adg', result)
    statusLine('Rack prepared · '+Math.ceil(result.size/1024)+' KiB. Check your browser downloads.')
  } catch (e) {
    if (rev === revision) statusLine(e.message, true)
  } finally {
    if (rev === revision) el('rack').disabled = false
  }
}
el('sfz').onclick = () => download('Openata Sample.sfz', new Blob([mapping], {type:'text/plain'}))
el('clear').onclick = clearSample
el('choose').onclick = () => el('file').click()
el('file').onchange = e => {
  if (e.target.files.length) choose(e.target.files)
  e.target.value = ''
}
document.ondragover = e => {
  e.preventDefault()
  document.body.classList.add('drag')
}
document.ondragleave = e => { if (!e.relatedTarget) document.body.classList.remove('drag') }
document.ondrop = e => {
  e.preventDefault()
  document.body.classList.remove('drag')
  choose(e.dataTransfer.files)
}
