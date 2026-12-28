# Patches

`clap-wrapper-0.18.0.patch` corrects six faults in the C++ part of `clap-wrapper` 0.18.0 (MIT), which turns our CLAP plugins into VST3. `Technical/scripts/bundle.py` builds it in.

| Fault in the wrapper | What a player notices |
|---|---|
| A bar start alone advertises a beat position of zero | Synced modulation can restart each buffer. The timing check now exercises hosts sending a bar start without project music time. |
| Pressure on a key without a note number goes to the newest note | Pressing one pad changes another. Matters for Push without MPE, if Live sends no note numbers (unknown) |
| Only the last bend in a block of sound arrives | A new note can start up to one block out of tune |
| The middle of the bend range is cut off, not rounded | Everything 0.6 cents low while bend is in use |
| If the host leaves out a bus or gives it another width, the plugin is not called and the output is not touched | An effect with a sidechain falls silent, or old sound is heard, in hosts that do not hand over an unused sidechain |
| Its 2,096 helper parameters are visible to the host | The 16 for program changes count as automatable: Satchel shows 80, Rudiment 64. Live hides everything above 64 |

To use it without that script: copy `external/clap-wrapper` from the crate's source to a new folder, run `patch -p1` with this file inside it, and set `CLAP_WRAPPER_CPP_DIR` to the full path of that folder before building.

Tested with `Technical/tools/vst3_mpe_host`: 43 of 43 checks on three instruments and 169 of 169 on all 70 plugins pass with and without the patch; the patch also passes the checks of the wrapper itself that fail without it (three on instruments, missing buses on all 41 effects). Results are in `Technical/docs/evidence/vst3_per_note_*.txt`. Not tested in Live, on macOS or on Windows.
