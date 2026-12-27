# Ride

A level rider for vocals, speech, bass and buses. It moves one fader slowly enough to sound like a hand and not like a compressor, rests in pauses, and holds breaths down while words come up. The picture shows the fader's path above the phrase it is levelling: ink bars are the level after riding, pale tops were turned down, a notch marks where a lifted bar ended before, and every bar should reach the target line.

## Method

- **Loudness**: K-weighting after ITU-R BS.1770, averaged over 40 ms. The phrase level rises with that and falls over `Listens over`, so single gaps between syllables do not count.
- **Pauses**: more than 14 dB under the phrase, or under Gate, the fader rests. If the low level lasts longer than 0.9 s and is above Gate, it is taken for a quiet part and is ridden.
- **Fader**: moves toward `Amount * (target - phrase)` inside Range, at Speed dB per second up and twice that down. It does not move up while a word is still swelling. Two 12 ms one-poles round the path.
- **Breaths**: sound with most of its energy above 2 kHz and 5 to 9 dB or more under the recent words. Breaths at 100 % puts it at -12 dB.
- **Follow mix**: adds a share of the sidechain loudness relative to -20 LUFS to the target, at most 12 dB either way.

Changes from the brief: Mix is gone, because a blend of two copies of the same sound at different gains is only another gain; Amount does that job. Breath hold is called Breaths, Sidechain is Follow mix.

## Measured

At 48 kHz, in the test build. The voice is synthetic: harmonics of 180 Hz in 0.3 s syllables.

| What | Target | Got |
|---|---|---|
| Steady tone at -34 and -8 dB, target -20 LUFS | 0.1 LU | -20.01 LUFS both |
| Six phrases 16.0 LU apart, 70 dB/s, 60 ms look ahead | 2.5 LU apart | 2.4 LU |
| The same at 18 dB/s, no look ahead (near the default) | none set | 5.9 LU |
| The same at 5 dB/s | none set | 12.3 LU |
| Speed at 6 dB/s | 0.1 dB/s | 6.00 dB/s |
| Fader drift in 2 s of room noise after a phrase | 0.5 dB | 0.00 dB |
| Breath 11 dB under the words, Breaths at 100 %, second half of the breath | -12 dB | -12.0 dB, words unchanged |
| Time before that breath is turned down | 120 ms | 100 ms |
| "S" 4.4 dB under the vowel, Breaths at 100 % | under 1 dB lost | 0.00 dB |
| Follow mix at 50 %, music at -28 and -12 LUFS | -4 and +4 dB | -4.01 and +3.99 dB |
| average_level against integrated loudness | 1.5 LU | the same to 0.1 |
| Range at 0, look ahead 0 and 80 ms | input, delayed | exact |
| Distortion of 80 Hz at top speed | -70 dB | -123 dB |
| Load, default settings | 5 % | 0.7 % of CPU time |

## Limits

- **The start of a breath gets through.** Detection needs about 100 ms, so a whole 400 ms breath ends up only 1.3 dB under the input at Breaths 100 %, against 9.6 dB over it at 0 %. Look ahead helps.
- At moderate Speed the first word of a phrase after a big change of level is still wrong. Speed or Look ahead shortens that; both have a price.
- Very soft or sharp esses that sit more than 5 dB under the vowels can be taken for breaths. Not tested on real recordings, only on synthetic voices.
- With Follow mix up and no sidechain connected the target stays put and the window says so.
- It cannot write automation into the host.
- Speed is in dB per second, but the knob shows a bare number because the framework has no such unit.

## Borrowed code

None.
