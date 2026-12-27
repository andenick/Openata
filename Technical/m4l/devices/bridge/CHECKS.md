# Bridge: what a person must check, most risky first

Nothing here has been opened in Max, Live or on Push, and nothing has run on Windows. Use a copy of a Set. Keep the Max console open: every line in red matters. Write down the versions of Live, Max and Windows.

## 1. Does it start at all? (highest risk)

| Do this | It should | If not, suspect |
|---|---|---|
| Drop Bridge on a track | Load without red text. Sound unchanged. Access Off | The container |
| Turn Access to Read | Show "Read, starting", then "ready" within a few seconds | `node.script` does not find its frozen file (we set the file flag 8, seen on one real device), or `script start` differs |
| Run the program with `--check` | Say "Bridge answers" with the right number of tracks and tempo | The named pipe on Windows, or `%LOCALAPPDATA%` missing in Max's Node |
| Look in `%LOCALAPPDATA%\Common Tone\run\live` | Hold one `.json` file. After Off: nothing | |

## 2. Does it stay shut?

| Do this | It should |
|---|---|
| Save the Set with Access on Control, open it again | Open with Off, every time. Also try it with the device switched off when saving |
| Automate Access in the arrangement, press play | Stay Off and say why |
| Map Access to a macro of a rack, turn the macro | Stay Off and say why |
| Turn Control on, then Off, then press Undo in Live several times | **Expected weakness:** Undo may turn Access back on. Write down whether it does. Turn it off again if so |
| From another Windows account, and from another computer, try to open the pipe | Fail. Node opens pipes with the system's default rights; we rely on the secret name and the key |

## 3. Does it really change what it says?

Ask an agent for each, and compare with Live by eye.

| Ask for | Look for |
|---|---|
| "What is in this Set?" | Right names, clips, scale. No `gone` or `internal` errors |
| "Move the kick in the selected clip an octave up" | Only those notes change. Others keep chance, release and MPE curves |
| "Add a two-bar clip in the empty slot" | Name, length and notes are right |
| "Set the filter to 2 kHz, the volume to -8 dB, pan 20 left" | Live shows those numbers |
| "Set a parameter of a VST plugin" | Only works for parameters in Live's panel |
| "Take that back" | Everything as before |

Assumed from documentation: `id` paths, `get_notes_extended` returning JSON text, `add_new_notes` taking an object, `remove_notes_by_id` taking a list, `str_for_value`, `value_items`, `automation_state`, `is_enabled`.

## 4. How many Undo steps is one change?

Write 8 notes with replace, then press Undo once. All of them should go back. Bridge asks for one step with `begin_undo_step` if this version of Live offers it to devices, which we could not confirm. If it does not, Undo may need several presses, or may take your own last edit with it. Live's Undo list cannot show the reason; Bridge's display and the agent's answer do.

## 5. Playing while an agent works

- Play a full Set at your usual buffer size and ask for an overview ten times. No crackles, pads respond as always. An overview may read over 1,500 objects on Live's interface thread, so a short stutter of the screen is possible.
- Turn Launch off, ask the agent to start a clip. It should be refused.
- Pull Access to Off on Push in the middle of a long request. Nothing more should happen.

## 6. Push

- Bank "Main": Access, Reach, Notes, Devices, Launch, Create, Protect, Auto Off. Check that three steps on Access are comfortable to turn.
- The drawing will probably not appear on Push. If Bridge cannot start, the only sign there is Access jumping back to Off.
- Push 3 without a computer: not supported.

## 7. Endings

- Delete the device, close the Set, quit Live, and end Live in the Task Manager, each time with Access on. No `node` process may stay behind. A leftover `.json` file is cleaned up at the next start.
- Two Bridges: the second should refuse and say that another one is on. Switching both on within the same second is not guarded.
- Leave it on over a long session. Max keeps every text it has seen in memory, so many large requests cost memory until Live is restarted. Write down how much.
