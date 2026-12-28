# Openata Sample Import

Open `Outputs/Openata Sample Import.html` in a recent desktop browser. Drop a supported WAV or pick one, then save the Rack. Import the downloaded file onto a MIDI track in Live 12 with Openata Sampler VST3 installed. Leave Recording on Own sound. The optional SFZ maps the separate original file at root MIDI key 60. Save it beside the WAV.

Run these checks in this directory with Python 3.10+ and Node 22+. The last check also needs Python Playwright and Chromium.

```sh
python3 -B build.py
node --test sample.test.cjs
python3 -B test_import.py
python3 -B test_import.py --browser
```

Rebuild after changing the generated Sampler Rack. The importer copies its XML and exact parameter text, appends the lowercase WAV hex to the processor JSON, then streams hex lines into gzip. Only format, samples and cue positions survive. The input limit is 8 MiB and the decoder accepts up to 3,750,000 frames. Browser preview depends on codec support. Confirm playback and recall in Live before using a Rack in a project.
