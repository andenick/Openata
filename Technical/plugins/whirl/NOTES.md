# Whirl

The rotating speaker of electric organs: valve amp, crossover, a horn and a drum turning in opposite directions in a box, two microphones. A chorus or tremolo lacks the independent rotors, the brightness that moves with them and the slow run-up.

## Method

- Mono in, valve curve (4x oversampled, antiderivative form, loudness table), Linkwitz-Riley crossover at 800 Hz.
- Each rotor's mouth travels on a circle: 19 cm radius for the horn, 14 cm for the drum. The delay to each microphone is the exact distance divided by the speed of sound, so pitch bend follows from size, speed and microphone position. Paths are worked out every 8 samples and joined by straight lines.
- Beaming: highs lose more than lows when the mouth turns away (up to 28 dB at the top of the horn, a few dB at the bottom of the drum). The average level is held.
- Three reflections per microphone, from mirrored angles, with their own bend and beaming.
- Speed: constant pull, easing in at the end. Default speeds (48 and 405 rpm horn, 40 and 342 drum) and ramp times (0.9 / 1.0 s horn, 5.5 / 4.8 s drum) come from owners' measurements of 122 and 147 cabinets posted on [diyAudio](https://www.diyaudio.com/community/threads/leslie-speaker-spin-speed.277275/) and [alt.music.hammond-organ](https://groups.google.com/g/alt.music.hammond-organ/c/eTiqh_4QsvE).

## Measured

At 48 kHz.

| What | Target | Got |
|---|---|---|
| Pitch bend at 405 rpm, 3 m | 40.2 cents from the geometry | -41.0 / +40.1 cents |
| Level swing at 100 / 400 / 1500 / 6000 Hz, Fast, one microphone (10th to 90th percentile) | deeper with frequency | 5 / 10 / 14 / 23 dB |
| Time to 95 % of a speed change, horn up / down, drum up / down | 0.9 / 1.0 / 5.5 / 4.8 s | 0.95 / 1.05 / 5.55 / 4.85 s |
| Loudness against the input: Speed, Drive 0 to 30 dB, Distance, Tremolo, Reflections, Spread | 3 LU | -0.6 to +1.0 LU |
| Loudest alias of the amp, 3511 Hz at 24 dB of Drive | -60 dB | -136 dB |
| Largest step while a control jumps, against steady playing | 2.2 times | 2.0 times (Drive 8 to 30 dB), others below 1 |
| Mix 0 against the input | 1e-6 | exact, latency 108 samples |
| Processor time (test build) | 15 % | 6 % |

## Limits

- Not compared with a recording of a real cabinet. Beaming, reflections and horn colour are plausible curves, set by hand.
- With Reflections at 0 and one microphone, horn and drum can cancel almost completely for an instant near the crossover. The default reflections blur this.
- The reported latency is that of a source at the axis. The moving mouths run up to 0.6 ms ahead of or behind it, so partial Mix combs, as it should.
- One input: stereo material is summed before the amp.
- Speed is a switch. Sustain pedal and mod wheel do not reach it unless mapped in the host.

## Borrowed code

None.
