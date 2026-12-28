# Openata Sample Import

Open `Outputs/Openata Sample Import.html` in a recent desktop browser. Drop a supported WAV or pick one, then save the Rack. Import the downloaded file onto a MIDI track in Live 12 with Openata Sampler VST3 installed. Leave Recording on Own sound. Save the optional SFZ beside the original WAV. The layout selector changes only this separate download.

- **Keyboard** maps the entire file with root MIDI key 60.
- **Slice at cue points** assigns one shot to each pad starting at note 36. The first slice starts at frame zero. The importer keeps up to 63 distinct in-range cue points in playback order.
- **Equal slices** divide the file into 4, 8, 16, 32 or 64 parts. Blue lines show the cuts. Each slice needs at least two sample frames.

Each slice sets its own SFZ key and uses inclusive start and end sample positions. Keeping the audio and SFZ together lets you move the instrument to another player. Check the player’s support for one-shot regions, offset and end. The exported Rack contains its own audio and always opens in Keys mode.

Run these checks in this directory with Python 3.10+ and Node 22+. The last check also needs Python Playwright and Chromium.

```sh
python3 -B build.py
node --test sample.test.cjs
python3 -B test_import.py
python3 -B test_import.py --browser
```

Rebuild after changing the generated Sampler Rack. The importer copies its XML and exact parameter text, appends the lowercase WAV hex to the processor JSON, then streams hex lines into gzip. Only format, samples and cue positions survive. The input limit is 8 MiB and the decoder accepts up to 3,750,000 frames. Browser preview depends on codec support. Confirm playback and recall in Live before using a Rack in a project.
