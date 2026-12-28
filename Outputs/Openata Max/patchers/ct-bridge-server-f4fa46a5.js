// Bridge's messenger. Runs in node.script while Access is Read or Control, and never otherwise.
//
// Agents reach it through a Unix socket, or a named pipe on Windows. There is no network port, so other computers and web pages
// have nothing to connect to. The socket's random name and a random token lie in a file that only this user can read. The lines
// are those of ct-bridge (Technical/crates/ct-bridge): one JSON object per line, "hello" with the token first.
// What a request may do is decided in logic.js, next to Live. Written for the Node versions that Max has shipped, 16 and later.
'use strict'
const Max = require('max-api'), net = require('net'), fs = require('fs'), path = require('path'), os = require('os'), crypto = require('crypto')

const PROTOCOL = [1, 1], VERSION = '1.0.0', WINDOWS = process.platform === 'win32'
const MAX_LINE = 256 * 1024, MAX_HELLO = 4096, MAX_CLIENTS = 4, MAX_WAITING = 16, HELLO_MS = 3000, ANSWER_MS = 20000
const RATE = 20, BURST = 40                                  // requests per second, and at once
let level = 0, port = null, opening = false, busy = null, count = 0
const clients = new Set(), queue = []

// ---- where we announce ourselves; the same folders as place.rs, one level down so that the plugins' own bridges are not confused
function folder() {
  const e = process.env, home = e.HOME || os.homedir()
  const run = e.COMMON_TONE_HOME ? path.join(e.COMMON_TONE_HOME, 'run') : WINDOWS ? path.join(e.LOCALAPPDATA || path.join(home, 'AppData', 'Local'), 'Common Tone', 'run') : path.join(home, '.common-tone', 'run')
  for (const d of [run, path.join(run, 'live')]) {
    fs.mkdirSync(d, { recursive: true, mode: 0o700 })
    const s = fs.lstatSync(d)
    if (!s.isDirectory()) throw new Error('the Common Tone folder is not a folder')
    if (!WINDOWS) {
      if (s.uid !== process.getuid()) throw new Error('the Common Tone folder belongs to another user')
      fs.chmodSync(d, 0o700)                                 // on Windows, %LOCALAPPDATA% admits only its owner already
    }
  }
  return path.join(run, 'live')
}
const address = (dir, stem) => WINDOWS ? `\\\\.\\pipe\\common-tone-live-${stem}` : path.join(dir, `${stem}.sock`)
const answers = where => new Promise(done => { const s = net.connect(where); const end = v => { s.destroy(); done(v) }; s.once('connect', () => end(true)); s.once('error', () => end(false)); s.setTimeout(1000, () => end(true)) })
const forget = (dir, stem) => { for (const f of [path.join(dir, `${stem}.json`), ...(WINDOWS ? [] : [address(dir, stem)])]) try { fs.unlinkSync(f) } catch { /* already gone */ } }

async function open() {
  if (port || opening) return
  opening = true
  try {
    if (/^(off|0)$/i.test(process.env.COMMON_TONE_AGENT || '')) throw new Error('COMMON_TONE_AGENT switches agents off on this computer')
    const dir = folder()
    for (const f of fs.readdirSync(dir)) {
      const stem = (/^([0-9a-f]{8,32})\.(json|sock)$/.exec(f) || [])[1]
      if (!stem) continue
      if (await answers(address(dir, stem))) throw new Error('another Bridge is already on. Use that one, or switch it off first')
      forget(dir, stem)                                      // left behind by a crash
    }
    const stem = crypto.randomBytes(WINDOWS ? 16 : 4).toString('hex'), token = crypto.randomBytes(32).toString('hex'), where = address(dir, stem)
    const server = net.createServer({ allowHalfOpen: false }, s => welcome(s, token))
    server.maxConnections = MAX_CLIENTS
    await new Promise((ok, no) => { server.once('error', no); server.listen({ path: where, readableAll: false, writableAll: false }, ok) })
    server.on('error', () => {})
    port = { server, dir, stem }
    if (!WINDOWS) fs.chmodSync(where, 0o600)
    const file = path.join(dir, `${stem}.json`), tmp = `${file}.new`
    fs.writeFileSync(tmp, JSON.stringify({ schema: 1, endpoint: WINDOWS ? path.win32.basename(where) : path.basename(where), token, pid: process.pid, protocol: PROTOCOL, started_ms: Date.now() }), { flag: 'wx', mode: 0o600 })
    fs.renameSync(tmp, file)                                 // nobody reads half a file
  } catch (e) { close(); say('n_failed', String(e.message).slice(0, 160)) } finally { opening = false }
  if (port && !level) close(true)                            // switched off while we were starting
}
function close(tell) {
  for (const c of clients) c.end()
  queue.length = 0
  if (busy) { clearTimeout(busy.timer); busy = null }
  if (port) { port.server.close(); forget(port.dir, port.stem); port = null }
  if (tell) say('n_closed')
}
const say = (...a) => Promise.resolve(Max.outlet(...a)).catch(() => {})

