# Bridge

Lets an AI agent on your computer look at your Live Set and, if you allow it, change it. Off until you switch it on. Your sound is not touched.

**Not yet tried in Live.** Everything here was tested against a simulated Live. Work through `CHECKS.md` first, with a copy of a Set.

## Set up once (Windows)

1. Install Node.js 18 or later from nodejs.org. The agent's side needs it; Live's side uses the Node inside Max.
2. Put `Bridge.amxd` in your User Library and `common-tone-live-mcp.js` in a folder that stays, for example `C:\Common Tone\`.
3. Tell your agent program to start it.
   - Claude Code: `claude mcp add common-tone-live -- node "C:\Common Tone\common-tone-live-mcp.js"`
   - Programs with a JSON settings file:
     ```json
     {"mcpServers": {"common-tone-live": {"command": "node", "args": ["C:\\Common Tone\\common-tone-live-mcp.js"]}}}
     ```

## Every time

1. Drop Bridge on any track. One per Set is enough.
2. Turn **Access**, the first encoder on Push, to **Read** or **Control**.
3. Ask your agent, for example: "What is in this Set?" or "Make the selected clip less busy."

When a clip is open, `live_selection` reports the current Set tempo in quarter notes per minute, the Set meter and the clip meter when available. Prefer the clip meter when editing its bars. Read again to pick up changes. This is a snapshot at the time of the request.

To stop, turn Access to Off or switch the device off. Both work at once.

## The eight controls

| Encoder | | |
|---|---|---|
| 1 | Access | Off, Read or Control. Off again each time a Set opens |
| 2 | Reach | Changes anywhere in the Set, or only on Bridge's own track |
| 3 to 6 | Notes, Devices, Launch, Create | What Control may do. Switch Launch off while you perform |
| 7 | Protect | Agents may add notes but not remove or change yours |
| 8 | Auto Off | Ends access after a quiet time |

Undo in Live or on Push takes an agent's change back. The agent can also take back its own changes, but never over something you have edited since. Starting or stopping clips cannot be undone.

## If it does not work

Run `node "C:\Common Tone\common-tone-live-mcp.js" --check`. It says in one line whether Bridge can be reached, and what to do if not.

## What protects you

- No network port. The two sides talk through a named pipe (a Unix socket on a Mac) with a random name.
- The name and a random key are in `%LOCALAPPDATA%\Common Tone\run\live` (`~/.common-tone/run/live` on a Mac), readable only by you. They are new each time and deleted at Off.
- A Set, its automation or a macro cannot switch access on. An agent cannot change Bridge itself.
- `COMMON_TONE_AGENT=off` in your environment keeps Bridge off altogether.
- Not covered: programs that already run under your own account can read your files, this key included.
- What the agent reads (names, notes, settings) goes to whoever runs that agent.

It does not run on Push 3 without a computer.

## For developers

`python3 build.py bridge --test` builds and tests it like every other device, and also writes `agent/common-tone-live-mcp.js`, the program for the agent's side. `check/validate.py` checks the program inside `node.script`: it must be in the device, parse, need only Node's own modules and `max-api`, and not start by itself.

| File | Runs in | Job |
|---|---|---|
| `logic.js` | Max, beside Live | All decisions and all work on the Set |
| `server.js` | node.script | The pipe, the key, limits. Makes no decisions about Live |
| `mcp.js` | the agent's side | Model Context Protocol on stdin and stdout |
| `tools.json` | both ends | The nine tools and their argument rules |
| `sim_live.mjs`, `max_stub.cjs` | tests | Simulated Live, simulated Node for Max |
