# Chorale

Adds up to three harmony voices to one sung or played line. It knows the key, so "a third up" is major or minor as the scale wants, and it leaves the formants alone, so the voices sound like people rather than tape. The picture is a staff made of the notes the scale allows, with the lead and its harmonies moving across it.

## Method

**Listening.** YIN (from ct-dsp) runs every quarter period of the lowest note. A leap has to be confirmed before it counts, longest for leaps down, because a window that straddles two notes can look like one much lower note. Until then the voices breathe instead of singing something wrong.

**Marking.** Every period gets a mark, found by matching the waveform around the last mark with the waveform one period later. Marks lean slowly towards the centre of energy of the period, so grains sit on the glottal pulse and hold one clean copy of the vowel.

**Singing.** Pitch-synchronous overlap-add, written from Moulines and Charpentier (1990). Grains two periods long are laid out again at the new period. Nothing is stretched, so formants stay; reading a grain faster or slower moves them on their own (Formant, Size by pitch). Grains are read through 32-tap windowed sinc kernels. Breath and consonants use the same path at the original spacing, which gives the input back.

**Harmony.** The lead is matched to a scale step, holding on to the last one so that vibrato does not flip it. Intervals count scale steps. Voices keep the lead's own bend and vibrato, or are pulled onto the exact note by Tune.

**Delay.** Two periods of the lowest note give 50 ms with Low, 27 ms with Normal and 15 ms with High. The dry sound is delayed to match.

**Macros.** The brief had Key and Scale in one control; here Key is a macro and Scale sits under it.

## Measured

At 48 kHz. The singer is synthetic: pulses through resonances at 600, 1100 and 2500 Hz.

| What | Target | Got |
|---|---|---|
| Pitch of voices at +5, +7, +12, -7, -12 st | 3 cents | 0.00 cents |
| Formants 1 and 2 at +5 st, centre of energy | 3 % | **+4.7 %, missed**; +1.3 % |
| Formant 1 at +7, -7, -12 st | 3 % | **-13 %, -10 %, -8 %, missed** |
| Harmonic levels against the same vowel really sung on that note | none set | 0.9 dB rms at +5 st, 2.4 dB at worst |
| Loudness of a shifted voice | 1 dB | -0.1 to -1.9 dB |
| Formant -5 and +4 st: pitch; place of formant 1 | 3 cents; 3 % | 0.00 cents; **+5 %, -15 %, missed** |
| Third above a scale sung 20 cents flat, Tune 100 % | 3 cents | 1.0 cents |
| Melody with leaps up to an octave, vibrato, noise: wrong note | none | 0 of 312 readings; 14 without a note |
| Loudness flutter with an unsteady lead | lead + 1 dB | 0.12 dB (lead 0.23 dB) |
| White noise through one voice at Breath 100 % | -60 dBFS | -88 dBFS |
| Residual at Mix 0 | -120 dBFS | -200 dBFS |
| Load (test build, processor time) | 5 % | 2.6 % |

The missed formant numbers come from the method: a grain two periods long cannot show a resonance narrower than the spacing of the harmonics, so sharp formants come out wider. For comparison, plain resampling by 7 semitones moves every formant by 50 %.

## Limits

- One note at a time. Chords and full mixes are not harmonised; they pass as breath.
- 27 ms delay in the normal range is noticeable when singing live through headphones. Use High if the voice allows.
- After a leap of an octave down the voices are silent for about 30 ms.
- Best within a fifth either way. An octave up is usable with Formant down a little; the tenth is an effect.
- Not tested with recorded voices, only synthetic ones.
- The key is not detected. Notes outside the scale take the harmony of the nearest scale note.
- MIDI cannot choose the notes, because effects in this framework have no note input.

## Borrowed code

None.
