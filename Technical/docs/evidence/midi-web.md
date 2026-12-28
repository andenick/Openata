# Openata MIDI research

All links below returned HTTP 200 after redirects. I read the public manuals and standards summaries. MIDI Association specification downloads require membership and were not reviewed. The proposed tests still need Live, Push or an external receiver.

## Follow a finger from the pad to the recording

[MPE](https://midi.org/mpe-midi-polyphonic-expression) uses MIDI channels for per-note control. [Live 12](https://www.ableton.com/en/manual/editing-mpe/) fixes MPE input to All Channels. External output uses one zone per track with global channel 1 for lower or 16 for upper. A 24-voice synth can play 24 notes even when several notes share a channel. Document how many fingers can move independently.

- Hold a chord, press one pad, then slide and bend it. Inspect the recorded Pitch, Pressure and Slide curves in Note Expression. Compare against [mpeparse @hires 2](https://docs.cycling74.com/reference/mpeparse/) at bend values −8192, 0 and +8191. Confirm the other voices stay unchanged. Repeat with delayed strums, sustain, rapid channel reuse, Rack routing, stop and panic.
- [Push](https://www.ableton.com/en/push/manual/) can retrigger instead of bending in Auto. Test Auto and On, compare Finger and Pad pitch origins, then check Poly Aftertouch and Mono Aftertouch separately. Verify artwork, encoder labels and recall in controller and standalone modes.

## Keep the pattern editable

- Use a running MIDI effect for playback and a [Live MIDI Tool](https://www.ableton.com/en/manual/midi-tools/) for reversible clip edits. [Cycling ’74](https://docs.cycling74.com/userguide/m4l/live_miditools) requires synchronous dictionary replies and warns about unreliable transport readings inside MIDI Tools. Preserve unknown fields and recompute from the incoming snapshot. Test three consecutive knob moves, return to zero, Undo and an empty selection.
- For [Clip API](https://docs.cycling74.com/apiref/lom/clip/) edits, update existing note IDs. One stale ID can invalidate a whole batch. Re-read after edits. The documented extended note fields omit expression curves. Test whether a nudged note retains its curves and untouched neighbours after save and reopen.
- Follow host beats. [Max](https://docs.cycling74.com/reference/transport/) warns that beat-to-time conversions can miss tempo changes. [Link](https://www.ableton.com/en/manual/synchronizing-with-link-tempo-follower-and-midi/) offers optional start/stop sync. Test both modes, tempo ramps, 7/8, seeking, loop wrap and stop mid-ratchet. Seed choices by step and cycle so editing one step leaves others stable. Let players capture a favourite pass as a clip and use Push’s Nudge, Length and Velocity controls.

## Show what survives export

[Standard MIDI Files](https://midi.org/standard-midi-files) exchange timed events. [Live](https://help.ableton.com/hc/en-us/articles/209068169-Understanding-MIDI-files) imports formats 0, 1 and 2 but exports one clip as format 0 at 96 PPQ. One tick is 5.21 ms at 120 BPM. [Max seq](https://docs.cycling74.com/reference/seq/) can also write format 1 for separate tracks.

Offer a portable performance and optional versioned project data for seeds, probabilities, scale and original curves. Preview timing shifts and lost fields. Round-trip overlapping notes, fine nudges, tempo changes and independent bends through Live and a second application. Compare event order, channels, final note-offs and timing against the destination grid. Confirm MPE playback before advertising expression interchange.