// ---- one connection
const clean = (s, max) => String(s).replace(/[\u0000-\u001f\u007f-\u009f\u200b-\u200f\u2028-\u202e\u2060-\u206f\ufeff]/g, '').trim().slice(0, max)
const plain = v => v !== null && typeof v === 'object' && !Array.isArray(v)
const digest = s => crypto.createHash('sha256').update(s).digest()
function welcome(socket, token) {
  let name = null, unread = [], size = 0, tokens = BURST, last = Date.now(), over = false
  const me = { waiting: 0, end() { over = true; clients.delete(me); clearTimeout(timer); socket.destroy(); for (let i = queue.length; i--;) if (queue[i].from === me) queue.splice(i, 1); if (!clients.size && port) say('n_client', '') } }
  const timer = setTimeout(() => { if (name === null) me.end() }, HELLO_MS)
  const send = v => { if (over) return; socket.write(JSON.stringify(v) + '\n'); if (socket.writableLength > 8 << 20) me.end() }
  const no = (id, code, message, retry_ms) => send({ id, error: { code, message, ...(retry_ms ? { retry_ms } : {}) } })
  const leave = () => { over = true; clients.delete(me); clearTimeout(timer); socket.end(); setTimeout(() => socket.destroy(), 200).unref(); if (name !== null && !clients.size && port) say('n_client', '') }
  clients.add(me)
  socket.on('error', () => me.end()); socket.on('close', () => { if (!over || clients.has(me)) me.end() })
  socket.on('data', b => {
    let from = 0, at
    while (!over && (at = b.indexOf(10, from)) >= 0) {
      const part = b.subarray(from, at); from = at + 1
      if (size + part.length > (name === null ? MAX_HELLO : MAX_LINE)) return tooLong()
      const l = Buffer.concat([...unread, part]); unread = []; size = 0
      line(l)
    }
    if (over) return
    if (from < b.length) { unread.push(Buffer.from(b.subarray(from))); size += b.length - from }
    if (size > (name === null ? MAX_HELLO : MAX_LINE)) tooLong()
    else if (unread.length > 256) unread = [Buffer.concat(unread)]
  })
  function tooLong() { if (name !== null) no(null, 'too_long', `A line may hold at most ${MAX_LINE} bytes.`); leave() }
  function line(bytes) {
    let q
    try { q = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(bytes)) } catch { q = null }
    if (!plain(q)) { no(null, 'bad_json', 'Every line must be one JSON object.'); if (name === null) leave(); return }
    const id = typeof q.id === 'number' || typeof q.id === 'string' && q.id.length <= 64 ? q.id : null, p = plain(q.params) ? q.params : {}
    if (name === null) {
      // One wrong token ends the connection: an honest client has read the right one.
      if (q.method !== 'hello' || typeof p.token !== 'string' || !crypto.timingSafeEqual(digest(p.token), digest(token))) { no(id, 'denied', 'Not allowed.'); return leave() }
      const v = Array.isArray(p.protocol) ? p.protocol.map(Number) : []
      if (!(v[0] <= PROTOCOL[1] && v[1] >= PROTOCOL[0])) { no(id, 'protocol', 'Bridge and the program that starts it are from different versions. Update both.'); return leave() }
      name = clean(p.client === undefined ? '' : p.client, 40) || 'Agent'; clearTimeout(timer); say('n_client', name)
      return send({ id, result: { protocol: PROTOCOL[1], version: VERSION, access: ['off', 'read', 'control'][level] } })
    }
    if (q.method === 'bye') return leave()
    if (q.method !== 'call') return no(id, 'unknown_method', 'Bridge knows hello, call and bye.')
    if (typeof p.tool !== 'string' || p.tool.length > 64 || !plain(p.args)) return no(id, 'bad_argument', 'call needs a tool name and an object with args.')
    const now = Date.now(); tokens = Math.min(BURST, tokens + (now - last) / 1000 * RATE); last = now
    if (tokens < 1) return no(id, 'rate_limited', `At most ${RATE} requests per second. Put more into one request.`, 1000)
    tokens--
    if (me.waiting >= MAX_WAITING) return no(id, 'busy', 'Too many requests are waiting. Wait for answers first.', 500)
    me.waiting++
    queue.push({ from: me, job: { tool: p.tool, args: p.args, client: name }, done(r) { me.waiting--; send({ id, ...r }) } })
    next()
  }
}

// ---- to Live and back, one request at a time. Max cuts symbols at 32767 characters, so long texts travel in pieces.
const ascii = s => s.replace(/[\u007f-\uffff]/g, c => '\\u' + c.charCodeAt(0).toString(16).padStart(4, '0'))
function next() {
  if (busy || !queue.length) return
  const q = queue.shift(), id = ++count, text = ascii(JSON.stringify(q.job)), n = Math.ceil(text.length / 16000)
  busy = { id, parts: [], done: q.done, timer: setTimeout(() => finish({ error: { code: 'timeout', message: 'Live did not answer in time. It may be busy or showing a dialog. The change may or may not have been made: read before you try again.' } }), ANSWER_MS) }
  for (let i = 0; i < n; i++) say('n_ask', id, i, n, 'c' + text.slice(i * 16000, (i + 1) * 16000))
}
function finish(r) { const b = busy; busy = null; clearTimeout(b.timer); b.done(r); setImmediate(next) }
Max.addHandler('answer', (id, i, n, piece) => {
  if (!busy || id !== busy.id) return                        // too late: that request has timed out
  busy.parts[i] = String(piece).slice(1)
  if (i < n - 1) return
  let r; try { r = JSON.parse(busy.parts.join('')) } catch { r = { error: { code: 'internal', message: 'Bridge lost part of the answer. Ask again.' } } }
  finish(r)
})
Max.addHandler('access', v => { level = v === 1 || v === 2 ? v : 0; if (level) open(); else if (!opening) close(true) })

process.on('exit', () => close())
for (const s of ['SIGTERM', 'SIGINT', 'SIGHUP']) process.on(s, () => process.exit(0))
process.on('uncaughtException', e => { close(); say('n_failed', `Bridge stopped: ${String(e && e.message).slice(0, 120)}`) })
say('n_up')
