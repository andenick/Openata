# Hush

A de-esser whose detector compares the harsh range with the whole sound, so level does not matter.

## Method

- **Detector.** Two band-pass filters in a row around Frequency give the watched range. Its power and
  the power of the whole sound above 120 Hz are both read with a 2.5 ms average. The ratio in dB is
  the "share of ess". Up to 6 dB over Threshold the reduction grows along a smooth curve; from there
  it is Amount. Below "Ignore below" it fades out.
- **Gain.** Down in 0.7 ms, up with Release, both in dB. Look ahead delays the sound by 3 ms, which
  covers the time the detector needs.
- **Turn down.** Each mode adds a filtered copy times `gain - 1`: the band-pass (Band), a two-pole
  shelf built from high and band outputs (Above), or the sound itself (All). At zero reduction the
  sum adds nothing, so untouched sound is bit-exact. All three have minimum phase.
- **Link** adds the other side's power to both halves of the ratio.

## Measured

Run `Technical/scripts/ct.sh ct-hush -- --nocapture`. "Vowel" is 130 Hz harmonics with three
formants, "ess" is noise around 5 to 10 kHz. These are synthetic; no recorded voices were used.

| What | Target | Got |
|---|---|---|
| Ess, Amount 10, Width 2: Band / Above / All | -7 to -10.5 dB | -7.4 / -8.1 / -10.0 dB |
| First 5 ms of the ess, Band | under -5 dB | -6.5 dB |
| Vowel between esses, any mode | within 0.1 dB | 0.02 dB |
| Vowel alone | bit-exact | bit-exact |
| Ess change at +6 dB against -30 dB | same within 0.2 dB | -5.77 / -5.77 dB |
| Tone at Frequency, 12 dB, Band | -12 dB | -12.00 dB |
| same at 300 Hz / 1.5 kHz | under 0.1 / 0.6 dB | 0.01 / 0.23 dB |
| Above, 12 dB, at 14 kHz | within 1 dB | -11.9 dB |
| Output + Taken off - input | under -120 dBFS | -151 dBFS |
| Load, one core at 48 kHz | 5 % | 3.5 to 5.3 % on a busy shared machine |
| Latency | none set | 144 samples (3 ms); 0 with Look ahead off |

## Limits

- Amount is the depth at the centre. Over a whole ess, Band takes off less (7.4 of 10 dB above),
  because its edges are gentler. Widen it or use All for more.
- The detector knows balance, not speech. Hats, claps and sharp breaths in the same range count as
  esses; that is why it also works as a cymbal tamer.
- The share is relative: a loud bass in a full mix hides quieter esses. Use it on the voice track.
- With Look ahead off, about the first 3 ms of each ess get through.
- Above does not reach full Amount at Frequency itself, only above it (-8.6 of 12 dB at 7 kHz).

## Borrowed code

None. Filters are the state-variable filters in `ct-dsp`.
