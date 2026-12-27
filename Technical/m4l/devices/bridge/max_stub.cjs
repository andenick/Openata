// Stands in for Node for Max: gives server.js a "max-api" that talks to the test over the process channel. Messages are atoms only.
'use strict'
const Module = require('module'), load = Module._load, handlers = {}
const atoms = a => { for (const x of a) if (typeof x !== 'string' && !(typeof x === 'number' && Number.isFinite(x))) throw new Error(`not an atom: ${typeof x}`); for (const x of a) if (typeof x === 'string' && Buffer.byteLength(x) > 32767) throw new Error('Max would cut this symbol'); return a }
const api = { outlet: async (...a) => { atoms(a); if (process.connected) process.send(a) }, addHandler: (n, f) => { handlers[n] = f }, post() {} }
Module._load = (name, ...rest) => name === 'max-api' ? api : load(name, ...rest)
process.on('message', ([n, ...a]) => { atoms(a); if (handlers[n]) handlers[n](...a) })
