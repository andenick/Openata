{
	"patcher": {
		"fileversion": 1,
		"appversion": {
			"major": 9,
			"minor": 1,
			"revision": 5,
			"architecture": "x64",
			"modernui": 1
		},
		"classnamespace": "box",
		"rect": [
			100,
			100,
			1500,
			800
		],
		"openrect": [
			0,
			0,
			428,
			169
		],
		"openrectmode": 0,
		"bglocked": 0,
		"openinpresentation": 1,
		"default_fontsize": 10,
		"default_fontface": 0,
		"default_fontname": "Ableton Sans Medium",
		"gridonopen": 1,
		"gridsize": [
			8,
			8
		],
		"gridsnaponopen": 1,
		"boxanimatetime": 500,
		"devicewidth": 428,
		"integercoordinates": 1,
		"description": "Lets an AI agent on this computer read the Live Set and, if you allow it, change it. Off until you switch it on. The sound is not touched.",
		"digest": "Lets an AI agent on this computer read the Live Set and, if you allow it, change it. Off until you switch it on. The sound is not touched.",
		"tags": "Common Tone Utility",
		"boxes": [
			{
				"box": {
					"id": "obj-1",
					"maxclass": "comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						20,
						10,
						700,
						20
					],
					"text": "Openata Agent Access, Common Tone. Lets an AI agent on this computer read the Live Set and, if you allow it, change it. Off until you switch it on. The sound is not touched. MIT OR Apache-2.0."
				}
			},
			{
				"box": {
					"id": "obj-2",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"bang",
						"int",
						"int"
					],
					"patching_rect": [
						20,
						40,
						117,
						22
					],
					"text": "live.thisdevice"
				}
			},
			{
				"box": {
					"id": "obj-3",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						160,
						40,
						82,
						22
					],
					"text": "live.banks"
				}
			},
			{
				"box": {
					"id": "obj-4",
					"maxclass": "v8ui",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1000,
						700,
						200,
						100
					],
					"border": 0,
					"filename": "ct-bridge-display-54ae2f6c.js",
					"ignoreclick": 1,
					"parameter_enable": 0,
					"varname": "display",
					"embed": 0,
					"textfile": {
						"filename": "ct-bridge-display-54ae2f6c.js",
						"flags": 0,
						"embed": 0,
						"autowatch": 1
					},
					"presentation": 1,
					"presentation_rect": [
						6,
						6,
						196,
						157
					]
				}
			},
			{
				"box": {
					"id": "obj-5",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 2,
					"outlettype": [
						"signal",
						"signal"
					],
					"patching_rect": [
						20,
						420,
						61,
						22
					],
					"text": "plugin~"
				}
			},
			{
				"box": {
					"id": "obj-6",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 2,
					"outlettype": [
						"signal",
						"signal"
					],
					"patching_rect": [
						20,
						640,
						68,
						22
					],
					"text": "plugout~"
				}
			},
			{
				"box": {
					"id": "obj-7",
					"maxclass": "v8.codebox",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						""
					],
					"patching_rect": [
						420,
						510,
						420,
						120
					],
					"code": "// Openata Agent Access, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.\nvar P = {\"access\": 0, \"reach\": 0, \"notes\": 1, \"devices\": 1, \"launch\": 1, \"create\": 1, \"protect\": 0, \"auto_off\": 2};\nvar TOOLS = [{\"name\":\"live_overview\",\"title\":\"Look at the Live Set\",\"writes\":false,\"destructive\":false,\"idempotent\":true,\"description\":\"Start here. Tempo, scale, tracks with their devices and session clips, scenes, what the user allows, and the last changes made by agents. Gives the handles the other tools need, such as track-12 or clip-45. A handle belongs to one thing until that thing is deleted or the Set is closed, even if tracks move.\",\"inputSchema\":{\"type\":\"object\",\"additionalProperties\":false,\"properties\":{\"tracks\":{\"type\":\"array\",\"minItems\":1,\"maxItems\":24,\"items\":{\"type\":\"string\",\"pattern\":\"^track-[0-9]{1,9}$\"},\"description\":\"Only these tracks; leave out for all\"},\"from_track\":{\"type\":\"integer\",\"minimum\":1,\"maximum\":1000,\"description\":\"Continue a long Set at this track number\"},\"from_scene\":{\"type\":\"integer\",\"minimum\":1,\"maximum\":10000,\"description\":\"Continue a long Set at this scene number\"}}}},{\"name\":\"live_selection\",\"title\":\"See what the user has selected\",\"writes\":false,\"destructive\":false,\"idempotent\":true,\"description\":\"The track, scene, clip, device and parameter the user has selected in Live right now. With a clip, includes current Set tempo and meter and the clip meter if available. Use it when they say \\\"this clip\\\" or \\\"this device\\\".\",\"inputSchema\":{\"type\":\"object\",\"additionalProperties\":false,\"properties\":{}}},{\"name\":\"live_get_notes\",\"title\":\"Read a MIDI clip\",\"writes\":false,\"destructive\":false,\"idempotent\":true,\"description\":\"The notes of a MIDI clip as rows [pitch, start, length, velocity], with a fifth number for a chance below 1. Pitch 60 is C3 in Live. Start and length are in quarter-note beats from the clip's own zero. Also returns version, which live_set_notes needs to replace notes.\",\"inputSchema\":{\"type\":\"object\",\"additionalProperties\":false,\"required\":[\"clip\"],\"properties\":{\"clip\":{\"type\":\"string\",\"pattern\":\"^clip-[0-9]{1,9}$\",\"description\":\"Handle from live_overview or live_selection\"},\"from\":{\"type\":\"number\",\"minimum\":-10000,\"maximum\":100000,\"description\":\"First beat; leave out for the whole clip\"},\"to\":{\"type\":\"number\",\"minimum\":-10000,\"maximum\":100000,\"description\":\"Beat to stop before\"}}}},{\"name\":\"live_set_notes\",\"title\":\"Write a MIDI clip\",\"writes\":true,\"destructive\":true,\"idempotent\":false,\"description\":\"Writes notes into an existing MIDI clip. add puts notes beside those that are there. replace makes the range from..to hold exactly the given notes; notes that stay the same are not touched, so read first and send back rows with your changes. The answer says how many notes really landed.\",\"inputSchema\":{\"type\":\"object\",\"additionalProperties\":false,\"required\":[\"clip\",\"mode\",\"notes\",\"reason\"],\"properties\":{\"clip\":{\"type\":\"string\",\"pattern\":\"^clip-[0-9]{1,9}$\",\"description\":\"Handle from live_overview or live_selection\"},\"mode\":{\"type\":\"string\",\"enum\":[\"add\",\"replace\"]},\"notes\":{\"type\":\"array\",\"maxItems\":1000,\"items\":{\"type\":\"array\",\"minItems\":4,\"maxItems\":5,\"items\":{\"type\":\"number\"}},\"description\":\"Rows [pitch 0-127, start beat, length in beats, velocity 1-127] and optionally a chance from 0 to 1\"},\"version\":{\"type\":\"string\",\"maxLength\":32,\"description\":\"From live_get_notes. Needed for replace, so that newer edits by the user are never overwritten\"},\"from\":{\"type\":\"number\",\"minimum\":-10000,\"maximum\":100000,\"description\":\"replace only: first beat of the range; leave out for the whole clip\"},\"to\":{\"type\":\"number\",\"minimum\":-10000,\"maximum\":100000,\"description\":\"replace only: beat to stop before\"},\"reason\":{\"type\":\"string\",\"minLength\":1,\"maxLength\":120,\"description\":\"What this change is for, in a few words. The user sees it\"},\"op_id\":{\"type\":\"string\",\"minLength\":1,\"maxLength\":64,\"description\":\"Any text of your own. Repeating a call with the same op_id changes nothing and returns the first answer\"}}}},{\"name\":\"live_get_device\",\"title\":\"Read a device or mixer\",\"writes\":false,\"destructive\":false,\"idempotent\":true,\"description\":\"Parameters of one device: name, current value as Live shows it, and range or choices. The volume, pan and sends of track-12 are the device mixer-12. Racks also list the devices inside. A plugin shows only the parameters in its Live panel; for Common Tone plugins use the ct_ tools of the common-tone server instead.\",\"inputSchema\":{\"type\":\"object\",\"additionalProperties\":false,\"required\":[\"device\"],\"properties\":{\"device\":{\"type\":\"string\",\"pattern\":\"^(device|mixer)-[0-9]{1,9}$\",\"description\":\"device-33 from live_overview, or mixer- and the number of a track\"},\"params\":{\"type\":\"array\",\"minItems\":1,\"maxItems\":64,\"items\":{\"type\":\"string\",\"minLength\":1,\"maxLength\":128},\"description\":\"Only these names; leave out for all\"},\"from\":{\"type\":\"integer\",\"minimum\":1,\"maximum\":10000,\"description\":\"Continue a long list at this parameter number\"}}}},{\"name\":\"live_set_device\",\"title\":\"Change a device or mixer\",\"writes\":true,\"destructive\":false,\"idempotent\":true,\"description\":\"Sets parameters of one device as one change. Give values as Live shows them: \\\"-6 dB\\\", \\\"2 kHz\\\", \\\"35 %\\\", or a choice by name. A bare number is Live's internal value. One bad entry means that nothing changes. The answer reports the value that landed.\",\"inputSchema\":{\"type\":\"object\",\"additionalProperties\":false,\"required\":[\"device\",\"changes\",\"reason\"],\"properties\":{\"device\":{\"type\":\"string\",\"pattern\":\"^(device|mixer)-[0-9]{1,9}$\",\"description\":\"device-33 from live_overview, or mixer- and the number of a track\"},\"changes\":{\"type\":\"array\",\"minItems\":1,\"maxItems\":64,\"items\":{\"type\":\"object\",\"additionalProperties\":false,\"required\":[\"name\",\"value\"],\"properties\":{\"name\":{\"type\":\"string\",\"minLength\":1,\"maxLength\":128,\"description\":\"Exact name from live_get_device\"},\"value\":{\"type\":[\"string\",\"number\",\"boolean\"],\"maxLength\":64,\"description\":\"Text with a unit, a choice, true or false, or an internal value\"}}}},\"reason\":{\"type\":\"string\",\"minLength\":1,\"maxLength\":120,\"description\":\"What this change is for, in a few words. The user sees it\"},\"op_id\":{\"type\":\"string\",\"minLength\":1,\"maxLength\":64,\"description\":\"Any text of your own. Repeating a call with the same op_id changes nothing and returns the first answer\"}}}},{\"name\":\"live_launch\",\"title\":\"Start and stop clips\",\"writes\":true,\"destructive\":false,\"idempotent\":false,\"description\":\"launch starts a clip or a scene; stop stops a clip, a track or, with target all, every clip. The user hears this at once or at the next launch point. It cannot be undone, only stopped again. While they perform, ask first.\",\"inputSchema\":{\"type\":\"object\",\"additionalProperties\":false,\"required\":[\"action\",\"target\",\"reason\"],\"properties\":{\"action\":{\"type\":\"string\",\"enum\":[\"launch\",\"stop\"]},\"target\":{\"type\":\"string\",\"pattern\":\"^((clip|scene|track)-[0-9]{1,9}|all)$\",\"description\":\"clip-, scene- or track- handle, or all\"},\"reason\":{\"type\":\"string\",\"minLength\":1,\"maxLength\":120,\"description\":\"Shown to the user\"},\"op_id\":{\"type\":\"string\",\"minLength\":1,\"maxLength\":64,\"description\":\"Any text of your own. Repeating a call with the same op_id changes nothing and returns the first answer\"}}}},{\"name\":\"live_create\",\"title\":\"Add a clip or a scene\",\"writes\":true,\"destructive\":false,\"idempotent\":false,\"description\":\"Adds an empty scene, or a MIDI clip in an empty slot, with its notes if you give them. It never replaces a clip.\",\"inputSchema\":{\"type\":\"object\",\"additionalProperties\":false,\"required\":[\"kind\",\"reason\"],\"properties\":{\"kind\":{\"type\":\"string\",\"enum\":[\"clip\",\"scene\"]},\"track\":{\"type\":\"string\",\"pattern\":\"^track-[0-9]{1,9}$\",\"description\":\"clip only: a MIDI track\"},\"scene\":{\"type\":\"string\",\"pattern\":\"^scene-[0-9]{1,9}$\",\"description\":\"clip: the row it goes in. scene: the new one comes after this one; leave out for the end\"},\"beats\":{\"type\":\"number\",\"minimum\":0.25,\"maximum\":1024,\"description\":\"clip only: length in quarter-note beats, default one bar\"},\"name\":{\"type\":\"string\",\"minLength\":1,\"maxLength\":64},\"notes\":{\"type\":\"array\",\"maxItems\":1000,\"items\":{\"type\":\"array\",\"minItems\":4,\"maxItems\":5,\"items\":{\"type\":\"number\"}},\"description\":\"clip only: rows as in live_set_notes\"},\"reason\":{\"type\":\"string\",\"minLength\":1,\"maxLength\":120,\"description\":\"What this change is for, in a few words. The user sees it\"},\"op_id\":{\"type\":\"string\",\"minLength\":1,\"maxLength\":64,\"description\":\"Any text of your own. Repeating a call with the same op_id changes nothing and returns the first answer\"}}}},{\"name\":\"live_undo\",\"title\":\"Take back an agent's change\",\"writes\":true,\"destructive\":false,\"idempotent\":false,\"description\":\"Takes back one change made through this server: the last one, or the one you name. Anything the user has edited since stays as it is and is listed under kept. The user can also press Undo in Live or on Push.\",\"inputSchema\":{\"type\":\"object\",\"additionalProperties\":false,\"properties\":{\"change\":{\"type\":\"string\",\"pattern\":\"^tx-[0-9]{1,9}$\",\"description\":\"From the answer of the change, or from live_overview\"},\"op_id\":{\"type\":\"string\",\"minLength\":1,\"maxLength\":64,\"description\":\"Any text of your own. Repeating a call with the same op_id changes nothing and returns the first answer\"}}}}];\nfunction param(id, value) { P[id] = value; changed(id, value); }\n// The part of Bridge that touches Live. Everything an agent asks for is checked here, right before it happens: the Access\n// switch, the other switches, and every argument. The socket (server.js) is only the messenger and is not trusted with any of it.\n// TOOLS comes from tools.json. Live works in its own low priority queue, one request at a time.\ninlets = 1; outlets = 3;           // to node.script, to the display, to the Access control\nvar LEVELS = [\"off\", \"read\", \"control\"], AUTO_OFF = [0, 15, 60, 240];\nvar MAX_TEXT = 128, MAX_READS = 1500, MAX_ROWS = 500, KEEP = 100, LOUDER = 12, FAR = 200000;\nvar ready = false, level = 0, link = \"off\", client = \"\", changes = [], counter = 0, ops = {}, opOrder = [], parts = null;\nvar settle = new Task(settled), patience = new Task(noAnswer), idle = new Task(timeUp), away = new Task(gone);\n\n// ---------------------------------------------------------------- the Access switch\n// A Set must never switch access on: not by its stored value, and not by automation or a macro. Only a person's hand does.\nfunction bang() { ready = false; level = 0; if (P.access) outlet(2, 0); settle.schedule(700); state(); }\nfunction settled() { if (P.access) outlet(2, 0); ready = true; }\nfunction enabled(on) { if (!on && P.access) outlet(2, 0); }     // the device's own on/off button also ends access\nfunction changed(id, value) {\n  if (id === \"access\") access(value); else if (id === \"auto_off\") used();\n}\nfunction access(wanted) {\n  if (!ready) return;\n  if (wanted > level) {\n    var no = steered();\n    if (no) { trouble(no); level = 0; outlet(2, 0); close(); return; }\n  }\n  if (wanted === level) return;\n  level = wanted;\n  if (!level) { close(); return; }\n  trouble(\"\");\n  used();\n  if (link === \"off\") { link = \"starting\"; patience.cancel(); patience.schedule(20000); outlet(0, \"script\", \"start\"); }\n  else if (link === \"on\") outlet(0, \"access\", level);\n  state();                          // while \"closing\", n_closed starts it again\n}\nfunction close() {\n  idle.cancel(); client = \"\";\n  if (link === \"on\") { link = \"closing\"; patience.cancel(); patience.schedule(3000); outlet(0, \"access\", 0); }\n  else if (link === \"starting\") { link = \"off\"; patience.cancel(); outlet(0, \"script\", \"stop\"); }\n  state();\n}\n// Is the Access parameter moved by the Set instead of a person?\nfunction steered() {\n  var me = at(\"this_device\"), all = ids(me, \"parameters\"), i, p, own = null;\n  if (!exists(me)) return \"Live is not ready yet. Try again.\";\n  for (i = 0; i < all.length; i++) { p = at(\"id \" + all[i]); if (text(p, \"name\") === \"Access\") { own = p; break; } }\n  if (!own) return \"\";\n  if (Number(one(own, \"automation_state\"))) return \"Access is automated in this Set. Delete that automation first.\";\n  if (!Number(one(own, \"is_enabled\"))) return \"Access is mapped to a macro. Remove that mapping first.\";\n  return \"\";\n}\nfunction used() { idle.cancel(); if (level && AUTO_OFF[P.auto_off]) idle.schedule(AUTO_OFF[P.auto_off] * 60000); }\nfunction timeUp() { trouble(\"Switched off after a quiet time.\"); outlet(2, 0); }\nfunction noAnswer() {\n  if (link === \"closing\") { link = \"off\"; outlet(0, \"script\", \"stop\"); if (level) { level = 0; access(P.access); } return; }\n  link = \"off\"; outlet(0, \"script\", \"stop\"); trouble(\"Node for Max did not start.\"); outlet(2, 0);\n}\n\n// ---------------------------------------------------------------- messages from server.js\nfunction n_up() { if (link !== \"starting\") return; patience.cancel(); link = \"on\"; outlet(0, \"access\", level); state(); }\nfunction n_closed() {\n  if (link !== \"closing\") return;\n  patience.cancel(); link = \"off\"; outlet(0, \"script\", \"stop\");\n  if (level) { var back = level; level = 0; access(back); } else state();\n}\nfunction n_failed(why) { trouble(clean(why, 160)); link = \"off\"; patience.cancel(); outlet(0, \"script\", \"stop\"); if (P.access) outlet(2, 0); else state(); }\n// Connections are short, so the name stays on the display for two minutes after the last one.\nfunction n_client(name) { if (name) client = clean(name, 40); away.cancel(); away.schedule(120000); state(); }\nfunction gone() { client = \"\"; state(); }\n// Requests arrive in pieces, because Max cuts long symbols. Each piece starts with a letter, so Max cannot take it for a number.\nfunction n_ask(id, i, n, piece) {\n  if (i === 0) parts = { id: id, text: \"\" };\n  if (!parts || parts.id !== id) return;\n  parts.text += String(piece).slice(1);\n  if (i < n - 1) return;\n  var job = parts.text, answer; parts = null;\n  try { answer = { result: work(JSON.parse(job)) }; }\n  catch (e) { answer = { error: e && e.code ? { code: e.code, message: e.message } : { code: \"internal\", message: \"Bridge failed while working on this, so read before you try again: \" + clean(e, 200) } }; }\n  var out = ascii(JSON.stringify(answer)), size = 16000, count = Math.ceil(out.length / size);\n  for (var k = 0; k < count; k++) outlet(0, \"answer\", id, k, count, \"c\" + out.substr(k * size, size));\n}\nfunction ascii(s) { return s.replace(/[\\u007f-\\uffff]/g, function (c) { return \"\\\\u\" + (\"000\" + c.charCodeAt(0).toString(16)).slice(-4); }); }\n\n// ---------------------------------------------------------------- one request\nfunction refuse(code, message) { throw { code: code, message: message }; }\nfunction work(job) {\n  if (!level) refuse(\"off\", \"The user has switched agent access off on Bridge. Only they can turn it on again.\");\n  var tool = null, a = job.args, key, old, answer;\n  for (var i = 0; i < TOOLS.length; i++) if (TOOLS[i].name === job.tool) tool = TOOLS[i];\n  if (!tool) refuse(\"unknown_tool\", \"Bridge has no tool \\\"\" + clean(job.tool, 64) + \"\\\". It has \" + TOOLS.map(function (t) { return t.name; }).join(\", \") + \". If the name looks right, update the Bridge device and its program together.\");\n  check(tool.inputSchema, a, \"\");\n  n_client(clean(job.client, 40) || \"Agent\");\n  used();\n  if (tool.writes && level < 2) refuse(\"read_only\", \"The user allows reading only. Ask them to turn Access to Control on Bridge.\");\n  key = a.op_id === undefined ? \"\" : \"op \" + a.op_id;\n  if (key && ops[key]) {\n    old = ops[key];\n    if (old.job !== job.tool + JSON.stringify(a)) refuse(\"op_reused\", \"This op_id was used for a different call. Choose a new one.\");\n    return old.answer;\n  }\n  answer = DO[tool.name](a);\n  if (key) { ops[key] = { job: job.tool + JSON.stringify(a), answer: answer }; opOrder.push(key); if (opOrder.length > KEEP) delete ops[opOrder.shift()]; }\n  return answer;\n}\nfunction may(id, name, what) { if (!P[id]) refuse(\"not_allowed\", \"The user has switched \" + name + \" off on Bridge, so agents may not \" + what + \". Ask them if you need it.\"); }\nfunction home() { return (/^live_set (?:tracks \\d+|return_tracks \\d+|master_track)/.exec(path(at(\"this_device\"))) || [\"\"])[0]; }\nfunction within(p) { if (P.reach === 1 && (p + \" \").indexOf(home() + \" \") !== 0) refuse(\"out_of_reach\", \"The user lets agents change only the track that Bridge is on (Reach is This Track).\"); }\n// The part of JSON Schema that tools.json uses.\nfunction check(s, v, where) {\n  var types = [].concat(s.type), at_ = where || \"The arguments\", kind = v === null ? \"null\" : Array.isArray(v) ? \"array\" : typeof v, k, ok = false;\n  for (k = 0; k < types.length; k++) if (types[k] === kind || types[k] === \"integer\" && kind === \"number\" && Math.floor(v) === v) ok = true;\n  if (!ok) refuse(\"bad_argument\", at_ + \" must be \" + types.join(\" or \") + \", not \" + kind + \".\");\n  if (kind === \"object\") {\n    for (k in v) if (!own(s.properties, k)) refuse(\"bad_argument\", \"There is no \\\"\" + clean(k, 40) + \"\\\"\" + (where ? \" in \" + where : \"\") + \". Known: \" + (Object.keys(s.properties).join(\", \") || \"nothing\") + \".\");\n    (s.required || []).forEach(function (r) { if (!own(v, r)) refuse(\"bad_argument\", (where ? where + \".\" : \"\") + r + \" is missing.\"); });\n    for (k in v) check(s.properties[k], v[k], (where ? where + \".\" : \"\") + k);\n  } else if (kind === \"array\") {\n    if (v.length < (s.minItems || 0) || v.length > s.maxItems) refuse(\"bad_argument\", at_ + \" has \" + v.length + \" entries; allowed are \" + (s.minItems || 0) + \" to \" + s.maxItems + \".\");\n    for (k = 0; k < v.length; k++) check(s.items, v[k], where + \"[\" + k + \"]\");\n  } else if (kind === \"string\") {\n    if (v.length > (s.maxLength || 200) || v.length < (s.minLength || 0)) refuse(\"bad_argument\", at_ + \" must have \" + (s.minLength || 0) + \" to \" + (s.maxLength || 200) + \" characters.\");\n    if (s.enum && s.enum.indexOf(v) < 0) refuse(\"bad_argument\", at_ + \" must be one of \" + s.enum.join(\", \") + \".\");\n    if (s.pattern && !new RegExp(s.pattern).test(v)) refuse(\"bad_argument\", at_ + \" is not a handle of the right kind. Copy one from live_overview, for example \" + sample(s.pattern) + \".\");\n  } else if (kind === \"number\" && !(v >= (s.minimum === undefined ? -1e9 : s.minimum) && v <= (s.maximum === undefined ? 1e9 : s.maximum))) refuse(\"bad_argument\", at_ + \" = \" + v + \" is outside \" + s.minimum + \" to \" + s.maximum + \".\");\n}\nfunction sample(pattern) { return /\\(?([a-z]+)/.exec(pattern)[1] + \"-12\"; }\nfunction own(o, k) { return Object.prototype.hasOwnProperty.call(o || {}, k); }\n// Names come from the project. They are shown as data: no control or direction characters, and not endless.\nfunction clean(s, max) { return String(s === undefined || s === null ? \"\" : s).replace(/[\\u0000-\\u001f\\u007f-\\u009f\\u200b-\\u200f\\u2028-\\u202e\\u2060-\\u206f\\ufeff]/g, \"\").trim().slice(0, max || MAX_TEXT); }\nfunction many(n, word) { return n + \" \" + word + (n === 1 ? \"\" : \"s\"); }\n// Some clip types or older Live versions may hide signature properties.\nfunction readMeter(o, into) {\n  try {\n    var beats = Number(one(o, \"signature_numerator\")), unit = Number(one(o, \"signature_denominator\"));\n    if (beats > 0 && beats <= 99 && beats % 1 === 0 && [1, 2, 4, 8, 16, 32, 64].indexOf(unit) >= 0) into.meter = beats + \"/\" + unit;\n  } catch (_) {}\n}\nfunction tidy(v) { return Math.round(v * 10000) / 10000; }\n\n// ---------------------------------------------------------------- Live objects\nfunction at(p) { return new LiveAPI(null, p); }\nfunction exists(o) { return Number(o.id) > 0; }\nfunction path(o) { return String(o.unquotedpath || o.path).replace(/\"/g, \"\"); }\nfunction one(o, k) { var v = o.get(k); return v !== null && typeof v === \"object\" ? v[0] : v; }\nfunction text(o, k) { return clean([].concat(o.get(k)).join(\" \")); }\nfunction flag(o, k) { return Number(one(o, k)) === 1; }\nfunction ids(o, k) { return [].concat(o.get(k) || []).filter(function (x) { return x !== \"id\" && Number(x) > 0; }); }\nvar PLACES = {\n  track: /^live_set (tracks \\d+|return_tracks \\d+|master_track)$/, scene: /^live_set scenes \\d+$/,\n  clip: /^live_set tracks \\d+ (clip_slots \\d+ clip|arrangement_clips \\d+)$/,\n  device: /^live_set (tracks \\d+|return_tracks \\d+|master_track) devices \\d+( (chains|return_chains) \\d+ devices \\d+)*$/\n};\n// A handle is a word and Live's own id, so it can go stale but never points to something else.\nfunction find(handle, kind) {\n  var o = at(\"id \" + handle.split(\"-\")[1]);\n  if (!exists(o)) refuse(\"gone\", \"There is no \" + handle + \" any more. It was deleted, or the handle is from another session. Call live_overview.\");\n  if (!PLACES[kind].test(path(o))) refuse(\"wrong_kind\", handle + \" is not a \" + kind + \" of this Set. Copy the handle from live_overview.\");\n  return o;\n}\nfunction number(p) { return Number(/(\\d+)$/.exec(p)[1]) + 1; }\n// One step in Live's undo history for one change, where this version of Live offers that to devices.\nfunction step(f) {\n  var s = at(\"live_set\"), can = String(s.info || \"\").indexOf(\"begin_undo_step\") >= 0;\n  if (can) s.call(\"begin_undo_step\");\n  try { return f(); } finally { if (can) s.call(\"end_undo_step\"); }\n}\n// undo is a function, or null for what nobody can take back, or false for an undo itself: Live can take that back, this list cannot.\nfunction remember(why, what, undo) {\n  var c = { id: \"tx-\" + (++counter), who: client, why: clean(why, 120), what: what, undo: undo, undone: false };\n  changes.push(c); if (changes.length > KEEP) changes.shift();\n  outlet(1, \"show\", \"last\", c.id, c.why, c.what, undo === null ? 0 : 1); state();\n  return c.id;\n}\n\n// ---------------------------------------------------------------- notes\nfunction midiClip(handle, write) {\n  var c = find(handle, \"clip\");\n  if (!flag(c, \"is_midi_clip\")) refuse(\"audio_clip\", handle + \" is an audio clip. It has no notes.\");\n  if (write) { within(path(c)); if (flag(c, \"is_recording\")) refuse(\"recording\", \"The user is recording into \" + handle + \". Wait until they stop.\"); }\n  return c;\n}\nfunction span(c) {\n  var n = function (k) { return Number(one(c, k)) || 0; }, from = Math.min(0, n(\"start_marker\"), n(\"loop_start\"));\n  return { from: from, to: Math.max(n(\"end_marker\"), n(\"loop_end\"), from + n(\"length\")) };\n}\n// All of them, also those behind the end of the clip: they are there when the user makes it longer.\nfunction readNotes(c) { requireNotesClip(c);\n  var got = c.call(\"get_notes_extended\", 0, 128, span(c).from, FAR), list;\n  try { list = (typeof got === \"string\" ? JSON.parse(got) : got).notes; } catch (e) { refuse(\"unreadable\", \"Live did not hand over the notes of this clip.\"); }\n  return [].concat(list || []).sort(function (a, b) { return a.start_time - b.start_time || a.pitch - b.pitch; });\n}\nfunction chance(n) { return n.probability === undefined ? 1 : n.probability; }\nfunction row(n) { var r = [n.pitch, tidy(n.start_time), tidy(n.duration), tidy(n.velocity)]; if (chance(n) < 1) r.push(tidy(chance(n))); return r; }\nfunction like(n, r) { return n.pitch === r[0] && near(n.start_time, r[1]) && near(n.duration, r[2]) && Math.abs(n.velocity - r[3]) < 0.01 && near(chance(n), r.length > 4 ? r[4] : 1); }\nfunction near(a, b) { return Math.abs(a - b) < 0.001; }\nfunction version(list) {\n  var s = list.map(function (n) { return row(n).join() + (n.mute ? \"m\" : \"\"); }).join(\";\"), h = 2166136261;\n  for (var i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 16777619);\n  return \"v\" + (h >>> 0).toString(16) + \"-\" + list.length;\n}\nfunction rows(given, first) {\n  given.forEach(function (r, i) {\n    var bad = Math.floor(r[0]) !== r[0] || r[0] < 0 || r[0] > 127 ? \"pitch \" + r[0] + \" must be a whole number from 0 to 127\" : !(r[1] >= first && r[1] <= FAR / 2) ? \"start \" + r[1] + \" must be from \" + tidy(first) + \" to \" + FAR / 2 :\n      !(r[2] >= 0.001 && r[2] <= 10000) ? \"length \" + r[2] + \" must be above 0 beats\" : !(r[3] >= 1 && r[3] <= 127) ? \"velocity \" + r[3] + \" must be from 1 to 127\" : r.length > 4 && !(r[4] >= 0 && r[4] <= 1) ? \"chance \" + r[4] + \" must be from 0 to 1\" : \"\";\n    if (bad) refuse(\"bad_note\", \"notes[\" + i + \"]: \" + bad + \". A row is [pitch, start, length, velocity]. Nothing was changed.\");\n  });\n  return given;\n}\n// Live shortens a note when another one starts on the same pitch. That would quietly change what the user has, so say no first.\nfunction noOverlap(fresh, there) {\n  var all = fresh.map(function (r, i) { return { p: r[0], a: r[1], b: r[1] + r[2], i: i }; }).concat(there.map(function (n) { return { p: n.pitch, a: n.start_time, b: n.start_time + n.duration, i: -1 }; }));\n  all.sort(function (x, y) { return x.p - y.p || x.a - y.a; });\n  for (var k = 1, last = all[0]; k < all.length; k++) {\n    var n = all[k];\n    if (n.p === last.p && n.a < last.b - 0.0005 && (n.i >= 0 || last.i >= 0)) {\n      var both = n.i >= 0 && last.i >= 0;\n      refuse(\"overlap\", \"notes[\" + (n.i >= 0 ? n.i : last.i) + \"] overlaps \" + (both ? \"notes[\" + last.i + \"]\" : \"a note already in the clip\") + \" on pitch \" + n.p + \" at beat \" + tidy(n.a) + \". Shorten or move it\" + (both ? \"\" : \", or use replace\") + \". Nothing was changed.\");\n    }\n    if (n.p !== last.p || n.b > last.b) last = n;\n  }\n}\nfunction toLive(r) { var n = { pitch: r[0], start_time: r[1], duration: r[2], velocity: r[3] }; if (r.length > 4) n.probability = r[4]; return n; }\nfunction put(c, list) { requireNotesClip(c); if (list.length) c.call(\"add_new_notes\", { notes: list }); }\nfunction takeOut(c, list) { requireNotesClip(c);\n  if (!list.length) return;\n  c.call.apply(c, [\"remove_notes_by_id\"].concat(list.map(function (n) { return n.note_id; })));\n  var gone = {}; list.forEach(function (n) { gone[n.note_id] = true; });\n  if (readNotes(c).some(function (n) { return gone[n.note_id]; })) refuse(\"not_landed\", \"Live did not remove the old notes, so no new ones were written. Read the clip again.\");\n}\nfunction landed(c, fresh) { var now = readNotes(c), left = now.slice(), n = 0; fresh.forEach(function (r) { for (var i = 0; i < left.length; i++) if (like(left[i], r)) { left.splice(i, 1); n++; return; } }); return { n: n, now: now }; }\nfunction takeBackNotes(handle, added, removed) {\n  return function () {\n    var c, kept = [], out = [], back = [], now;\n    may(\"notes\", \"Notes\", \"write notes\");\n    c = midiClip(handle, true); now = readNotes(c);\n    added.forEach(function (r) { for (var i = 0; i < now.length; i++) if (like(now[i], r)) { out.push(now[i]); now.splice(i, 1); return; } kept.push(\"note \" + r[0] + \" at beat \" + r[1] + \": changed since\"); });\n    removed.forEach(function (n) {\n      var free = !now.some(function (m) { return m.pitch === n.pitch && m.start_time < n.start_time + n.duration - 0.0005 && n.start_time < m.start_time + m.duration - 0.0005; });\n      if (free) { var copy = {}, k; for (k in n) if (k !== \"note_id\") copy[k] = n[k]; back.push(copy); } else kept.push(\"note \" + n.pitch + \" at beat \" + tidy(n.start_time) + \": something else is there now\");\n    });\n    takeOut(c, out); put(c, back);\n    return { done: out.length + back.length, what: many(out.length, \"note\") + \" taken out, \" + back.length + \" put back in \" + handle, kept: kept };\n  };\n}\nfunction silent(c, fresh) {\n  var end = Number(one(c, flag(c, \"looping\") ? \"loop_end\" : \"end_marker\")), n = fresh.filter(function (r) { return r[1] >= end; }).length;\n  return n ? n + \" of the notes start after the clip ends at beat \" + tidy(end) + \" and will not sound.\" : undefined;\n}\n\n// ---------------------------------------------------------------- parameters\nfunction unit(p, v) { return clean([].concat(p.call(\"str_for_value\", v)).join(\" \"), 40); }\n// \"-6.0 dB\" -> { n: -6, u: \"db\" }. Kilohertz and seconds become hertz and milliseconds, so that \"2 kHz\" finds \"2000 Hz\".\nfunction measure(s) {\n  s = String(s).trim();\n  var pan = /^(\\d+(?:\\.\\d+)?)\\s*([lr])$/i.exec(s), m;\n  if (pan) return { n: Number(pan[1]) * (/l/i.test(pan[2]) ? -1 : 1), u: \"pan\" };\n  if (/^c(entre|enter)?$/i.test(s)) return { n: 0, u: \"pan\" };\n  m = /^([+\\-\\u2212]?)\\s*(inf|\\u221e|\\d+(?:\\.\\d+)?|\\.\\d+)\\s*([^\\d\\s]{0,8})$/i.exec(s);\n  if (!m) return null;\n  var n = (/^(inf|\\u221e)$/i.test(m[2]) ? Infinity : Number(m[2])) * (m[1] && m[1] !== \"+\" ? -1 : 1), u = m[3].toLowerCase();\n  return u === \"khz\" ? { n: n * 1000, u: \"hz\" } : u === \"s\" || u === \"sec\" ? { n: n * 1000, u: \"ms\" } : { n: n, u: u };\n}\nfunction parameters(handle) {\n  var out = [], count = {}, k = 0, add = function (o, name) { if (exists(o)) { count[name] = (count[name] || 0) + 1; out.push({ o: o, name: count[name] > 1 ? name + \" #\" + count[name] : name }); } };\n  if (handle.indexOf(\"mixer-\") === 0) {\n    var m = path(find(\"track\" + handle.slice(5), \"track\")) + \" mixer_device\";\n    add(at(m + \" volume\"), \"Volume\"); add(at(m + \" panning\"), \"Pan\");\n    ids(at(m), \"sends\").forEach(function (id) { add(at(\"id \" + id), \"Send \" + String.fromCharCode(65 + k++)); });\n  } else ids(find(handle, \"device\"), \"parameters\").slice(0, 2000).forEach(function (id) { var o = at(\"id \" + id); add(o, text(o, \"name\")); });\n  return out;\n}\nfunction pick(list, name) {\n  var i, low = name.toLowerCase(), close = [];\n  for (i = 0; i < list.length; i++) if (list[i].name === name) return list[i];\n  for (i = 0; i < list.length && close.length < 6; i++) if (list[i].name.toLowerCase().indexOf(low) >= 0 || low.indexOf(list[i].name.toLowerCase()) >= 0) close.push(list[i].name);\n  refuse(\"unknown_param\", \"There is no parameter \\\"\" + clean(name, 64) + \"\\\".\" + (close.length ? \" Close: \" + close.join(\", \") + \".\" : \" live_get_device lists them.\") + \" Nothing was changed.\");\n}\nfunction choices(p) { return Number(one(p.o, \"is_quantized\")) ? [].concat(p.o.get(\"value_items\") || []).map(function (x) { return clean(x, 64); }) : []; }\nfunction look(p) {\n  var now = Number(one(p.o, \"value\")), items = choices(p), r = { name: p.name, now: items.length ? items[now - Number(one(p.o, \"min\"))] || unit(p.o, now) : unit(p.o, now) };\n  if (items.length) { r.choices = items.slice(0, 40); if (items.length > 40) r.more_choices = items.length - 40; }\n  else r.range = unit(p.o, Number(one(p.o, \"min\"))) + \" to \" + unit(p.o, Number(one(p.o, \"max\")));\n  if (Number(one(p.o, \"automation_state\")) === 1) r.automated = true;\n  if (!flag(p.o, \"is_enabled\")) r.locked = true;\n  return r;\n}\n// Turns what the agent wrote into Live's internal value, or refuses and says what would work.\nfunction valueFor(p, want) {\n  var o = p.o, lo = Number(one(o, \"min\")), hi = Number(one(o, \"max\")), items = choices(p), i, m, end = \" Nothing was changed.\";\n  if (!flag(o, \"is_enabled\")) refuse(\"locked\", p.name + \" is controlled by a macro or another device, so it cannot be set here.\" + end);\n  if (typeof want === \"boolean\") { if (items.length !== 2) refuse(\"wrong_unit\", p.name + \" is not a switch.\" + end); return want ? hi : lo; }\n  if (typeof want === \"number\") {\n    if (want < lo || want > hi) refuse(\"out_of_range\", p.name + \" = \" + want + \": a bare number is Live's internal value, here \" + tidy(lo) + \" to \" + tidy(hi) + \". Give text as Live shows it, from \\\"\" + unit(o, lo) + \"\\\" to \\\"\" + unit(o, hi) + \"\\\".\" + end);\n    if (Number(one(o, \"is_quantized\")) && Math.floor(want) !== want) refuse(\"out_of_range\", p.name + \" takes whole numbers only.\" + end);\n    return want;\n  }\n  if (items.length) {\n    for (i = 0; i < items.length; i++) if (items[i].toLowerCase() === want.trim().toLowerCase()) return lo + i;\n    m = measure(want);\n    for (i = 0; m && i < items.length; i++) { var x = measure(items[i]); if (x && x.u === m.u && x.n === m.n) return lo + i; }\n    refuse(\"unknown_choice\", p.name + \" has no choice \\\"\" + clean(want, 40) + \"\\\". Choices: \" + items.slice(0, 20).join(\", \") + (items.length > 20 ? \", ...\" : \"\") + \".\" + end);\n  }\n  m = measure(want);\n  var a = measure(unit(o, lo)), b = measure(unit(o, hi)), mid = measure(unit(o, (lo + hi) / 2)), f = function (v) { var q = measure(unit(o, v)); return q ? q.n : NaN; };\n  if (!a || !b || !mid) refuse(\"no_text\", \"Live does not show \" + p.name + \" as a plain number. Use its internal value, \" + tidy(lo) + \" to \" + tidy(hi) + \".\" + end);\n  if (!m || m.u !== mid.u) refuse(\"wrong_unit\", p.name + \" is shown as \\\"\" + unit(o, Number(one(o, \"value\"))) + \"\\\". Write the value the same way, with its unit.\" + end);\n  var up = b.n > a.n;\n  if (m.n < Math.min(a.n, b.n) || m.n > Math.max(a.n, b.n)) refuse(\"out_of_range\", p.name + \" = \" + clean(want, 40) + \" is outside \" + unit(o, lo) + \" to \" + unit(o, hi) + \".\" + end);\n  // The display is rounded, so many internal values look the same. Take the middle of those that show the wanted number.\n  var edge = function (strict) { var l = lo, h = hi, c, q; for (var n = 0; n < 40; n++) { c = (l + h) / 2; q = f(c); if (up ? (strict ? q > m.n : q >= m.n) : (strict ? q < m.n : q <= m.n)) h = c; else l = c; } return (l + h) / 2; };\n  var v = f(lo) === m.n ? lo : f(hi) === m.n ? hi : (edge(false) + edge(true)) / 2, off = Math.abs(f(v) - m.n);\n  if (!(f(v) === m.n || off <= Math.max(0.05, Math.abs(m.n) * 0.01))) refuse(\"out_of_range\", p.name + \" cannot be set to \" + clean(want, 40) + \". The nearest value is \" + unit(o, v) + \".\" + end);\n  return v;\n}\nfunction notTooLoud(p, handle, from, to) {\n  var a = measure(unit(p.o, from)), b = measure(unit(p.o, to));\n  if (!a || !b || b.u !== \"db\" || !(b.n > a.n) || !/gain|volume|output|level|drive|makeup|send/i.test(p.name) || /thresh/i.test(p.name)) return;\n  if (b.n > -12 && b.n - a.n > LOUDER) refuse(\"level_jump\", p.name + \" would go up from \" + unit(p.o, from) + \" to \" + unit(p.o, to) + \". Protect the user's ears: at most \" + LOUDER + \" dB louder in one step, and let them listen. Nothing was changed.\");\n  if (handle.indexOf(\"mixer-\") === 0 && p.name === \"Volume\" && b.n > 0) refuse(\"level_jump\", \"Agents may not raise a track above 0 dB. Lower other tracks instead. Nothing was changed.\");\n}\n// An agent must not be able to change its own permissions, on this Bridge or another.\nfunction notMine(handle, list) {\n  var me = handle.indexOf(\"device-\") === 0 && Number(at(\"this_device\").id) === Number(handle.slice(7));\n  if (me || list.some(function (p) { return p.name === \"Access\" && choices(p).join() === \"Off,Read,Control\"; })) refuse(\"protected\", \"Agents cannot change the settings of Bridge. Only the user can.\");\n}\n\n// ---------------------------------------------------------------- the tools\nvar DO = {\n  live_overview: function (a) {\n    var s = at(\"live_set\"), all = ids(s, \"tracks\"), scenes = ids(s, \"scenes\"), first = (a.from_track || 1) - 1, row1 = (a.from_scene || 1) - 1, reads = 0, more = [], here = all.slice(first, first + 24), i;\n    if (a.tracks) here = a.tracks.map(function (h) { return find(h, \"track\").id; });\n    else if (first + 24 < all.length) more.push(\"from_track \" + (first + 25) + \" of \" + all.length);\n    var rowIds = scenes.slice(row1, row1 + 32);\n    if (row1 + 32 < scenes.length) more.push(\"from_scene \" + (row1 + 33) + \" of \" + scenes.length);\n    var root = Number(one(s, \"root_note\")), names = [\"C\", \"C#\", \"D\", \"D#\", \"E\", \"F\", \"F#\", \"G\", \"G#\", \"A\", \"A#\", \"B\"], out = {\n      tempo: tidy(Number(one(s, \"tempo\"))), meter: one(s, \"signature_numerator\") + \"/\" + one(s, \"signature_denominator\"), playing: flag(s, \"is_playing\"),\n      scale: { name: names[root] + \" \" + text(s, \"scale_name\"), on: flag(s, \"scale_mode\"), pitch_classes: [].concat(s.get(\"scale_intervals\") || []).map(function (x) { return (Number(x) + root) % 12; }) },\n      access: { level: LEVELS[level], change: P.reach ? \"only \" + handleAt(home(), \"track\") : \"whole Set\", allowed: [[\"notes\", P.notes], [\"devices\", P.devices], [\"launch\", P.launch], [\"create\", P.create]].filter(function (x) { return x[1]; }).map(function (x) { return x[0]; }), keep_user_notes: !!P.protect },\n      tracks: here.map(function (id) { return track(at(\"id \" + id), true); })\n    };\n    function track(t, clips) {\n      var p = path(t), r = { track: \"track-\" + t.id, number: /tracks \\d+$/.test(p) ? number(p) : undefined, name: text(t, \"name\") };\n      if (/ tracks/.test(p)) {\n        r.kind = flag(t, \"is_foldable\") ? \"group\" : flag(t, \"has_midi_input\") ? \"midi\" : \"audio\";\n        if (flag(t, \"mute\")) r.muted = true;\n        if (flag(t, \"solo\")) r.solo = true;\n        if (flag(t, \"can_be_armed\") && flag(t, \"arm\")) r.armed = true;\n      }\n      r.devices = ids(t, \"devices\").slice(0, 32).map(device);\n      if (clips && r.kind && r.kind !== \"group\") {\n        r.clips = [];\n        ids(t, \"clip_slots\").slice(row1, row1 + 32).forEach(function (id, n) {\n          if (++reads > MAX_READS) return;\n          var slot = at(\"id \" + id); if (!flag(slot, \"has_clip\")) return;\n          var c = at(path(slot) + \" clip\"), e = { clip: \"clip-\" + c.id, scene: row1 + n + 1, name: text(c, \"name\"), beats: tidy(Number(one(c, \"length\"))) };\n          if (flag(c, \"is_playing\")) e.playing = true;\n          if (flag(c, \"is_audio_clip\")) e.audio = true;\n          r.clips.push(e);\n        });\n      }\n      return r;\n    }\n    function device(id) { var d = at(\"id \" + id), r = { device: \"device-\" + id, name: text(d, \"name\") }, kind = text(d, \"class_display_name\"); if (kind && kind !== r.name) r.kind = kind; if (!flag(d, \"is_active\")) r.off = true; return r; }\n    if (!a.tracks) {\n      out.scenes = rowIds.map(function (id, n) { var r = { scene: \"scene-\" + id, number: row1 + n + 1 }, name = text(at(\"id \" + id), \"name\"); if (name) r.name = name; return r; });\n      if (!first) { out.returns = ids(s, \"return_tracks\").map(function (id) { return track(at(\"id \" + id)); }); out.main = track(at(\"live_set master_track\")); }\n    }\n    if (reads > MAX_READS) more.push(\"clips were left out; ask with tracks\");\n    if (changes.length) out.last_changes = changes.slice(-5).reverse().map(function (c) { var r = { change: c.id, by: c.who, reason: c.why, what: c.what }; if (c.undone) r.undone = true; return r; });\n    if (more.length) out.more = more;\n    return out;\n  },\n\n  live_selection: function () {\n    var out = {}, seen = function (p, f) { var o = at(p); if (exists(o)) f(at(\"id \" + o.id)); };\n    seen(\"live_set view selected_track\", function (t) { out.track = { track: \"track-\" + t.id, name: text(t, \"name\") }; });\n    seen(\"live_set view selected_scene\", function (s) { out.scene = { scene: \"scene-\" + s.id, number: number(path(s)) }; });\n    seen(\"live_set view highlighted_clip_slot\", function (s) { out.slot = flag(s, \"has_clip\") ? \"clip-\" + at(path(s) + \" clip\").id : \"empty\"; });\n    seen(\"live_set view detail_clip\", function (c) {\n      var song = at(\"live_set\"), tempo = Number(one(song, \"tempo\"));\n      out.clip = { clip: \"clip-\" + c.id, name: text(c, \"name\"), kind: flag(c, \"is_midi_clip\") ? \"midi\" : \"audio\", beats: tidy(Number(one(c, \"length\"))) };\n      if (isFinite(tempo) && tempo > 0) out.tempo = tidy(tempo);\n      readMeter(song, out);\n      readMeter(c, out.clip);\n    });\n    seen(\"live_set view selected_track view selected_device\", function (d) { out.device = { device: \"device-\" + d.id, name: text(d, \"name\") }; });\n    seen(\"live_set view selected_parameter\", function (p) { out.parameter = { name: text(p, \"name\"), now: unit(p, Number(one(p, \"value\"))) }; });\n    return out;\n  },\n\n  live_get_notes: function (a) {\n    var c = midiClip(a.clip), all = readNotes(c), s = span(c), from = a.from === undefined ? s.from : a.from, to = a.to === undefined ? FAR : a.to;\n    var list = all.filter(function (n) { return n.start_time >= from - 0.0005 && n.start_time < to - 0.0005; }), out = { clip: a.clip, name: text(c, \"name\"), from: tidy(from), to: tidy(a.to === undefined ? s.to : to), loop: flag(c, \"looping\") ? [tidy(Number(one(c, \"loop_start\"))), tidy(Number(one(c, \"loop_end\")))] : undefined };\n    if (list.length > MAX_ROWS) {                       // cut between beats, so that the next page starts cleanly\n      var cut = MAX_ROWS; while (cut > 1 && near(list[cut - 1].start_time, list[cut].start_time)) cut--;\n      if (cut > 1) { out.to = tidy(list[cut].start_time); out.more = \"Read on with from \" + out.to; list = list.slice(0, cut); }\n    }\n    out.columns = \"pitch, start, length, velocity, chance if below 1\";\n    out.notes = list.map(row);\n    var off = list.filter(function (n) { return n.mute; }).length; if (off) out.switched_off = off + \" of these notes are deactivated in Live\";\n    out.version = version(all);\n    return out;\n  },\n\n  live_set_notes: function (a) {\n    may(\"notes\", \"Notes\", \"write notes\");\n    var c = midiClip(a.clip, true), now = readNotes(c), s = span(c), fresh = rows(a.notes, s.from), out = [], keep = [], where = \" Call live_get_notes again and repeat your change on the new notes.\";\n    if (a.mode === \"add\") {\n      if (a.from !== undefined || a.to !== undefined) refuse(\"bad_argument\", \"from and to belong to replace. add uses the start of each note.\");\n      if (!fresh.length) refuse(\"bad_argument\", \"add needs at least one note.\");\n      if (a.version !== undefined && a.version !== version(now)) refuse(\"conflict\", \"The clip has changed since you read it.\" + where);\n      keep = now;\n    } else {\n      if (a.version === undefined) refuse(\"bad_argument\", \"replace needs version from live_get_notes.\");\n      if (a.version !== version(now)) refuse(\"conflict\", \"The clip has changed since you read it.\" + where);\n      var from = a.from === undefined ? s.from : a.from, to = a.to === undefined ? FAR : a.to;\n      if (!(to > from)) refuse(\"bad_argument\", \"to must be later than from.\");\n      fresh.forEach(function (r, i) { if (a.from !== undefined && r[1] < from - 0.0005 || a.to !== undefined && r[1] >= to - 0.0005) refuse(\"bad_note\", \"notes[\" + i + \"] starts at beat \" + r[1] + \", outside the range from..to. Nothing was changed.\"); });\n      now.forEach(function (n) {\n        if (n.start_time < from - 0.0005 || n.start_time >= to - 0.0005) { keep.push(n); return; }\n        for (var i = 0; i < fresh.length; i++) if (like(n, fresh[i])) { fresh = fresh.slice(0, i).concat(fresh.slice(i + 1)); keep.push(n); return; }\n        out.push(n);\n      });\n      if (P.protect && out.some(function (n) { return !mine(a.clip, n); })) refuse(\"not_allowed\", \"The user has switched Protect on, so agents may not remove or change the notes they made. Use add, or ask them.\");\n    }\n    noOverlap(fresh, keep);\n    if (!fresh.length && !out.length) return { status: \"unchanged\", version: version(now) };\n    var got;\n    step(function () { takeOut(c, out); put(c, fresh.map(toLive)); got = landed(c, fresh); });\n    var id = remember(a.reason, many(fresh.length, \"note\") + \" in, \" + out.length + \" out in \" + (text(c, \"name\") || a.clip), takeBackNotes(a.clip, fresh, out));\n    changes[changes.length - 1].notes = { clip: a.clip, rows: fresh };\n    return { status: got.n === fresh.length ? \"landed\" : \"partly landed\", change: id, written: got.n, of: fresh.length, removed: out.length, untouched: keep.length, version: version(got.now), note: silent(c, fresh) };\n  },\n\n  live_get_device: function (a) {\n    var list = parameters(a.device), first = (a.from || 1) - 1, out = { device: a.device }, o;\n    if (a.device.indexOf(\"device-\") === 0) {\n      o = find(a.device, \"device\"); out.name = text(o, \"name\"); out.kind = text(o, \"class_display_name\");\n      if (flag(o, \"can_have_chains\")) out.inside = ids(o, \"chains\").slice(0, 32).map(function (id) { var ch = at(\"id \" + id); return { chain: text(ch, \"name\"), devices: ids(ch, \"devices\").slice(0, 16).map(function (d) { return { device: \"device-\" + d, name: text(at(\"id \" + d), \"name\") }; }) }; });\n    } else out.name = text(find(\"track\" + a.device.slice(5), \"track\"), \"name\");\n    var some = a.params ? a.params.map(function (n) { return pick(list, n); }) : list.slice(first, first + 64);\n    out.params = some.map(look);\n    if (!a.params && first + 64 < list.length) out.more = \"Read on with from \" + (first + 65) + \" of \" + list.length;\n    return out;\n  },\n\n  live_set_device: function (a) {\n    may(\"devices\", \"Devices\", \"change devices or the mixer\");\n    var list = parameters(a.device), seen = {}, todo;\n    notMine(a.device, list);\n    within(path(a.device.indexOf(\"mixer-\") === 0 ? find(\"track\" + a.device.slice(5), \"track\") : find(a.device, \"device\")));\n    todo = a.changes.map(function (c) {\n      var p = pick(list, c.name), from = Number(one(p.o, \"value\")), to = valueFor(p, c.value);\n      if (seen[\"p \" + p.name]) refuse(\"bad_argument\", p.name + \" is in the list twice. Nothing was changed.\");\n      seen[\"p \" + p.name] = true;\n      notTooLoud(p, a.device, from, to);\n      return { p: p, id: p.o.id, from: from, to: to, was: look(p).now };\n    });\n    step(function () { todo.forEach(function (t) { t.p.o.set(\"value\", t.to); }); });\n    var fine = true, out = todo.map(function (t) {\n      var now = Number(one(t.p.o, \"value\")), r = { name: t.p.name, from: t.was, to: look(t.p).now };\n      if (Math.abs(now - t.to) > 1e-4 * Math.max(1, Math.abs(t.to))) { r.problem = \"Live kept another value\"; fine = false; }\n      if (Number(one(t.p.o, \"automation_state\"))) r.automated = \"This has automation. The user can bring it back with Re-Enable Automation.\";\n      t.to = now; return r;\n    });\n    var id = remember(a.reason, out.slice(0, 3).map(function (r) { return r.name + \" \" + r.to; }).join(\", \") + (out.length > 3 ? \" and \" + (out.length - 3) + \" more\" : \"\"), function () {\n      var kept = [], n = 0;\n      may(\"devices\", \"Devices\", \"change devices or the mixer\");\n      todo.slice().reverse().forEach(function (t) {\n        var o = at(\"id \" + t.id);\n        if (!exists(o)) kept.push(t.p.name + \": the device is gone\"); else if (Math.abs(Number(one(o, \"value\")) - t.to) > 1e-4 * Math.max(1, Math.abs(t.to))) kept.push(t.p.name + \": the user has moved it since\");\n        else { within(path(o)); o.set(\"value\", t.from); n++; }\n      });\n      return { done: n, what: many(n, \"value\") + \" put back\", kept: kept };\n    });\n    return { status: fine ? \"landed\" : \"partly landed\", change: id, changes: out };\n  },\n\n  live_launch: function (a) {\n    may(\"launch\", \"Launch\", \"start or stop clips\");\n    var kind = a.target.split(\"-\")[0], go = a.action === \"launch\", o, now = {};\n    if (go && kind !== \"clip\" && kind !== \"scene\") refuse(\"bad_argument\", \"launch takes a clip or a scene.\");\n    if (!go && kind === \"scene\") refuse(\"bad_argument\", \"A scene cannot be stopped. Stop a clip, a track, or all.\");\n    if (kind === \"all\") { if (P.reach) within(\"live_set\"); at(\"live_set\").call(\"stop_all_clips\"); }\n    else {\n      o = find(a.target, kind); within(path(o));\n      if (kind === \"clip\" && !/ clip_slots /.test(path(o))) refuse(\"wrong_kind\", a.target + \" is in the arrangement. Only session clips can be launched.\");\n      o.call(go ? \"fire\" : kind === \"clip\" ? \"stop\" : \"stop_all_clips\");\n      if (kind === \"clip\") now = { playing: flag(o, \"is_playing\"), waiting: flag(o, \"is_triggered\") };\n    }\n    remember(a.reason, (go ? \"Launched \" : \"Stopped \") + (kind === \"all\" ? \"all clips\" : text(o, \"name\") || a.target), null);\n    return { status: \"sent\", now: kind === \"clip\" ? now : undefined, note: \"Live starts and stops clips at its next launch point. This cannot be undone.\" };\n  },\n\n  live_create: function (a) {\n    may(\"create\", \"Create\", \"add clips or scenes\");\n    var s = at(\"live_set\"), id, o, handle;\n    if (a.kind === \"scene\") {\n      [\"track\", \"beats\", \"notes\"].forEach(function (k) { if (a[k] !== undefined) refuse(\"bad_argument\", k + \" belongs to a clip, not to a scene.\"); });\n      if (P.reach) within(\"live_set\");\n      var before = ids(s, \"scenes\"), index = a.scene === undefined ? -1 : number(path(find(a.scene, \"scene\")));\n      step(function () {\n        s.call(\"create_scene\", index);\n        id = ids(at(\"live_set\"), \"scenes\").filter(function (x) { return before.indexOf(x) < 0; })[0];\n        if (id && a.name) at(\"id \" + id).set(\"name\", clean(a.name, 64));\n      });\n      if (!id) refuse(\"not_landed\", \"Live did not add a scene. Some editions of Live allow only a few scenes.\");\n      handle = \"scene-\" + id;\n      return { status: \"landed\", change: remember(a.reason, \"New scene \" + (clean(a.name, 64) || number(path(at(\"id \" + id)))), function () {\n        var x = at(\"id \" + id);\n        may(\"create\", \"Create\", \"add or remove clips and scenes\");\n        if (!exists(x)) return { done: 0, what: \"\", kept: [\"the scene is already gone\"] };\n        if (!flag(x, \"is_empty\")) return { done: 0, what: \"\", kept: [\"the scene has clips in it now\"] };\n        at(\"live_set\").call(\"delete_scene\", number(path(x)) - 1);\n        return { done: 1, what: \"the new scene removed\", kept: [] };\n      }), scene: handle, number: number(path(at(\"id \" + id))) };\n    }\n    if (a.track === undefined || a.scene === undefined) refuse(\"bad_argument\", \"A clip needs a track and a scene.\");\n    var t = find(a.track, \"track\"), fresh = rows(a.notes || [], 0), slotPath = path(t) + \" clip_slots \" + (number(path(find(a.scene, \"scene\"))) - 1), slot = at(slotPath), got;\n    if (fresh.length) may(\"notes\", \"Notes\", \"write notes\");\n    within(path(t));\n    if (!/ tracks/.test(path(t)) || !flag(t, \"has_midi_input\") || flag(t, \"is_foldable\")) refuse(\"wrong_kind\", a.track + \" is not a MIDI track.\");\n    if (flag(slot, \"has_clip\")) refuse(\"occupied\", \"There is already a clip in that slot. Bridge never replaces a clip. Choose an empty slot or add a scene.\");\n    noOverlap(fresh, []);\n    var beats = a.beats || Number(one(s, \"signature_numerator\")) * 4 / Number(one(s, \"signature_denominator\")) || 4;\n    step(function () {\n      slot.call(\"create_clip\", beats);\n      o = at(slotPath + \" clip\");\n      if (!exists(o)) refuse(\"not_landed\", \"Live did not make the clip.\");\n      requireNotesClip(o, true);\n      if (a.name) o.set(\"name\", clean(a.name, 64));\n      put(o, fresh.map(toLive)); got = landed(o, fresh);\n    });\n    id = o.id; handle = \"clip-\" + id;\n    var left = version(got.now), called = text(o, \"name\");\n    var tx = remember(a.reason, \"New clip \" + (called || handle) + \", \" + many(got.n, \"note\"), function () {\n      var c = at(\"id \" + id);\n      may(\"create\", \"Create\", \"add or remove clips and scenes\");\n      if (!exists(c)) return { done: 0, what: \"\", kept: [\"the clip is already gone\"] };\n      if (version(readNotes(c)) !== left || text(c, \"name\") !== called) return { done: 0, what: \"\", kept: [\"the clip has been edited since\"] };\n      within(path(c));\n      at(path(c).replace(/ clip$/, \"\")).call(\"delete_clip\");\n      return { done: 1, what: \"the new clip removed\", kept: [] };\n    });\n    changes[changes.length - 1].notes = { clip: handle, rows: fresh };\n    return { status: got.n === fresh.length ? \"landed\" : \"partly landed\", change: tx, clip: handle, written: got.n, of: fresh.length, version: left, note: silent(o, fresh) };\n  },\n\n  live_undo: function (a) {\n    var c = null, i, r;\n    for (i = changes.length - 1; i >= 0 && !c; i--) if (a.change ? changes[i].id === a.change : changes[i].undo && !changes[i].undone) c = changes[i];\n    if (!c) refuse(\"nothing\", a.change ? \"There is no change \" + a.change + \" in this session.\" : \"There is no change by an agent left to take back.\");\n    if (c.undone) refuse(\"nothing\", c.id + \" has already been taken back.\");\n    if (!c.undo) refuse(\"nothing\", c.id + \" (\" + c.what + \") cannot be taken back.\");\n    step(function () { r = c.undo(); });\n    if (r.done) c.undone = true;\n    return { status: r.done ? \"landed\" : \"unchanged\", undone: c.id, change: r.done ? remember(\"undo \" + c.id, r.what, false) : undefined, did: r.what || undefined, kept: r.kept.length ? r.kept.slice(0, 20) : undefined };\n  }\n};\nfunction mine(clip, n) { return changes.some(function (c) { return !c.undone && c.notes && c.notes.clip === clip && c.notes.rows.some(function (r) { return like(n, r); }); }); }\nfunction handleAt(p, kind) { var o = at(p); return exists(o) ? kind + \"-\" + o.id : \"nothing\"; }\n\n// ---------------------------------------------------------------- the display\nfunction state() { outlet(1, \"show\", \"state\", level, link, client); }\nfunction trouble(why) { outlet(1, \"show\", \"trouble\", why); }\n// Live 12 does not expose a clip subtype. With an explicit subtype, accept only a\n// named MIDI Notes clip. Numeric beta enum values need verification on the host.\nfunction notesClip(type) {\n  return type === undefined || /^(?:midi[ _-]?)?notes$/i.test(String(type).trim());\n}\n\nfunction requireNotesClip(clip, created) {\n  if (!/\\bmidi_clip_type\\b/.test(clip.info || \"\")) return;\n  var kind;\n  try { kind = one(clip, \"midi_clip_type\"); } catch (e) { kind = null; }\n  if (kind === undefined || !notesClip(kind))\n    refuse(\"unsupported_clip\", (created ? \"Live created an empty clip. \" : \"\") +\n      \"Use a MIDI Notes clip. For a Step Sequencer clip, convert a duplicate to MIDI Notes first. Unknown clip types also require review.\");\n}\n",
					"filename": "none",
					"fontface": 0,
					"fontname": "<Monospaced>",
					"fontsize": 11,
					"saved_object_attributes": {
						"parameter_enable": 0
					},
					"varname": "script"
				}
			},
			{
				"box": {
					"id": "obj-8",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						420,
						660,
						292,
						22
					],
					"text": "node.script ct-bridge-server-f4fa46a5.js",
					"varname": "server",
					"textfile": {
						"filename": "ct-bridge-server-f4fa46a5.js",
						"flags": 0,
						"embed": 0,
						"autowatch": 0
					},
					"saved_object_attributes": {
						"autostart": 0,
						"defer": 1,
						"watch": 0,
						"node_bin_path": "",
						"npm_bin_path": ""
					}
				}
			},
			{
				"box": {
					"id": "obj-9",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						200,
						70,
						117,
						22
					],
					"text": "prepend enabled"
				}
			},
			{
				"box": {
					"id": "obj-10",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.87451,
						0.894118,
						0.886275,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						0,
						0,
						428,
						169
					],
					"proportion": 0.5,
					"rounded": 0
				}
			},
			{
				"box": {
					"id": "obj-11",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						208,
						6,
						104,
						157
					],
					"proportion": 0.5,
					"rounded": 6
				}
			},
			{
				"box": {
					"id": "obj-12",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						318,
						6,
						104,
						157
					],
					"proportion": 0.5,
					"rounded": 6
				}
			},
			{
				"box": {
					"id": "obj-13",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Agent",
					"fontname": "Ableton Sans Medium",
					"fontsize": 11,
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"textjustification": 0,
					"fontface": 1,
					"presentation": 1,
					"presentation_rect": [
						213,
						8,
						96,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-14",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Access",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						211,
						25,
						98,
						14
					],
					"varname": "label_access"
				}
			},
			{
				"box": {
					"id": "obj-15",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Reach",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						211,
						69,
						98,
						14
					],
					"varname": "label_reach"
				}
			},
			{
				"box": {
					"id": "obj-16",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Auto Off",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						211,
						113,
						98,
						14
					],
					"varname": "label_auto_off"
				}
			},
			{
				"box": {
					"id": "obj-17",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "May change",
					"fontname": "Ableton Sans Medium",
					"fontsize": 11,
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"textjustification": 0,
					"fontface": 1,
					"presentation": 1,
					"presentation_rect": [
						323,
						8,
						96,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-18",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						20,
						200,
						46,
						16
					],
					"varname": "access",
					"parameter_enable": 1,
					"annotation": "What agents on this computer may do. Read lets them look at the Set. Control also lets them change it. It goes back to Off each time the Set opens, and nothing in the Set can switch it on. Choices: Off, Read, Control. Default Off.",
					"annotation_name": "Access",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						212,
						40,
						96,
						18
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Access",
							"parameter_enum": [
								"Off",
								"Read",
								"Control"
							],
							"parameter_info": "What agents on this computer may do. Read lets them look at the Set. Control also lets them change it. It goes back to Off each time the Set opens, and nothing in the Set can switch it on. Choices: Off, Read, Control. Default Off.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Access",
							"parameter_mmax": 2,
							"parameter_modmode": 0,
							"parameter_shortname": "Access",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.721569,
						0.756863,
						0.717647,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-19",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						265,
						152,
						22
					],
					"text": "prepend param access"
				}
			},
			{
				"box": {
					"id": "obj-20",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						150,
						200,
						96,
						16
					],
					"varname": "reach",
					"parameter_enable": 1,
					"annotation": "Where agents may make changes when Access is Control: anywhere in the Set, or only on the track that this device is on. Choices: Whole Set, This Track. Default Whole Set.",
					"annotation_name": "Reach",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						212,
						84,
						96,
						18
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Reach",
							"parameter_enum": [
								"Whole Set",
								"This Track"
							],
							"parameter_info": "Where agents may make changes when Access is Control: anywhere in the Set, or only on the track that this device is on. Choices: Whole Set, This Track. Default Whole Set.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Reach",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "Reach",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.721569,
						0.756863,
						0.717647,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-21",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						265,
						145,
						22
					],
					"text": "prepend param reach"
				}
			},
			{
				"box": {
					"id": "obj-22",
					"maxclass": "live.text",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						280,
						200,
						46,
						16
					],
					"text": "Notes",
					"varname": "notes",
					"parameter_enable": 1,
					"annotation": "Agents may write notes into MIDI clips when Access is Control. Choices: Off, On. Default On.",
					"annotation_name": "Allow Notes",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						322,
						27,
						96,
						18
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Allow Notes",
							"parameter_enum": [
								"Off",
								"On"
							],
							"parameter_info": "Agents may write notes into MIDI clips when Access is Control. Choices: Off, On. Default On.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Allow Notes",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "Notes",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"mode": 1,
					"texton": "Notes",
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"activebgoncolor": [
						0.721569,
						0.756863,
						0.717647,
						1.0
					],
					"activetextcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activetextoncolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-23",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						265,
						145,
						22
					],
					"text": "prepend param notes"
				}
			},
			{
				"box": {
					"id": "obj-24",
					"maxclass": "live.text",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						410,
						200,
						46,
						16
					],
					"text": "Devices",
					"varname": "devices",
					"parameter_enable": 1,
					"annotation": "Agents may turn the controls of devices, and volume, pan and sends, when Access is Control. Choices: Off, On. Default On.",
					"annotation_name": "Allow Devices",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						322,
						49,
						96,
						18
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Allow Devices",
							"parameter_enum": [
								"Off",
								"On"
							],
							"parameter_info": "Agents may turn the controls of devices, and volume, pan and sends, when Access is Control. Choices: Off, On. Default On.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Allow Devices",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "Devices",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"mode": 1,
					"texton": "Devices",
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"activebgoncolor": [
						0.721569,
						0.756863,
						0.717647,
						1.0
					],
					"activetextcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activetextoncolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-25",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						265,
						159,
						22
					],
					"text": "prepend param devices"
				}
			},
			{
				"box": {
					"id": "obj-26",
					"maxclass": "live.text",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						540,
						200,
						46,
						16
					],
					"text": "Launch",
					"varname": "launch",
					"parameter_enable": 1,
					"annotation": "Agents may start and stop clips and scenes when Access is Control. Switch it off while you perform. Choices: Off, On. Default On.",
					"annotation_name": "Allow Launch",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						322,
						71,
						96,
						18
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Allow Launch",
							"parameter_enum": [
								"Off",
								"On"
							],
							"parameter_info": "Agents may start and stop clips and scenes when Access is Control. Switch it off while you perform. Choices: Off, On. Default On.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Allow Launch",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "Launch",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"mode": 1,
					"texton": "Launch",
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"activebgoncolor": [
						0.721569,
						0.756863,
						0.717647,
						1.0
					],
					"activetextcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activetextoncolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-27",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						265,
						152,
						22
					],
					"text": "prepend param launch"
				}
			},
			{
				"box": {
					"id": "obj-28",
					"maxclass": "live.text",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						670,
						200,
						46,
						16
					],
					"text": "Create",
					"varname": "create",
					"parameter_enable": 1,
					"annotation": "Agents may add clips to empty slots and add scenes when Access is Control. They can never replace a clip. Choices: Off, On. Default On.",
					"annotation_name": "Allow Create",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						322,
						93,
						96,
						18
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Allow Create",
							"parameter_enum": [
								"Off",
								"On"
							],
							"parameter_info": "Agents may add clips to empty slots and add scenes when Access is Control. They can never replace a clip. Choices: Off, On. Default On.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Allow Create",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "Create",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"mode": 1,
					"texton": "Create",
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"activebgoncolor": [
						0.721569,
						0.756863,
						0.717647,
						1.0
					],
					"activetextcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activetextoncolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-29",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						265,
						152,
						22
					],
					"text": "prepend param create"
				}
			},
			{
				"box": {
					"id": "obj-30",
					"maxclass": "live.text",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						800,
						200,
						46,
						16
					],
					"text": "Protect",
					"varname": "protect",
					"parameter_enable": 1,
					"annotation": "On: agents may add notes but not remove or change yours. Off: they may, and you can undo it. Choices: Off, On. Default Off.",
					"annotation_name": "Protect Notes",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						322,
						135,
						96,
						18
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Protect Notes",
							"parameter_enum": [
								"Off",
								"On"
							],
							"parameter_info": "On: agents may add notes but not remove or change yours. Off: they may, and you can undo it. Choices: Off, On. Default Off.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Protect Notes",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "Protect",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"mode": 1,
					"texton": "Protect",
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"activebgoncolor": [
						0.721569,
						0.756863,
						0.717647,
						1.0
					],
					"activetextcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activetextoncolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-31",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						800,
						265,
						159,
						22
					],
					"text": "prepend param protect"
				}
			},
			{
				"box": {
					"id": "obj-32",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						930,
						200,
						46,
						16
					],
					"varname": "auto_off",
					"parameter_enable": 1,
					"annotation": "Access goes back to Off when no agent has asked for anything for this long. Choices: Never, 15 min, 1 h, 4 h. Default 1 h.",
					"annotation_name": "Auto Off",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						212,
						128,
						96,
						18
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Auto Off",
							"parameter_enum": [
								"Never",
								"15 min",
								"1 h",
								"4 h"
							],
							"parameter_info": "Access goes back to Off when no agent has asked for anything for this long. Choices: Never, 15 min, 1 h, 4 h. Default 1 h.",
							"parameter_initial": [
								2
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Auto Off",
							"parameter_mmax": 3,
							"parameter_modmode": 0,
							"parameter_shortname": "Auto Off",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.721569,
						0.756863,
						0.717647,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-33",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						930,
						265,
						166,
						22
					],
					"text": "prepend param auto_off"
				}
			},
			{
				"box": {
					"id": "obj-34",
					"maxclass": "newobj",
					"numinlets": 7,
					"numoutlets": 7,
					"outlettype": [
						"",
						"",
						"",
						"",
						"",
						"",
						""
					],
					"patching_rect": [
						1640,
						60,
						278,
						22
					],
					"text": "route ground card line text muted glow"
				}
			},
			{
				"box": {
					"id": "obj-35",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						100,
						173,
						22
					],
					"text": "bgfillcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-36",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						130,
						173,
						22
					],
					"text": "bgfillcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-37",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						160,
						159,
						22
					],
					"text": "textcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-38",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						190,
						159,
						22
					],
					"text": "textcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-39",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						220,
						173,
						22
					],
					"text": "bordercolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-40",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						250,
						208,
						22
					],
					"text": "focusbordercolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-41",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						280,
						187,
						22
					],
					"text": "activebgcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-42",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						310,
						152,
						22
					],
					"text": "hltcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-43",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						340,
						152,
						22
					],
					"text": "tricolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-44",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						370,
						201,
						22
					],
					"text": "activetextcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-45",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						400,
						201,
						22
					],
					"text": "activebgoncolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-46",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						430,
						215,
						22
					],
					"text": "activetextoncolor $1 $2 $3 $4"
				}
			}
		],
		"lines": [
			{
				"patchline": {
					"source": [
						"obj-5",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-5",
						1
					],
					"destination": [
						"obj-6",
						1
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-7",
						0
					],
					"destination": [
						"obj-8",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-8",
						0
					],
					"destination": [
						"obj-7",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-7",
						1
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-2",
						0
					],
					"destination": [
						"obj-7",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-2",
						1
					],
					"destination": [
						"obj-9",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-9",
						0
					],
					"destination": [
						"obj-7",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-18",
						0
					],
					"destination": [
						"obj-19",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-19",
						0
					],
					"destination": [
						"obj-7",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-19",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-20",
						0
					],
					"destination": [
						"obj-21",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-21",
						0
					],
					"destination": [
						"obj-7",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-21",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-22",
						0
					],
					"destination": [
						"obj-23",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-23",
						0
					],
					"destination": [
						"obj-7",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-23",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-24",
						0
					],
					"destination": [
						"obj-25",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-25",
						0
					],
					"destination": [
						"obj-7",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-25",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-26",
						0
					],
					"destination": [
						"obj-27",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-27",
						0
					],
					"destination": [
						"obj-7",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-27",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-28",
						0
					],
					"destination": [
						"obj-29",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-29",
						0
					],
					"destination": [
						"obj-7",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-29",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-30",
						0
					],
					"destination": [
						"obj-31",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-31",
						0
					],
					"destination": [
						"obj-7",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-31",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-32",
						0
					],
					"destination": [
						"obj-33",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-33",
						0
					],
					"destination": [
						"obj-7",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-33",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-7",
						2
					],
					"destination": [
						"obj-18",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-4",
						0
					],
					"destination": [
						"obj-34",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-34",
						0
					],
					"destination": [
						"obj-35",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-35",
						0
					],
					"destination": [
						"obj-10",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-34",
						1
					],
					"destination": [
						"obj-36",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-36",
						0
					],
					"destination": [
						"obj-11",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-36",
						0
					],
					"destination": [
						"obj-12",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-34",
						3
					],
					"destination": [
						"obj-37",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-37",
						0
					],
					"destination": [
						"obj-13",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-34",
						4
					],
					"destination": [
						"obj-38",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-38",
						0
					],
					"destination": [
						"obj-14",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-38",
						0
					],
					"destination": [
						"obj-15",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-38",
						0
					],
					"destination": [
						"obj-16",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-37",
						0
					],
					"destination": [
						"obj-17",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-37",
						0
					],
					"destination": [
						"obj-18",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-34",
						2
					],
					"destination": [
						"obj-39",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-39",
						0
					],
					"destination": [
						"obj-18",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-34",
						3
					],
					"destination": [
						"obj-40",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-40",
						0
					],
					"destination": [
						"obj-18",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-34",
						1
					],
					"destination": [
						"obj-41",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-41",
						0
					],
					"destination": [
						"obj-18",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-34",
						5
					],
					"destination": [
						"obj-42",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-42",
						0
					],
					"destination": [
						"obj-18",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-34",
						3
					],
					"destination": [
						"obj-43",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-43",
						0
					],
					"destination": [
						"obj-18",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-37",
						0
					],
					"destination": [
						"obj-20",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-39",
						0
					],
					"destination": [
						"obj-20",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-40",
						0
					],
					"destination": [
						"obj-20",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-41",
						0
					],
					"destination": [
						"obj-20",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-42",
						0
					],
					"destination": [
						"obj-20",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-43",
						0
					],
					"destination": [
						"obj-20",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-37",
						0
					],
					"destination": [
						"obj-22",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-39",
						0
					],
					"destination": [
						"obj-22",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-40",
						0
					],
					"destination": [
						"obj-22",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-41",
						0
					],
					"destination": [
						"obj-22",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-34",
						3
					],
					"destination": [
						"obj-44",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-44",
						0
					],
					"destination": [
						"obj-22",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-34",
						5
					],
					"destination": [
						"obj-45",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-45",
						0
					],
					"destination": [
						"obj-22",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-34",
						3
					],
					"destination": [
						"obj-46",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-46",
						0
					],
					"destination": [
						"obj-22",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-37",
						0
					],
					"destination": [
						"obj-24",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-39",
						0
					],
					"destination": [
						"obj-24",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-40",
						0
					],
					"destination": [
						"obj-24",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-41",
						0
					],
					"destination": [
						"obj-24",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-44",
						0
					],
					"destination": [
						"obj-24",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-45",
						0
					],
					"destination": [
						"obj-24",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-46",
						0
					],
					"destination": [
						"obj-24",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-37",
						0
					],
					"destination": [
						"obj-26",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-39",
						0
					],
					"destination": [
						"obj-26",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-40",
						0
					],
					"destination": [
						"obj-26",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-41",
						0
					],
					"destination": [
						"obj-26",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-44",
						0
					],
					"destination": [
						"obj-26",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-45",
						0
					],
					"destination": [
						"obj-26",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-46",
						0
					],
					"destination": [
						"obj-26",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-37",
						0
					],
					"destination": [
						"obj-28",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-39",
						0
					],
					"destination": [
						"obj-28",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-40",
						0
					],
					"destination": [
						"obj-28",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-41",
						0
					],
					"destination": [
						"obj-28",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-44",
						0
					],
					"destination": [
						"obj-28",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-45",
						0
					],
					"destination": [
						"obj-28",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-46",
						0
					],
					"destination": [
						"obj-28",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-37",
						0
					],
					"destination": [
						"obj-30",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-39",
						0
					],
					"destination": [
						"obj-30",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-40",
						0
					],
					"destination": [
						"obj-30",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-41",
						0
					],
					"destination": [
						"obj-30",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-44",
						0
					],
					"destination": [
						"obj-30",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-45",
						0
					],
					"destination": [
						"obj-30",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-46",
						0
					],
					"destination": [
						"obj-30",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-37",
						0
					],
					"destination": [
						"obj-32",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-39",
						0
					],
					"destination": [
						"obj-32",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-40",
						0
					],
					"destination": [
						"obj-32",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-41",
						0
					],
					"destination": [
						"obj-32",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-42",
						0
					],
					"destination": [
						"obj-32",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-43",
						0
					],
					"destination": [
						"obj-32",
						0
					]
				}
			}
		],
		"parameters": {
			"obj-18": [
				"Access",
				"Access",
				0
			],
			"obj-20": [
				"Reach",
				"Reach",
				0
			],
			"obj-22": [
				"Allow Notes",
				"Notes",
				0
			],
			"obj-24": [
				"Allow Devices",
				"Devices",
				0
			],
			"obj-26": [
				"Allow Launch",
				"Launch",
				0
			],
			"obj-28": [
				"Allow Create",
				"Create",
				0
			],
			"obj-30": [
				"Protect Notes",
				"Protect",
				0
			],
			"obj-32": [
				"Auto Off",
				"Auto Off",
				0
			],
			"parameterbanks": {
				"0": {
					"index": 0,
					"name": "Main",
					"parameters": [
						"Access",
						"Reach",
						"Allow Notes",
						"Allow Devices",
						"Allow Launch",
						"Allow Create",
						"Protect Notes",
						"Auto Off"
					],
					"buttons": [
						"-",
						"Allow Notes",
						"Allow Devices",
						"Allow Launch",
						"Allow Create",
						"Protect Notes",
						"-",
						"-"
					]
				}
			},
			"inherited_shortname": 1
		},
		"dependency_cache": [],
		"latency": 0,
		"is_mpe": 0,
		"external_mpe_tuning_enabled": 0,
		"minimum_live_version": "12.2",
		"minimum_max_version": "9",
		"platform_compatibility": 0,
		"project": {
			"version": 1,
			"creationdate": 3590052493,
			"modificationdate": 3590052493,
			"viewrect": [
				0,
				0,
				300,
				500
			],
			"autoorganize": 1,
			"hideprojectwindow": 1,
			"showdependencies": 1,
			"autolocalize": 0,
			"contents": {
				"patchers": {}
			},
			"layout": {},
			"searchpath": {},
			"detailsvisible": 0,
			"amxdtype": 1633771873,
			"readonly": 0,
			"devpathtype": 0,
			"devpath": ".",
			"sortmode": 0,
			"viewmode": 0,
			"includepackages": 0
		},
		"autosave": 0
	}
}
