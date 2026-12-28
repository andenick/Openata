# Common Tone and AI agents

An agent such as Claude can look at the Common Tone plugins in your project, measure what they do to the sound, try settings without you hearing them, and change them. It can also search all presets and kits, set up movement (LFOs, steps and so on), and render any plugin without a DAW. The same functions are available as commands for you and your scripts.

Everything goes through one program, `common-tone`. It runs on your computer and opens no network port.

## Setting up

**1. Install the program.** The setup program and `Technical/scripts/install.py` put it here, together with the plugins:

| | Setup program | `install.py` |
|---|---|---|
| Windows | `C:\Program Files\Common Tone\common-tone.exe` | `%LOCALAPPDATA%\Programs\Common Tone\common-tone.exe` |
| macOS | `/Applications/Common Tone/common-tone` | `~/.local/bin/common-tone` |
| Linux | `~/.local/bin/common-tone` | `~/.local/bin/common-tone` |

`install.py` installs what `Technical/scripts/bundle.py` built, and prints the full path.

To build only the program you need [Rust](https://rustup.rs) and a few minutes. This one goes to `~/.cargo/bin`, which is on your search path already:

```sh
cargo install --path Technical/crates/ct-agent
common-tone --version
```

**2. Let agents in.** Agents are locked out until you do one of these:

- In a plugin window, click **Agent** and choose **Read** (look and measure) or **Control** (also change settings). This counts for that one instance.
- For every plugin you open from now on: `common-tone agent enable`, or `common-tone agent enable --read-only`.

`common-tone agent status` shows the current default, `common-tone agent disable` turns it off again. Plugins that are already open keep their own setting.

Rendering without a DAW needs no permission.

**3. Connect your agent.** It starts the program itself. If your terminal does not find `common-tone`, write the full path from the table instead.

Claude Code:

```sh
claude mcp add --scope user common-tone -- common-tone mcp
```

Claude Desktop (`claude_desktop_config.json`, reachable under Settings, Developer), Cursor (`~/.cursor/mcp.json`) and most other clients:

```json
{
  "mcpServers": {
    "common-tone": {
      "command": "/full/path/to/common-tone",
      "args": ["mcp"]
    }
  }
}
```

Desktop programs often do not know your terminal's search path, so write the full path. `which common-tone` (macOS, Linux) or `where common-tone` (Windows) prints it. In Windows paths, double every backslash.

Any client that can start a local MCP server works. Clients that only connect to web addresses do not.

**4. Try it.** Play your project and ask: "Which Common Tone plugins are open, and what are they doing to the sound?"

## Who can do what

- **Off is the default.** A plugin set to Off does not appear in any list. If no plugin has access on, nothing is listening at all.
- **Access is never saved in a project.** Opening someone else's project cannot let an agent in.
- **Only you can grant access**, in the plugin window or with `common-tone agent enable`. An agent that can run commands on your computer could run that command too. If that worries you, start your DAW with the environment variable `COMMON_TONE_AGENT=off`, which overrides everything.
- **Only your user account can connect.** Plugins listen on a local socket (macOS, Linux) or a named pipe (Windows) and ask for a random password, which is new each time and stored in a file only you can read. This does not protect you from other programs running under your own account: they can read whatever you can.
- **You see what happens.** The plugin window shows who changed what and why, and whether anybody can connect at the moment. Each change is one undo step. Agents cannot write to a knob while you hold it, and undoing an agent's work leaves your own edits alone.
- **Volume is guarded.** A change is refused if it would make the sound more than 6 LU louder, or push the true peak above full scale and more than 3 dB above where it was. Movement counts at its loudest point, even if it takes a minute to get there. If the output still turns out much too loud in the first 8 seconds, or during the first full cycle of a slower movement, the change is taken back. Presets are only covered by this second check. This is a safety net, not a limiter: keep your monitors at a sane level.
- **Files.** An agent can write WAV files to one folder (`Renders` in the Common Tone folder, or what you pass as `common-tone mcp --out-dir`) and save presets under new names. It replaces a render only when it asks to, never replaces a preset, and cannot delete anything.
- **Leaving it out.** `Technical/scripts/bundle.py --no-agent` builds plugins that contain no code for agents. The Agent button then says so.
- **What leaves your computer.** Audio stays here. Measurements, settings, plugin names and track names go to the agent, and so to whichever company runs its model.

The Common Tone folder is `~/Library/Application Support/Common Tone` on macOS, `%APPDATA%\Common Tone` on Windows and `~/.config/Common Tone` on Linux.

## What an agent cannot do

- **It cannot hear.** It reads numbers: loudness, peaks, dynamics, ten frequency bands, stereo, pitch. "3 dB less at 200 Hz" can be checked. "Warmer" cannot, and an agent should tell you which number it uses in its place. You decide whether it sounds good.
- It sees Common Tone plugins only. It does not see other plugins, clips, faders, automation or the arrangement.
- It cannot press play, add or remove plugins, or record notes. To measure an effect, the music has to play.
- It cannot tell your edits from the host's automation: both are reported as "user or host". A change to an automated parameter lasts until the automation moves it again.
- `ct_try` uses recorded input for effects. For instruments it plays a built-in phrase, because the notes of your project are not recorded. Sidechain signals are not recorded either, and the camera counts as switched off. Movement starts at the first beat of the song.
- `ct_measure` compares two moments of live playback. If the music differs, the answer says so. `ct_try` is exact, because it uses the same input for everything.

## Tools

All take `format`: `concise` (default) or `detailed`.

| Tool | What it does | Main inputs |
|---|---|---|
| `ct_find` | Running instances; or all plugins, all factory presets or all kits, searched by purpose, mood, genre or tag | `scope`: `running`, `catalogue`, `presets` or `kits`, `query` |
| `ct_describe` | Guide, parameters with units and ranges, presets by group, meters, what can move; or the tracks of a kit | `plugin` and `params`, or `kit` |
| `ct_get` | Current values, movement, meters, recent agent changes | `instance`, `params` |
| `ct_measure` | Measures input, output and the difference while music plays | `instance`, `seconds` (0.4 to 30), `since_transaction`, `compare_to` |
| `ct_try` | Compares up to four alternatives over the same recorded input, silently | `instance`, `candidates` (each with `changes`, `movement` or both), `seconds` (1 to 20) |
| `ct_set` | Changes parameters, movement or both as one step, all or nothing | `instance`, `changes`, `movement`, `reason`, `if_revision`, `op_id` |
| `ct_undo` | Takes back one agent change, or all | `instance`, `transaction` (`tx-3` or `all`), `force` |
| `ct_preset` | Lists, reads, loads or saves presets, with their movement | `action`, `instance` or `plugin`, `query`, `name` |
| `ct_render` | Runs a plugin with no DAW, measures it and saves a WAV | `plugin`, `preset`, `changes`, `movement`, `source` or `notes`, `seconds` (up to 60), `file`, `overwrite` |

**Values** are absolute and best written as text with a unit: `"-6 dB"`, `"2 kHz"`, `"120 ms"`, `"30 %"`, `"20 L"`. Choices go by name, switches by true or false. A bare number counts in the parameter's unit, so `-6` for a gain is -6 dB. Percent and pan are the exception: a bare number is refused with the code `ambiguous`, because 0.3 means 30 % in `presets.json` but 0.3 % when typed into a knob. The answer spells out both. What a tool shows can be written back as it is.

**Movement** is written as in `presets.json`, described in [PRESET_GUIDE.md](PRESET_GUIDE.md):

```json
{"lfo1": {"shape": "Triangle", "length": "2 bars"},
 "routes": [{"from": "lfo1", "to": "cutoff", "depth": 0.2}]}
```

`depth` runs from -1 to 1 as a share of the knob's travel, so 0.2 is 20 %. In `ct_set`, what is left out stays as it is. A route replaces the one with the same `from` and `to`, depth 0 removes it, `null` puts a section back to its default, and `"routes": null` stops all movement. `ct_describe` lists everything that can move a knob. `ct_get` shows a recorded loop as 16 of its 128 points; `detailed` shows all.

**Notes** are `KEY@START:LENGTH` in beats, with an optional velocity from 1 to 127: `"C3@0:1 E3@1:0.5:90"`. C3 is middle C, as in Live.

**Differences** come twice: as they are, and with the loudness difference taken out, because louder always seems better. A band without a number is one that nobody could hear in either recording.

**Refusals** carry a code and say what to do instead. Nothing has changed when you get one.

| Code | Meaning |
|---|---|
| `no_instances`, `unknown_instance` | Nothing is open to agents, or the handle is out of date: use `ct_find` |
| `unknown_param`, `out_of_range`, `wrong_unit`, `bad_value`, `bad_movement` | The answer names the closest parameter, the valid range or the right form |
| `ambiguous` | A bare number for percent or pan: add the unit |
| `read_only`, `access_removed` | You allow reading only, or switched access off |
| `user_holding`, `conflict` | You are moving that control or recording a movement, or changed it since `if_revision` |
| `level_jump` | It would be too much louder |
| `rate_limited`, `busy` | Wait `retry_ms` and repeat |
| `exists`, `bad_name` | Names must be new, and must not be paths |

## Three recipes

The numbers are from real sessions with the built-in test sounds.

### 1. "The bass is boomy. Fix it."

Contour, the equaliser, sits on the bass track. Agent access is Control and the track is playing.

1. `ct_find` with `{"query": "bass"}` returns the handle `contour-77e017`.
2. `ct_describe` with `{"plugin": "contour"}` gives the ids: `low_gain` in dB, `low_freq` in Hz.
3. `ct_measure` with `{"instance": "contour-77e017", "seconds": 4}` returns measurement `m-1`. The loudest band by 6 dB is 50 to 100 Hz.
4. `ct_try` two depths over the same four seconds:

   ```json
   {"instance": "contour-77e017", "seconds": 4, "candidates": [
     {"changes": [{"id": "low_freq", "value": "80 Hz"}, {"id": "low_gain", "value": "-3 dB"}]},
     {"changes": [{"id": "low_freq", "value": "80 Hz"}, {"id": "low_gain", "value": "-6 dB"}]}]}
   ```

   | At equal loudness | 20-50 Hz | 50-100 Hz | 200-800 Hz | Overall |
   |---|---|---|---|---|
   | -3 dB | -1.5 dB | -0.7 dB | +1.2 dB | -1.2 LU |
   | -6 dB | -3.1 dB | -1.4 dB | +2.3 dB | -2.3 LU |

5. `ct_set` the second one with the reason "less boom under 100 Hz". It returns `landed` and `tx-1`.
6. `ct_measure` with `"since_transaction": "tx-1", "compare_to": "m-1"` shows -3.0 dB, -1.4 dB and +2.3 to +2.4 dB: what the trial promised, now in the live sound.
7. The agent stops and asks you to listen. `ct_undo` with `tx-1` brings back the old sound for comparison.

### 2. "Make me a kick in A that small speakers can play." No DAW.

1. `ct_find` with `{"scope": "catalogue", "query": "kick"}` finds Thud.
2. `ct_describe` with `{"plugin": "thud"}` explains that `tune` is the resting pitch for key C1. A0 is 55 Hz. `click` is what small speakers can play.
3. `ct_render` with

   ```json
   {"plugin": "thud", "notes": "C1@0:1", "changes": [{"id": "tune", "value": "55 Hz"}], "file": "kick a"}
   ```

   measures a pitch of 55.2 Hz, A0 and 6 cents.
4. The same with `click` at `"70 %"` and `"file": "kick b"`: the bands from 1.6 to 6.4 kHz rise by 6 to 7 dB, while loudness and the 50 to 100 Hz band stay the same.
5. Both files are in the render folder. You choose by ear and drag one into your project.

### 3. "Glue my drum bus and show me exactly what it did." From the terminal.

Export the drums as `drums.wav`, then:

```sh
common-tone render --plugin squeeze --set "threshold=-26 dB" --set "attack=20 ms" --set "output=-3 dB" \
    --in drums.wav --out glued.wav
common-tone compare drums.wav glued.wav
```

The first command reports the plugin's own meters. `average_reduction` peaks at 6.1 dB. Squeeze's guide suggests 2 to 4 dB for glue, so -20 dB (peak 3.6 dB) is closer. The second command prints facts:

```text
3.2 LU quieter overall.
2.9 to 4.4 dB more at 200-800 Hz after matching loudness.
2.7 dB less at 50-100 Hz after matching loudness.
Peaks stand 6.4 dB further above the average level.
```

So the drums became more dynamic, not less: the attack of 20 ms lets each hit through and then pulls down what follows. With 1 ms the last line reads 3.8 dB. Whether that is the glue you wanted is for your ears. Add `--json` to any command to use it in a script; failed commands end with exit code 1.

## Commands

```text
common-tone list [QUERY] [--all]        running instances, or the whole suite
common-tone presets QUERY               factory presets of all plugins, by use, mood, genre or tag
common-tone kits [QUERY]                presets of several plugins that belong together
common-tone kit NAME                    its tracks, plugins, presets and fader positions
common-tone describe PLUGIN
common-tone get INSTANCE [ID ...]
common-tone set INSTANCE ID=VALUE ... [--movement JSON] [--reason TEXT]
common-tone measure INSTANCE [--seconds 8] [--since TX] [--compare-to MEASUREMENT]
common-tone try INSTANCE --with "ID=VALUE, ID=VALUE" [--with ...]
common-tone undo INSTANCE [TX]          everything if no transaction is given
common-tone preset list PLUGIN [QUERY] | read PLUGIN NAME | load INSTANCE NAME | save INSTANCE NAME
common-tone render --plugin X [--preset P] [--set ID=VALUE] [--movement JSON] [--in A.wav | --source S | --notes N] [--out B.wav]
common-tone analyse A.wav
common-tone compare A.wav B.wav
common-tone screenshot --plugin X --out X.png [--light]
common-tone agent enable [--read-only] | disable | status
```

`render --in` returns as many seconds as it was given. For echoes and reverbs add `--tail 4`. Output files are 32-bit float WAV and are never replaced without `--overwrite`.

## When it does not work

| You see | Do this |
|---|---|
| "No running plugin allows agents" | Open a plugin window, click Agent, choose Read or Control. `agent enable` only counts for plugins opened after it |
| The client does not list the tools | Use the full path to `common-tone` in its settings and restart it. `common-tone mcp` should start and wait silently; end it with Ctrl+C |
| "Nothing came in" | Press play. The track needs sound at that plugin |
| `pending` instead of `landed` | The DAW is not processing audio. The values are set and count from the next playback |
| A plugin is open but stays hidden | Click Agent in its window: the last line says why it could not start, for example a folder it may not write to. "Built without agent access" means the plugins were bundled with `--no-agent` |
