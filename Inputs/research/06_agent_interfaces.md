# 06. Agent interfaces for music software

Research date 2026-12-27. Tags: **VERIFIED** (primary source read), **REPORTED** (secondary source or abstract only), **MEMORY** (not checked), **UNKNOWN**. Section 7 onward is our design; numbers there marked *target* are not measurements. Numbers in brackets point to the sources at the end.

Limits: nothing was built or run for this note, and no server below was tested in Live. VERIFIED means "the source code or document says so", not "it works". Blocked hosts: ableton.com, arxiv.org, nvd.nist.gov, developer.chrome.com, docs.rs.

## 1. Conclusions

1. **Put a stdio MCP server in a separate binary; keep MCP out of the plugin.** The plugin runs a small local bridge. No HTTP and no TCP port.
2. **Talk to the plugin directly, not through Live.** The Live API reaches third-party plug-in parameters only after the user maps them in Configure mode, 128 at most (VERIFIED as Producer Pal's documentation [3]).
3. **Few tools.** Nine, not one per knob. Every call carries an explicit instance handle; there is no hidden "selected instance".
4. **Values carry units, and every write reports what landed.** Unknown ids and out-of-range values are refused with the correction in the error. Never clamp or guess silently.
5. **Our advantage is measuring.** The plugin sees its own input and output, so it can measure its effect on the same audio. Because our DSP is a pure Rust `Processor`, it can also try settings on captured audio without touching what the user hears (`ct_try`, section 9).
6. **Do not promise that an agent improves a mix.** The best evidence found says prompted listen-and-revise loops do not do so consistently [27].
7. **Off by default, visible when on, one click to stop, one click to revert.**

## 2. Existing DAW-level servers

| Project (commit read) | Route into the DAW | Auth and binding | Worth copying or avoiding |
|---|---|---|---|
| ahujasid/ableton-mcp 1.5.0, MIT [1] | Python stdio server, then TCP 9877 to a Remote Script | None. Now 127.0.0.1; a source comment says an earlier version bound every interface and so exposed it to the LAN | Queue on Live's main thread (64 pending, 8 per callback, 10 s timeout); undo step per mutation; read-back with rollback; accepts "-6 dB" and "2 kHz" by searching Live's display strings; anonymous telemetry **on** by default |
| Producer Pal 2.6.1, MIT [3] | Max for Live device, HTTP on 3350, optional Remote Script; Live 12.3+ | None, by design. Loopback default, Host/Origin guard, optional LAN mode | Best tool design found: about two dozen consolidated tools, display units, per-parameter `ok:false` with a reason |
| ulm0/ableton-live-mcp [5] | Extensions SDK, HTTP on 8722; Live 12.4.5+ | Host/Origin checks; optional bearer token | One batch is one undo step; pre-FX track render with peak/RMS; read-only and disabled-tool settings |
| OthmanAdi/loophole [6] | Extensions SDK, HTTP on 8420 | Mandatory token made on first run; Origin check | Best auth default among the Live servers |
| alaarab/livemcp, MIT [7] | Remote Script | not reviewed | 221 tools; offline docs search |
| dreamrec/LivePilot, **BSL-1.1** [8] | Remote Script and M4L | not reviewed | 474 tools behind a smaller default catalogue; before/after capture comparison. Do not reuse code |
| Simon-Kansara, uisato, ptaczek/daw-mcp [9] | AbletonOSC; Remote Script plus UDP; Bitwig and Ableton | not reviewed | uisato uses UDP for fast parameter moves |
| bonfire-systems/reaper-mcp, vecnode/dawmcp [10] | REAPER; REAPER file IPC and Audacity pipes | not reviewed | Rendering plus analysis; dawmcp is Rust with rmcp |
| Ardour, in-tree `mcp_http` [11] | libwebsockets HTTP, port 4820 | No Origin or token check found in the source, and no interface is set at context creation. libwebsockets then listens on all interfaces (MEMORY) | Shows that a mainstream DAW now ships MCP. Lists a bug where a bad route id silently resolved to another route |

All table rows VERIFIED from repository source or docs unless tagged otherwise.

- **ntworm** and **ekelly95**: two targeted searches found nothing. UNKNOWN whether they exist or were renamed.
- **AbletonOSC** [12]: UDP 11000 in, 11001 out, binds **0.0.0.0**, no authentication. VERIFIED. OSC also has no standard schema, acknowledgement or error reply (MEMORY), which is why agents work blind over it. Do not use OSC as the agent transport; it could be an opt-in feature for hardware controllers later.
- **Official Ableton MCP server**: none found. The Extensions SDK has been in public beta since June 2026 for Live 12.4.5 Suite. REPORTED [13].
- Extensions SDK beta 1: `renderPreFxAudio(track, start, end)` returns a file, and `withinTransaction` groups undo. VERIFIED from the SDK package vendored in [5]. It renders audio *before* the device chain, so it cannot measure our plugin. It cannot insert third-party plug-ins (VERIFIED as [5]'s documentation). Its licence forbids passing on the SDK outside your own application, and lets Ableton revoke it if a breach is not fixed within 14 days (VERIFIED). Do not vendor it.

## 3. Plugin-level prior art

**MAP Audio PAM and MFX** (commercial plugins, MIT npm packages; tarballs read, not run) [14]. The closest match to our plan. VERIFIED:
- Opt-in setting "MCP Bridge". Newline-delimited JSON on 127.0.0.1, default port 9847, next free port if taken.
- Each instance writes an owner-only registration file with port, pid, instance id, product and a random token. The client refuses symlinks, a wrong owner, group/world permissions, files over 16 KiB and dead pids.
- Authentication arrived only in server 1.28.0. Adding it later breaks old clients: **ship the token in version 1**.
- 173 tools in full mode; a newer mode exposes a core set plus `search`, `describe` and `run`. The surface outgrew what a model can hold.
- `select_instance` keeps hidden state in the server. `set_parameters` takes raw numbers, so units are the model's problem. No general parameter undo found.
- Good ideas: a one-call `situation` snapshot, and measurements with a staleness age (`ageMs`).

Others:
- **Pedal Synth / Pedal FX**: 55-tool MCP server that lets agents rebuild the signal path, with a separate probe plugin for mix measurement. REPORTED [15].
- **Space Dust MCP** [16]: edits preset files on disk, snapshots every change, offers undo and compare. No socket, no live view. VERIFIED.
- **mcpsynthcontroller** [17]: MCP to OSC `/setParameter name value` into a JUCE synth. VERIFIED.
- **ConjureDSP** (embedded MCP, 9 tools) [18] and **Headless Plugin Host** (validate and measure CLAP/VST3/AU in crash-isolated children) [19]. REPORTED.
- **shakfu/minihost** [20]: offline host with latency compensation and tail; sent parameters go through a lock-free ring and coalesce per block. VERIFIED.

## 4. What works and what fails

| Problem | Evidence | Our answer |
|---|---|---|
| **Success before landing** | ableton-mcp #134: message reads Live state before it is applied; #138: dropped notes reported as success. VERIFIED as open issues [2] | Return `landed` after the audio thread has run a block. Otherwise return `pending` |
| **Units and raw 0..1** | ableton-mcp needed 33 samples plus 48 bisection steps over display strings to turn "-6 dB" into a value [1] | We own the parameter table. Accept unit strings and convert exactly |
| **Invented names** | Producer Pal's evals: a value the model has just read beats schema prose (1/12 against 0/12 with extra docs); refusing with the right form in the error fixed it [4] | Exact ids only; the error lists close matches and the valid range |
| **Undo** | Without its Remote Script, Producer Pal's calls merge into one undo step; with it, an AI undo can still revert the user's own edit [3] | A journal of our own that refuses to overwrite later user edits |
| **Timeouts** | ableton-mcp returns "unknown outcome; do not automatically retry" once an operation has started [1] | Client-supplied `op_id`; repeating it returns the first result |
| **Overlapping calls** | Producer Pal had to queue writes one at a time and make reads wait [3] | One ordered queue per instance |
| **Cannot hear** | Live has no render API for M4L [3]; ableton-mcp records through a loopback driver on macOS [1] | Measure inside the plugin |
| **Tool overload** | 173 to 474 tools led MAP and LivePilot to add search layers [8][14] | Nine tools; detail on request |
| **Stale tool lists** | Claude Desktop caches definitions [3] | The list never changes at run time |
| **Louder sounds better** | Our reasoning; no source needed | Report loudness-matched differences |

Latency: no trustworthy round-trip benchmarks were found (UNKNOWN). The model's own turn is likely the largest part, so batching calls matters more than shaving socket time (inference).

Research:
- **MixAgent** (Oct 2026) [27], VERIFIED from the text: "Simply prompting an audio-language model to listen and revise does not consistently improve the mix." In an 11-person test three LLM baselines did not differ significantly from each other; a *trained* critic did better, and human mixes were still clearly better.
- **LLM2Fx** [28], VERIFIED via the alphaXiv text: zero-shot LLM EQ settings beat random (MMD 0.22 against 0.53). Reverb is harder, and examples cut its error from 0.45 to 0.28. **Ship worked recipes with every plugin.**
- InstructFX2FX [29]: incremental edits as a guard against drift over many turns. REPORTED (abstract).

## 5. MCP: current state

**Version 2026-07-28 is the latest release**; 2025-11-25 is the previous one. VERIFIED [21]. Changes that affect us:
- `initialize`, sessions and `Mcp-Session-Id` are gone. Each request carries version and client capabilities in `_meta`. Servers MUST implement `server/discover`.
- Every result needs `resultType`. List, read and discover results need `ttlMs` and `cacheScope`.
- The server cannot send requests. Extra input uses `resultType: "input_required"` and a retried call.
- Roots, Sampling, Logging and HTTP+SSE are deprecated. Tasks moved to an extension.
- Clients that support both eras try `server/discover`, then fall back to `initialize`. **Support both.**

**stdio rules** (VERIFIED [21]): one JSON-RPC message per line with no embedded newline; nothing else on stdout; logs on stderr; exit promptly when stdin closes; handle `notifications/cancelled`; expect restarts, so hold no state that matters.

**Tool rules** (VERIFIED [21]):
- Names SHOULD be 1 to 128 characters from `[A-Za-z0-9_.-]`, and the order SHOULD be deterministic. The list MUST NOT vary by connection or change as a side effect of a call.
- CORRECTED: the name and order rules were stated as if mandatory; the 2026-07-28 text makes them SHOULD. Follow them anyway.
- With `outputSchema`, `structuredContent` MUST conform; the server SHOULD also return the JSON as text.
- Bad input is a tool result with `isError: true` and text the model can act on, not a protocol error.
- State goes in explicit handles with a stated lifetime.
- Annotation defaults are pessimistic (`destructiveHint` and `openWorldHint` are true). Set all four. Clients treat them as untrusted hints.
- There should be a human in the loop and a visible sign when tools act.

**Design guidance** (VERIFIED [22]): few high-impact tools, clear namespaces, `concise`/`detailed` responses, truncation with advice (Claude Code limits responses to 25,000 tokens by default), corrective errors, evaluation on held-out tasks.

**rmcp** (VERIFIED [23]): version **3.17.0** (2026-12-22), Apache-2.0, MSRV 1.88, edition 2024. Implements 2026-07-28 and stays compatible with 2025-11-25 and earlier. Twelve minor releases since October: pin exactly.

```toml
rmcp = { version = "=3.17.0", default-features = false, features = ["server", "macros", "transport-io"] }
schemars = "1"
tokio = { version = "1", features = ["rt-multi-thread", "macros", "net", "io-util", "time"] }
```
Feature names VERIFIED in its `Cargo.toml`; this exact combination was **not compiled**.

```rust
#[tool_router(server_handler)]
impl Ct {
    #[tool(name = "ct_get", description = "...", annotations(read_only_hint = true, open_world_hint = false))]
    async fn get(&self, Parameters(a): Parameters<GetArgs>) -> Result<Json<GetResult>, ErrorData> { /* ... */ }
}
// main: Ct::new().serve(stdio()).await?.waiting().await?;   logs: stderr, ANSI off
```
The pattern follows its examples `counter_stdio.rs` and `structured_output.rs`. Check that domain errors come out as `isError: true` tool results; returning `ErrorData` yields a protocol error (MEMORY).

## 6. Security

| Incident | Lesson | Status |
|---|---|---|
| CVE-2025-49596, MCP Inspector < 0.14.1: remote code execution, no auth between client and proxy | Loopback is not a boundary. A web page could reach it (REPORTED [26]) | VERIFIED [25] |
| CVE-2025-52882, Claude Code IDE extensions: web pages could connect to the local WebSocket | WebSockets skip the same-origin policy | VERIFIED [25] |
| CVE-2025-66414 (TypeScript SDK), CVE-2025-66416 (Python SDK): DNS rebinding protection off by default | SDK defaults are not enough. stdio unaffected | VERIFIED [25] |
| CVE-2026-42559 / RUSTSEC-2026-0189, rmcp < 1.4.0: no Host check. In 3.17 `allowed_origins` is still empty by default, so Origin is not checked | Do not enable rmcp's HTTP server | VERIFIED [23][24] |
| CVE-2026-46409, OpenYak desktop <= 1.1.2: any web page to code execution through a loopback API | Exactly the desktop-app case | VERIFIED [25] |
| CVE-2026-26317 OpenClaw; CVE-2026-59950 Python SDK WebSocket; CVE-2026-34742 Go SDK | The pattern keeps returning | REPORTED |

No CVE or advisory was found for any Ableton MCP server. That is absence of reports, not evidence of safety.

The MCP security guide says local servers should use stdio, or, over HTTP, require a token or use restricted IPC such as Unix sockets. VERIFIED [21]. Chrome's local-network prompt helps, but its coverage is REPORTED only. Do not rely on it.

**Threat model**

| Attacker | Answer |
|---|---|
| Web page (CSRF, DNS rebinding, WebSocket) | No TCP listener. Browsers cannot open Unix sockets or named pipes (MEMORY) |
| Another machine on the network | Same; the Windows pipe rejects remote clients |
| Another user on the machine | Directory 0700, files and socket 0600, pipe ACL for the current user, peer-uid check, token |
| Malware running as the user | Out of scope: it can already read the user's files. Say so in the docs |
| Text injected through track names, preset names or imported presets | Return them as data fields, capped at 128 characters, control characters stripped. Never put them in tool descriptions |
| A confused or misled agent | No shell, no arbitrary paths, bounded levels, journal, Stop button |

## 7. Architecture

```
MCP client --stdio--> common-tone-mcp --Unix socket / named pipe--> bridge thread --atomics--> audio thread
(any agent)           (Rust, rmcp)                                   (one per loaded plugin binary)
                      offline engine linked in (ct_render, ct_describe without a DAW)
```

Rejected: MCP inside the plugin (tokio and a fast-moving SDK in every DAW process, one server entry per instance); localhost HTTP (section 6); a central daemon (extra process, lifetime problems).

### 7.1 One bridge per loaded binary
Forty instances must not mean forty threads. One reference-counted bridge serves all instances created from the same loaded binary. The first instance with access enabled starts it; the last one stops it. **Join the thread before CLAP `deinit` returns**, or the host may unload code that is still running. Use blocking I/O with a wake-up; tokio is not needed in the plugin.

With access Off: no thread, socket, file or capture memory. Provide a compile feature `agent-bridge` so packagers can leave it out.

### 7.2 Discovery
Runtime directory, created 0700:
- macOS: `~/.common-tone/run`. Unix socket paths are limited to about 104 bytes (MEMORY), so `~/Library/Application Support/...` is risky.
- Linux: `$XDG_RUNTIME_DIR/common-tone`, else `~/.common-tone/run`.
- Windows: `%LOCALAPPDATA%\Common Tone\run`, pipe `\\.\pipe\common-tone-<32 hex>`.

One file per bridge, written to a temporary name and renamed:

```json
{ "schema": 1, "endpoint": "a3f91c07.sock", "token": "<43 chars base64url, 32 random bytes>",
  "pid": 4711, "protocol": [1, 1], "started_at": "2026-12-27T10:00:00Z" }
```
It holds no track or project names. The server asks for instances over the socket, so the file never goes stale while the process lives.

The server must check, as MAP's client does: regular file, no symlink, own uid, no group/world bits, at most 16 KiB, pid alive, endpoint inside the runtime directory. Remove a file only if the pid is dead **and** connecting fails.

### 7.3 Authentication
- New random token per bridge start. Constant-time comparison. Never in the DAW project, presets, logs, tool results or error text.
- Windows: random pipe name, first-instance flag, remote clients rejected, ACL for the current user. Tokio's builder has these switches (VERIFIED [31]); `interprocess` 2.4.11 refuses remote clients by default and accepts a security descriptor (VERIFIED [30]).
- Three failed attempts close the connection. At most 4 clients per bridge.
- **Sandboxed hosts** (Logic and GarageBand AU processes) may not reach the directory: UNKNOWN. Failure must be silent for audio and visible in the panel: "This host blocks agent access."

### 7.4 Bridge protocol, version 1
One JSON object per line, UTF-8, at most 1 MiB, JSON-RPC 2.0 shape.

```json
{"id":1,"method":"hello","params":{"token":"...","protocol":[1,1],"client":"Claude Code","server_version":"0.1.0"}}
{"id":1,"result":{"protocol":1,"instances":[{"instance":"keel-7f3a","plugin":"keel","revision":41}]}}
{"id":2,"method":"set","params":{"instance":"keel-7f3a","op_id":"01JG...","if_revision":41,"changes":[{"id":"threshold","value":-18}]}}
```
- Methods: `hello`, `list`, `get`, `set`, `measure`, `try`, `undo`, `preset`, `bye`. Any method but `hello` before authentication closes the connection.
- Instance handles are slug plus random hex, live until the plugin is removed, and are not saved.
- Per instance: one ordered queue; reads wait for earlier writes. 20 writes/s, with a burst of 40, then an explicit `rate_limited` error with `retry_ms`.
- `op_id` results are kept for 10 minutes. A repeat returns the first result and changes nothing.
- `client` is self-reported. Show it as a label, not as proof of identity.

### 7.5 Threads and landing
1. The bridge validates the **whole** batch. One bad entry means nothing changes.
2. It stores all values, queues one closed gesture per changed parameter, and notes the engine's block counter.
3. After the counter has advanced by two blocks, the reply says `landed`. After 250 ms without that, it says `pending` with `host_not_processing`.
4. Nothing on the audio thread locks, allocates or waits.

clap-wrapper facts (VERIFIED [32]): gestures become VST3 `beginEdit/performEdit/endEdit`, delivered from an idle timer (10 ms macOS, 20 ms Windows) and only while the component is active. No use of VST3 group edits was found, so one batch may appear as several host undo steps. **Whether Live creates undo steps for plug-in gestures at all is UNKNOWN: test it.**

### 7.6 Fit with today's `ct-core`
Read on 2026-12-27 while the crate was still being written; recheck before acting.
- `Shared` already offers lock-free values, an edit queue and a `revision`. `ParamSpec` has ids, units, ranges and descriptions. `PluginDef` has a guide, presets and meters. That covers most of `ct_describe`.
- **Agents need a stricter parser.** `ParamSpec::parse` clamps to range and ignores unknown suffixes, so "100 Hz" on a millisecond parameter becomes 100 ms. Fine for a GUI text box, wrong for agents. Add `parse_strict` returning an error.
- **Percent is ambiguous.** Plain values are 0..1, but the text "0.5" parses as 0.5 %. In the agent API, percent parameters take 0..100 or "50 %", and the schema says so.
- `edits.push` drops entries when the queue (4096) is full. Losing an `End` leaves a gesture open. Reserve space for a whole batch before writing, or return `busy`.
- `revision` rises on every change from any source, host automation included. Undo needs the *source* of the last change per parameter (user, host, agent).
- The audio rings hold 8192 samples, about 0.17 s at 48 kHz, and may tear. That suits drawing, not LUFS. Measurement needs its own capture buffer.

## 8. Tools

Conventions:
- All tools set `openWorldHint: false`. Unknown fields are rejected (`additionalProperties: false`).
- `instance` is required wherever an instance is meant, even if only one exists.
- Values: a number in the declared unit, or a string with a unit.
- Results include `revision`. Lists cap at 50 with a cursor.
- Every tool takes `format: "concise" | "detailed"`, default concise.

| Tool | Purpose | read-only | destructive | idempotent |
|---|---|---|---|---|
| `ct_find` | Running instances and the plugin catalogue | yes | no | yes |
| `ct_describe` | Guide, parameters, recipes for one plugin | yes | no | yes |
| `ct_get` | Current values, meters, who changed what | yes | no | yes |
| `ct_measure` | Measure real audio: input, output, difference | yes | no | no |
| `ct_try` | Test settings on captured audio, inaudibly | yes | no | yes |
| `ct_set` | Change parameters as one transaction | no | no | yes, by `op_id` |
| `ct_undo` | Revert a transaction | no | no | yes |
| `ct_preset` | List, load, save | no | yes | no |
| `ct_render` | Offline render with no DAW | no | no | yes |

### 8.1 `ct_find`
```json
{"type":"object","additionalProperties":false,"properties":{
  "scope":{"enum":["running","catalogue"],"default":"running"},
  "query":{"type":"string","maxLength":100,"description":"Matches plugin, family, purpose, track name"},
  "cursor":{"type":"string"},"format":{"enum":["concise","detailed"],"default":"concise"}}}
```
Returns `instance, plugin, version, host, track, access, processing, playing, revision`. If empty, say why and what to do: "No instance has agent access. Open a Common Tone plugin and set Agent to Read or Control." Track name comes from `clap.track-info` and may be null.

### 8.2 `ct_describe`
```json
{"type":"object","additionalProperties":false,"required":["plugin"],"properties":{
  "plugin":{"type":"string","description":"Slug from ct_find, e.g. keel"},
  "params":{"type":"array","items":{"type":"string"},"maxItems":64,"description":"Only these ids; omit for all"},
  "format":{"enum":["concise","detailed"],"default":"concise"}}}
```
Per parameter: `id, name, unit, min, max, default, choices, scale, group, macro, desc`. Also the guide, two to four recipes ("tighten a boomy kick: ..."), and what to measure. It works with no DAW open.

### 8.3 `ct_get`
Input: `instance`, optional `params`. Returns `{id, value, unit, text, changed_by, automated}`, meters with units, latency, tail, last agent transactions, `revision`. `automated` may be unknown: hosts do not have to tell us.

### 8.4 `ct_set`
```json
{"type":"object","additionalProperties":false,"required":["instance","changes","reason"],"properties":{
  "instance":{"type":"string"},
  "changes":{"type":"array","minItems":1,"maxItems":64,"items":{
    "type":"object","additionalProperties":false,"required":["id","value"],"properties":{
      "id":{"type":"string","description":"Exact id from ct_describe"},
      "value":{"type":["number","string","boolean"],"description":"Number in the declared unit, or text with a unit: \"-6 dB\", \"2 kHz\", \"1/8\""}}}},
  "reason":{"type":"string","maxLength":120,"description":"Shown to the user in the plugin window"},
  "if_revision":{"type":"integer"},
  "op_id":{"type":"string","maxLength":64}}}
```
```json
{"status":"landed","transaction":"tx-18","revision":44,
 "changes":[{"id":"threshold","from":-12.0,"to":-18.0,"unit":"dB","text":"-18.0 dB"}],
 "next":"Call ct_measure with since_transaction tx-18."}
```
Errors (tool results with `isError: true`; nothing changed):

| Code | Example text |
|---|---|
| `unknown_param` | No parameter "thresh" on keel. Close matches: threshold (dB, -60 to 0). |
| `out_of_range` | release = 5 s is above the maximum 2000 ms. |
| `wrong_unit` | attack takes ms or s, not Hz. |
| `conflict` | The user changed ratio after your last read. Now 4:1, revision 47. |
| `read_only` | The user allows reading only. Ask them to choose Control in the plugin. |
| `level_jump` | Predicted +9.2 LU, limit +6. Lower output by about 4 dB or ask the user. |
| `user_holding` | The user is moving threshold now. |

Relative changes ("2 dB more") are left out of version 1: an uncertain retry would apply them twice.

### 8.5 `ct_measure`
```json
{"type":"object","additionalProperties":false,"required":["instance"],"properties":{
  "instance":{"type":"string"},
  "seconds":{"type":"number","minimum":0.4,"maximum":30,"default":8},
  "since_transaction":{"type":"string","description":"Wait until this change has settled, then measure"},
  "compare_to":{"type":"string","description":"Earlier measurement id, kept 30 minutes"},
  "format":{"enum":["concise","detailed"],"default":"concise"}}}
```
Returns a measurement id, transport span, `input`, `output`, `effect` (output minus input), and `warnings`.

### 8.6 `ct_try`
Input: `instance`, `candidates` (1 to 4 `changes` lists, same shape as `ct_set`), `seconds` (1 to 20). Renders the current settings and each candidate over the **same** captured input. Returns the metrics and differences for each. Nothing audible changes.

### 8.7 `ct_undo`
Input: `instance`, `transaction` or `"all"` (since agent access began), `force` (default false). If the user or host has since changed an affected parameter, that parameter is left alone and listed under `kept_user_edits`. An undo is itself a transaction, so it can be undone.

### 8.8 `ct_preset`
`action`: `list | load | save`. Loading is one journalled transaction. Saving writes only to the user preset folder, takes a name, never a path, and never overwrites. There is no delete.

### 8.9 `ct_render`
Input: `plugin`, `changes` or `preset`, `source` (`impulse, sine_1k, sweep, pink, drum_loop, bass_loop, chord, notes`, or a file name inside `~/Common Tone/Agent Audio`), `seconds` (at most 60), `sample_rate`, `write_wav`. Returns metrics and a `resource_link` to the WAV if requested.

## 9. Feedback loop

### 9.1 Metrics

| Group | Fields | Note |
|---|---|---|
| Loudness | `momentary_max`, `short_term_max`, `integrated`, `lra` | BS.1770 / R128 through `ebur128` 0.1.11, MIT; its README claims the EBU 3341/3342 tests pass [33]. LRA is null for short windows (needs about 60 s to settle, per MAP's docs [14]) |
| Peaks | `true_peak_dbtp`, `sample_peak_dbfs`, `clipped_samples` | |
| Dynamics | `rms_dbfs`, `crest_db`, `plr_db` | State the definitions: crest = sample peak minus RMS |
| Spectrum | seven bands concise; 31 third-octave bands detailed; `centroid_hz`, `tilt_db_per_oct` | Relative to total level, so gain does not look like tone |
| Stereo | `correlation`, `correlation_below_120hz`, `side_to_mid_db`, `balance_db` | Null, not 0, for silence |
| Health | `dc_offset`, `silent_fraction`, `nonfinite_blocks`, `dropped_samples` | |
| Plugin | gain reduction mean/max, voices, latency | From `MeterSpec` |

Numbers come with units and two significant decimals at most. Every measurement states its span, sample count, and whether the transport was playing.

### 9.2 Three ways to compare, best first
1. **`ct_try` (same input, exact).** Our `Processor` is plain Rust, so the bridge thread can create a second engine, feed it the captured input, sidechain, notes and transport, and measure the result. Rules: warm up on earlier audio at least as long as the tail; compare candidates with a fresh render of the *current* settings, not with live output, because free-running LFOs and random seeds differ; drop to low priority and stop if the plugin window's load meter rises.
2. **Input against output, same moment.** Align by latency. Shows what the plugin does now, on any material.
3. **Before and after in live playback.** Valid only if the input matches. Mark `comparable: false` when the transport span differs, or when input loudness differs by more than 1 LU or any band by more than 3 dB (*starting values, to be tuned*).

Capture: last 30 s of input and, for effects, sidechain, in memory. Stereo float at 48 kHz is about 11.5 MB per stereo stream. Allocate only when access is on. Audio never leaves the process except as metrics. Sending audio to a model is not in version 1; it would need separate consent.

Always give both `delta` and `delta_loudness_matched`: subtract the integrated-loudness difference before comparing peaks and bands.

### 9.3 The loop we teach
State a goal as a number or a comparison; `ct_describe`; `ct_measure`; `ct_try` two to four candidates; `ct_set` one; `ct_measure`; stop. At most three rounds, then ask the user to listen with the A/B button. If the target is not measurable ("warmer"), say which proxy is used and that it is a proxy. Put this in the server instructions and in a shipped agent skill.

### 9.4 Offline rendering
- **Own plugins:** link the plugin registry into `common-tone-mcp` and run the same `Engine`. No plugin host needed, and a plugin needs no DAW to be described or tested.
- **Shipped binaries:** CI should also render through the real CLAP with `clack-host` in a child process and compare the result with the direct engine. This finds shell bugs. `clack` covers `render`, `params` and `state`, and includes a host example (VERIFIED [34]).
- Fixed seeds, declared block size, latency removed, tail included. WAV by `hound` (Apache-2.0). Test loops must be generated by us or CC0.

## 10. Guardrails

1. **Consent.** Panel switch with Off / Read / Control. Off is the default. The choice can become the machine default. It is never stored in a Live Set, so opening someone else's project cannot enable access. `COMMON_TONE_AGENT=off` overrides everything.
2. **Indicator.** While a client is connected, the header shows its name and access level. Each change shows the reason, highlights the moved controls for a few seconds, and appears in a list.
3. **Stop and Revert** sit in the header. Stop drops the client, closes gestures and blocks new writes until the user turns access on again. It takes effect at once, not at the end of a batch.
4. **The user wins.** A control being touched cannot be written. A user edit is never undone without `force`.
5. **Level.** Before a `ct_set`, predict the change with `ct_try` on captured audio. Refuse above +6 LU or a true peak above max(0 dBTP, current peak + 3 dB). With no captured audio, limit the summed increase of gain-type parameters to 6 dB per call. *Limits are starting values.*
6. **Backstop.** For 2 s after an agent write, watch the output. If it passes the limit, fade to the previous settings and mark the transaction `reverted_for_level`. **Do not leave a hidden limiter in the signal path**: it would colour the sound, and an exported mix would differ from what was heard. Backstop off when the host renders offline.
7. **Feedback parameters.** Delay and reverb feedback can grow slowly past a 2 s check. Cap agent-set feedback below self-oscillation unless the user allows it, and use a longer watch time.
8. **Gestures always close**, including on error, disconnect, deactivation and plugin removal.
9. **No** shell, eval, network access, telemetry, arbitrary paths, preset deletion or changes to other vendors' plugins.
10. **Confirmation happens in the plugin window**, not through the MCP client: a client may be set to approve everything.

## 11. CLAP extensions

| Extension | Use | Reach |
|---|---|---|
| `remote-controls/2` | Pages of up to 8 parameters | CLAP hosts only. **clap-wrapper does not map it to VST3 or AU** (VERIFIED [32]), so Live and Push do not see it. In Live, order matters instead: the eight macros first |
| `preset-discovery/2` + `preset-load` | Descriptions and tags for our recipes | CLAP hosts; clap-wrapper indexes it into a VST3 program list and AU factory presets. Preset numbers depend on sorted order, so adding presets can shift them. CORRECTED (omission): it also adds one VST3 parameter, so count it against the 64 limit (file 01, section 5.3) |
| `param-indication/4` | The host shows mapped or automated controls | Helps `automated` in `ct_get` where supported |
| `track-info/1` | Track name for `ct_find` | clap-wrapper fills it from VST3 channel context. Whether Live sends it: UNKNOWN |
| `render/1` | Realtime or offline | Turns the backstop off |
| `undo/4` | **Still draft**, absent from clack | Do not depend on it |

VERIFIED from the CLAP 1.2.11 headers, clack and clap-wrapper 0.18.0 source [32][34][35], except where tagged.

One remote-controls table can feed four places: CLAP pages, the GUI, Push banks in the Max devices, and `ct_describe`.

## 12. Max for Live and Push 3 standalone

- VST and AU do not run on Push 3 standalone (note 01), so this bridge does not exist there.
- Do not put a socket or Node server in our Max devices. Give each parameter a clear long name, short name, unit and range. Existing Live servers such as Producer Pal can then control them, since device parameters are native Live parameters.
- **Do not build another Live control server.** Clips, tracks and scenes are well covered. Document using both side by side: theirs for the Set, ours for sound and measurement.
- For VST3 in Live, those servers see only panel parameters. Another reason to keep each plugin at 64 or fewer, where the panel fills by itself (note 01).

## 13. Build order and tests

1. `parse_strict`, change source per parameter, block counter, capture buffer (`ct-core`).
2. Metrics crate with reference tests: EBU signals, sine crest 3.01 dB, correlation +1 / -1 / about 0.
3. `common-tone-mcp` with `ct_find` (catalogue), `ct_describe`, `ct_render`. Useful with no DAW, and testable in CI.
4. Bridge, discovery, authentication, `ct_get`, `ct_set`, `ct_undo`; panel with indicator and Stop.
5. `ct_measure`, `ct_try`, level prediction, backstop.

| Test | Pass condition |
|---|---|
| Audio thread under real-time sanitizer, bridge hammered | No allocation or lock |
| 40 instances opened and closed 100 times | No leaked thread, socket or file; no crash on unload |
| Bad token, symlink, wrong mode, oversized or truncated line, 10,000 requests/s | Refused; audio unaffected |
| Disconnect mid-batch, or deactivate during a gesture | Every gesture closed |
| Same `op_id` twice | One change |
| User edit between write and undo | User value kept |
| stdio conformance, both protocol eras | Nothing but JSON-RPC on stdout |
| Idle bridge, 40 instances | Under 0.1 % CPU (*target*) |
| `ct_set` round trip without the model | Under 50 ms at a 512-sample block (*target*) |
| Agent evaluation: 30 held-out tasks ("cut 3 dB at 300 Hz") | Track right parameter, right unit, number of calls, wrong claims of success |

Manual in Live 12 and 13, macOS and Windows: does an agent change appear as undo steps, and how many; does it record automation; what happens with the device off; is the track name sent.

## 14. Open questions

1. Does Live create undo steps from VST3/AU gestures, and does it group them?
2. Do sandboxed AU hosts allow a socket and a file in the user's home folder?
3. Does Live keep processing a plugin when the transport is stopped, so that writes land?
4. Does Live pass the track name to VST3 plugins?
5. How close is `ct_try` to live output for modulated and random processors? Needs a tolerance per plugin.
6. Can two MCP clients work on one instance without confusing the user? Version 1 could allow one writer.
7. Which clients already use the 2026-07-28 protocol? Not surveyed.
8. Do ntworm and ekelly95 servers exist? Links from whoever listed them would settle it.
9. Ardour's MCP port: confirm at run time whether it listens beyond loopback, then report it privately to the project if so.

## Sources

Commits are those read on 2026-12-26/27.

1. https://github.com/ahujasid/ableton-mcp (b13266a)
2. https://github.com/ahujasid/ableton-mcp/issues (#134, #138, #136, #7)
3. https://github.com/adamjmurray/producer-pal (44f65e2): SECURITY.md, docs/support/known-issues.md, decision records 0008, 0022, 0059, 0061
4. Same repository, dev/quality/eval-findings
5. https://github.com/ulm0/ableton-live-mcp (6c9f554), including its vendored Extensions SDK 1.0.0-beta.1 and licence
6. https://github.com/OthmanAdi/loophole (2c41fd7)
7. https://github.com/alaarab/livemcp (16c666b)
8. https://github.com/dreamrec/LivePilot (86743d3)
9. https://github.com/Simon-Kansara/ableton-live-mcp-server ; https://github.com/uisato/ableton-mcp-extended ; https://github.com/ptaczek/daw-mcp
10. https://github.com/bonfire-systems/reaper-mcp ; https://github.com/vecnode/dawmcp (ae197c8)
11. https://github.com/Ardour/ardour (60aa26b), libs/surfaces/mcp_http (mcp_http_server.cc, ISSUES.md)
12. https://github.com/ideoforms/AbletonOSC (0ca6821), osc_server.py
13. https://www.ableton.com/en/blog/introducing-extensions-sdk (search result only; host blocked)
14. https://www.npmjs.com/package/@map-audio/pam-mcp-server (1.28.0) ; https://www.npmjs.com/package/@map-audio/mfx-mcp-server (0.5.0)
15. https://synthtopia.com/content/2026/12/21/pedal-lets-ai-agents-rebuild-audio-plugin-signal-paths-inside-your-daw
16. https://github.com/jwang47/Space_Dust_Synthesizer_MCP (0c07b93)
17. https://github.com/tylersfoster/mcpsynthcontroller
18. ConjureDSP, forum post on gearspace.com (search result only)
19. https://mcpmarket.com/server/headless-plugin-host
20. https://github.com/shakfu/minihost (5fd9e07)
21. https://github.com/modelcontextprotocol/modelcontextprotocol (b1d8a2d), docs/specification/2026-07-28: changelog, basic/transports/stdio, server/tools; security best practices tutorial. Web: https://modelcontextprotocol.io/specification/2026-07-28/changelog
22. https://www.anthropic.com/engineering/writing-tools-for-agents
23. https://github.com/modelcontextprotocol/rust-sdk (19201ed) ; https://crates.io/crates/rmcp
24. https://github.com/rustsec/advisory-db (RUSTSEC-2026-0189, -0457, -0461, -0462)
25. https://github.com/advisories/GHSA-7f8r-222p-6f5g ; https://github.com/advisories/GHSA-9f65-56v6-gxw7 ; https://github.com/advisories/GHSA-w48q-cv73-mx4w ; https://github.com/advisories/GHSA-9h52-p55h-vw2f ; https://github.com/openyak/openyak/security/advisories/GHSA-ccxp-q2w5-27jw
26. Oligo Security and The Hacker News on CVE-2025-49596 (oligo.security, thehackernews.com; secondary)
27. MixAgent, "Agentic Music Post-Production", arXiv 2610.29093 (read through alphaXiv)
28. LLM2Fx, arXiv 2505.20770 (through alphaXiv)
29. InstructFX2FX, arXiv 2606.22005 (abstract). Related, titles or abstracts only: LLM2Fx-Tools 2512.01559, TimberAgent 2603.09332
30. https://github.com/kotauskas/interprocess (named-pipe listener options)
31. https://github.com/tokio-rs/tokio, tokio/src/net/windows/named_pipe.rs
32. https://github.com/free-audio/clap-wrapper (c3a2531, 0.18.0)
33. https://crates.io/crates/ebur128 (0.1.11)
34. https://github.com/prokopyl/clack (27ca283)
35. https://github.com/free-audio/clap (e065777, 1.2.11)

Companion note: `01_platform.md` in this folder (Live, Push and wrapper facts).
