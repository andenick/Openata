# Rhythm theory and rhythm tools

Written 2026-12-28. This file has two halves. Part A is theory that a tool can use. Part B is the tools that exist, what our own devices do, and what is missing. Part C ranks twelve ideas.

Nobody here has Live, Max or a Push. Nothing in this file says that something works there.

**Marks**

| Mark | Meaning |
|---|---|
| [measured] | Calculated by us with a small Python script for this file |
| [read] | Read in the paper, the licence file or our own code |
| [snippet] | Seen only as a search result, not in the full source |
| [memory] | Known from general knowledge, not looked up |
| [estimate] | Our own judgement |

**Notation.** `x` is a hit and `.` is a rest. Steps count from 0. A cycle of 16 is one bar of 4/4 in sixteenths. A cycle of 12 is one bar of 12/8 in eighths.

## Short answer

1. Four numbers are enough to steer a rhythm: how even it is, how far it is off the beat, how much it shares with a second line, and how far it is from another rhythm. All four are cheap to calculate. Our devices show none of them. Only Variation uses a distance, and only away from one pattern.
2. Listening studies do not support "more syncopation, more groove". The middle is best in several studies. In one test with 179 people and 40 real drum patterns there was no effect. In odd metres the simplest patterns did best. So an off-beat control must be a choice, not a quality score.
3. Good feel is a pattern that repeats, not chance. Measured drummers repeat a timing and loudness shape. Purely random timing does little for listeners.
4. The Euclidean formula in our device is right, but its starting points are not the ones players know. Section A1 lists the turns that give the known patterns. Son and rumba clave can never come out of it.
5. The clearest gap for a Push player is feel per drum in real time, then lanes with their own length and nudge, then a whole kit made from one played rhythm.

---

# Part A. Theory a tool can use

## A1. Euclidean rhythms, necklaces and turns

**Idea.** Spread `k` hits over `n` steps as evenly as possible. All turns of one pattern form one necklace. The turn decides how it feels against the beat.

**Formula.** Step `i` is a hit when `((i − turn) mod n) · k mod n < k`. This is what our Euclidean Rhythm device uses [read]. The older method of repeated subtraction gives the same necklaces. These rhythms are the only ones with the highest possible evenness [read, S1].

**Worked example.** E(3,8) is `x..x..x.`. E(5,8) with turn 0 is `x.x.xx.x`. The form most players know is `x.xx.xx.`. It needs turn 6 [measured].

**Turns that give known patterns in our formula** [measured]. The names of the patterns are from [read, S1].

| Pattern | Gaps | Hits, steps | Turn |
|---|---|---|---|
| `x..x..x.` tresillo | 3 3 2 | 3, 8 | 0 |
| `x.xx.xx.` cinquillo | 2 1 2 1 2 | 5, 8 | 6 |
| `x..x.x.` | 3 2 2 | 3, 7 | 0 |
| `x.x.x..` | 2 2 3 | 3, 7 | 4 |
| `x.x.x.x..` aksak | 2 2 2 3 | 4, 9 | 6 |
| `x..x..x...x..x..` bossa nova | 3 3 4 3 3 | 5, 16 | 6 |
| `x.x.xx.x.x.x` West African bell | 2 2 1 2 2 2 1 | 7, 12 | 5 |
| `x..x.x.x..x.x.x.` samba necklace | 3 2 2 3 2 2 2 | 7, 16 | 0 |
| `x..x..x...x.x...` son clave | 3 3 4 2 4 | 5, 16 | none |
| `x..x...x..x.x...` rumba clave | 3 4 3 2 4 | 5, 16 | none |

**Use.** Offer named starting points, not only a turn number. Offer the clave patterns as a stored list, because no setting reaches them.

## A2. Evenness and balance

**Formula, evenness.** Put the steps on a circle with radius 1. Add the straight distances between all pairs of hits: `Σ 2·sin(π·d/n)` [read, S1]. A second form lies between 0 and 1: `E = |Σ e^(2πi(t_j/n − j/k))| / k`. It comes from the first Fourier coefficient of the pattern [snippet, S2].

**Formula, balance.** `B = 1 − |Σ e^(2πi·t_j/n)| / k`. A value of 1 means that the wheel would not wobble [snippet, S2].

**Worked example** [measured]. "Off" is the number of off-beat hits from A3. The other columns are explained in A3 too.

| Pattern | Evenness sum | E | Balance | Off | Rest-weight | Metric complexity | Note-to-beat |
|---|---|---|---|---|---|---|---|
| shiko `x...x.x...x.x...` | 15.16 | .975 | .917 | 0 | 2 | 2 | 1.2 |
| son `x..x..x...x.x...` | 15.28 | .988 | .984 | 1 | 4 | 4 | 2.8 |
| rumba `x..x...x..x.x...` | 15.21 | .982 | .906 | 2 | 5 | 5 | 3.6 |
| soukous `x..x..x...xx....` | 15.01 | .958 | .917 | 2 | 6 | 6 | 4.4 |
| bossa nova `x..x..x...x..x..` | 15.33 | .994 | .930 | 2 | 6 | 6 | 4.0 |
| gahu `x..x..x...x...x.` | 15.14 | .976 | .858 | 1 | 5 | 5 | 3.6 |

Evenness puts them in the order bossa nova, son, rumba, shiko, gahu, soukous. A published ranking by the same measure gives this order too [snippet, S3].

Balance is a different idea. `xx..x..xx...` in 12 steps has balance 1.000 and E of only .946 [measured]. It is a triangle plus a pair. So balance finds uneven patterns that still feel settled.

**Rhythmic oddity.** A pattern has it when no two hits lie exactly opposite each other. Son, rumba and bossa nova have it. Shiko, soukous and gahu do not [measured]. Seven hits in 12 must always have at least one opposite pair, and the bell pattern has exactly one [measured].

## A3. Off-beatness and syncopation

**Off-beatness.** Count the hits on steps that no regular division of the cycle reaches. In 16 steps these are the odd steps. In 12 steps they are 1, 5, 7 and 11 [memory; a search did not confirm it]. The bell pattern has three of them: 5, 7 and 11 [measured].

**Rest-weight syncopation** (Longuet-Higgins and Lee, 1984) [snippet, S4]. Give each step a weight: 0 for the one, −1 for the half bar, −2 for the other beats, −3 for eighths, −4 for sixteenths. When a hit is followed by a silence on a stronger step, add `weight(silence) − weight(hit)`.

Worked example, son clave [measured]. Hit 3 has weight −4. The silence on step 4 has weight −2. That adds 2. Hit 6 has weight −3. The silence on step 8 has weight −1. That adds 2. The others add nothing. The total is 4.

**Metric complexity.** Use weights 5 1 2 1 3 1 2 1 4 1 2 1 3 1 2 1 [memory]. Take the highest sum that `k` hits can reach. Subtract the sum of the pattern. For these six patterns it gives the same numbers as the rest-weight method [measured].

**Weighted note-to-beat distance** [snippet, S5]. For each hit, `d` is the distance to the nearest beat, in beats. A hit on the beat counts 0. Another hit counts `1/d`, or `2/d` if it is held past the next beat. Divide the sum by the number of hits. It needs only beats, not a tree of strong and weak steps. So it also suits odd metres.

**Drum kits.** A weighted index for kits works on kick and snare. It adds an instrument weight: 2 for the kick, 1 for the snare, 5 when both rest on the strong step [snippet, S6]. The index agrees with perceived complexity at r = .70 for 40 real patterns [read, S7].

**No single measure is right.** A comparison found that none matches human difficulty well, but they do reflect the felt metre [snippet, S8].

**A dial.** Move hits from strong steps to the weaker step before them, one at a time. Example [measured]:

| Pattern | Syncopation |
|---|---|
| `x...x...x...x...` | 0 |
| `x...x..x....x...` | 3 |
| `x..x...x....x...` | 5 |
| `x..x...x...x....` | 7 |

## A4. Contrast between two lines

**Formula.** For two lines `A` and `B` over the same cycle [our own definition]:

- shared = number of steps where both play
- filled = share of all steps where at least one plays
- contrast = steps where exactly one plays, divided by all hits of both lines

**Worked example with son clave** [measured]

| Second line | Shared | Filled | Contrast |
|---|---|---|---|
| the same clave | 5 | 31 % | 0.00 |
| four on the floor | 2 | 44 % | 0.56 |
| the clave turned by half a bar | 0 | 63 % | 1.00 |
| all the gaps | 0 | 100 % | 1.00 |

Two lines that fill each other's gaps are called interlocking. This is described as a main principle in African drumming. When two sounds share one such pattern, listeners hear the rhythm switch between them [snippet, S9].

**Use.** One knob from "together" to "between" for a second drum, a bass or a stab. No study was found that measures how such interlocking changes the wish to move.

## A5. Polyrhythm

**Idea.** Two even pulses share one cycle, for example 3 against 2.

**Formula.** The hits lie at `i/m` and `j/n` of the cycle. The common grid has `lcm(m, n)` cells. There are `m + n − gcd(m, n)` different moments.

**Worked example** [measured]

| Ratio | Moments in the cycle | Grid |
|---|---|---|
| 3:2 | 0, 1/3, 1/2, 2/3 | 6 |
| 4:3 | 0, 1/4, 1/3, 1/2, 2/3, 3/4 | 12 |
| 5:4 | 0, 1/5, 1/4, 2/5, 1/2, 3/5, 3/4, 4/5 | 20 |
| 7:4 | 10 moments | 28 |

A step grid of sixteenths can not hold 3:2 inside one half note. So a tool must place hits by time, not by grid step.

## A6. Polymetre

**Idea.** All lanes use the same step length, but each lane has its own cycle length.

**Formula.** The lanes meet again after `lcm` of all lengths.

**Worked example** [measured]. 16 against 12 steps meets after 48 steps, which is 3 bars. 16, 12 and 10 meet after 15 bars. 16, 12, 7 and 5 meet after 105 bars. So small changes of length make very long pieces. Show the player the number of bars. Offer "start all lanes again every N bars".

## A7. Additive and divisive metre

**Divisive.** A bar is split into equal parts, then split again. 4/4 is 2 × 2 × 2 × 2 sixteenths.

**Additive.** A bar is a chain of groups of 2 and 3. For example, 7/8 is 2+2+3.

**Formula.** The number of chains of 2 and 3 with sum `n` is `a(n) = a(n−2) + a(n−3)`.

**Worked example** [measured]. For 7 there are three: 2+2+3, 2+3+2, 3+2+2. For 8 there are four, one of them 3+3+2. For 9 there are five. For 16 there are 37.

**Accent rule.** The first group start gets the strongest accent. Other group starts get a medium accent. The rest are light. This replaces the 4/4 weights in our Groove and Ghost Notes devices when the bar is odd.

**Strength order for equal metres** (Barlow) [memory for the formula, measured for the numbers]:

- 16 steps: 15 0 8 4 12 2 10 6 14 1 9 5 13 3 11 7
- 12 steps in 12/8: 11 0 4 8 2 6 10 1 5 9 3 7

A high number is needed more to hear the metre. For a density of 5 in 16 steps, keep the five highest: 0, 4, 8, 12, 14. A published rhythm generator uses this list for density, variation and syncopation [snippet, S10].

## A8. Cross-rhythm and moving between duple and triple

**Three ways to move**

1. **Same pulse, new groups.** Twelve pulses are 4 × 3 or 3 × 4 or 6 × 2. Only the accents change.
2. **Same beat, new split.** The beat stays. Its split goes from 3 to 4.
3. **In between.** Hits move along a straight line from the triple place to the duple place.

**Mapping rule.** A hit at step `t` of 12 goes to `t · 16/12`. Then it needs a rule for rounding.

**Worked example** [measured]. The pattern `x.x.x..x.x..` in 12 steps is also called the 6/8 form of the son clave [snippet, S11]. It has hits 0, 2, 4, 7, 9. In 16 steps these are 0, 2.67, 5.33, 9.33, 12.

| Rounding | Result | |
|---|---|---|
| nearest | 0, 3, 5, 9, 12 | not a known clave |
| always up | 0, 3, 6, 10, 12 | exactly the son clave |
| always down | 0, 2, 5, 9, 12 | not a known clave |

So the rounding rule matters. Published work also limits the steps that may be used [snippet, S11].

**A slider** `u` from 0 (triple) to 1 (duple): `time = (1−u)·t12/12 + u·t16/16`. At 100 beats a minute, hit 2 moves 400, 412, 425, 438, 450 ms for u = 0, .25, .5, .75, 1 [measured]. The steps are small. Measured jembe playing also lies between the two (A11).

**Finding the metre of a moment.** One published drum computer weights each hit by its place in a 16-step and a 12-step list. It keeps the higher sum for each beat. It reads the son clave as triple in its first part and duple in its second [read, S12]. This tells a feel tool which swing to use where.

## A9. Clave alignment

**Idea.** In Afro-Latin music one half of a two-part cycle is more off the beat. Other parts must agree with it. In "3-2" the off-beat half comes first. In "2-3" it comes second. A scholar compares it to the key of a piece, but for rhythm [snippet, S13].

**Simple formula.** Count shared hits with son clave 3-2 (0 3 6 10 12) and 2-3 (2 4 8 11 14). Also count the hits off the quarter beats in each half.

**Worked example** [measured]

| Pattern | Hits with 3-2 | Hits with 2-3 | Off-beat hits, first and second half |
|---|---|---|---|
| `x..x..x.x...x...` | 4 | 1 | 2, 0 |
| `x...x...x..x..x.` | 1 | 4 | 0, 2 |
| `x..x..x...x..x..` | 4 | 0 | 2, 2 |

The third line shows the limit. The two tests disagree. The scholar says that matching with a template is not enough, and that relative off-beatness helps [snippet, S13]. A labelled dataset on clave direction exists [snippet, S14]. Its licence was not checked.

**Use.** Show "agrees", "against" or "unclear". Offer a turn by half a cycle. Never change the part without being asked.

## A10. Canon, phasing and tiling

**Phasing.** One line stays. The other shifts by one step after some repeats.

**Worked example** [measured]. The 12-step pattern `xxx.xx.x.xx.` from a well-known clapping piece, against itself:

| Shift | Shared hits | Filled |
|---|---|---|
| 0 | 8 | 67 % |
| 1, 6, 11 | 4 | 100 % |
| 2, 4, 8, 10 | 5 | 92 % |
| 3, 5, 7, 9 | 6 | 83 % |

So each shift has its own density. It is not a smooth slide. The pattern is one hit away from a Yoruba bell pattern [snippet, S15].

**Tiling canon.** All voices play the same rhythm `A`. They enter at the times `B`. Together they hit each step exactly once. Formula: every step is `(a + b) mod n` in exactly one way [read, S16].

**Worked examples** [measured]

- `n = 9`, A = 0 1 5, B = 0 3 6. All nine steps are hit once.
- `n = 16`, A = 0 1 3 6, B = 0 4 8 12. Four drums play `xx.x..x.........`, each one beat later. No two ever hit together.

**Tiling with different speeds** [read, S17; example measured]. Fifteen beats, five voices, three even hits each: 0 7 14, 1 5 9, 2 4 6, 3 8 13, 10 11 12. Each voice has its own speed and no beat is shared.

**Use.** A canon that can not collide is safe for pads, delays and hocket parts.

## A11. Measured microtiming

**Unit.** Swing in percent is the place of the second note inside its pair. Ratio `r` and percent `p`: `p = 100·r/(1+r)`. Example: 1.79:1 is 64.2 %, 2:1 is 66.7 %, 3.5:1 is 77.8 % [measured].

### Jazz

- The ride cymbal goes from about 3.5:1 at slow tempi to 1:1 at fast tempi. Soloists swing less than the cymbal [snippet, S18].
- A second paper gives 3 to 3.5 below 150 beats a minute and 1 near 300 [read, S19].
- The short note stays near 100 ms [snippet, S20]. This gives a rule: `r = (60000/tempo − 100)/100`. It yields 3.0 at 150, 2.0 at 200 and 1.0 at 300 [measured]. Cap it at 3.5. This fits the numbers above.
- Twelve piano pieces had ratios from 2.0 at 135 to 1.6 at 190 [read, S21]. A straight line through the averages is `r = 2.69 − 0.0057·tempo` [measured]. Use it only from 130 to 190.
- Soloists place the downbeat about 30 ms late, or 9 % of a quarter, at middle tempi. Versions with this delay were about seven times more likely to be called swinging [snippet, S22].

### Rock shuffle

One famous half-time shuffle was measured [read, S19]. The swing is 1.79:1, not 2:1. Short and long intervals are 127.6 and 228.7 ms, each ± 8.4 ms. The hi-hat on the first note of the triplet is about twice as loud as on the last. Timing and loudness follow a two-bar shape that repeats. The snare comes slightly late.

### Jembe music from Mali

The three parts of the beat are not equal [read, S12; it quotes earlier measurements for three of the rows].

| Feel | Share of the beat | Onsets in a 500 ms beat | Against even triplets |
|---|---|---|---|
| Even | 33 33 33 | 0, 167, 333 | 0, 0, 0 |
| Soli: short, medium, long | 22 34 44 | 0, 110, 280 | 0, −57, −53 ms |
| Mendiani: the same, milder | 27 33 40 | 0, 135, 300 | 0, −32, −33 ms |
| Long, medium, short | 40 34 26 | 0, 200, 370 | 0, +33, +37 ms |

The onset columns are [measured] from the shares. These offsets are far larger than any normal humanise control. They are the metre itself, not a mistake to clean up.

### Samba

The third and fourth sixteenths come early. This was found again and again, once in 106 recordings [snippet, S23]. So the last sixteenth of the beat is long. This matches a second report of "medium, medium, medium, long" [snippet, S24]. When the tempo rises, the short note gets relatively shorter and the long one longer [snippet, S24]. **No exact values were found.** Do not ship invented ones.

### Hip-hop and funk

- On-purpose shifts are usually 10 to 40 ms [snippet, S25].
- In one well-known style the snare is early against the hats, the kick is loose, and the same shifts repeat exactly [snippet, S26].
- Sources disagree on sizes. One says that the often quoted 65 ms is ten ticks at 96 beats a minute [snippet, S26]. This is right for 96 ticks per beat: one tick is 6.5 ms [measured].
- Listeners noticed such swing from about 24 to 34 ms, depending on the instruments [snippet, S26].
- No table for one famous funk drummer was found.

### Drum machines

| Setting | Ratio | Delay of the second sixteenth at 90 and 120 |
|---|---|---|
| 50 % | 1.00 | 0, 0 ms |
| 54 % | 1.17 | 13, 10 ms |
| 58 % | 1.38 | 27, 20 ms |
| 62 % | 1.63 | 40, 30 ms |
| 66 % | 1.94 | 53, 40 ms |
| 75 % | 3.00 | 83, 63 ms |

Settings are from an interview with the inventor of this swing [snippet, S27]. Delays are [measured]. One user measured the shuffle of a classic analogue drum machine as 2 to 12 ticks of 96 per beat, in steps of 2 [snippet, S28]. That equals 54, 58, 63, 67, 71 and 75 % [measured]. It is one person's test.

### Large data

1,150 drum recordings with timing are free under CC BY 4.0 [read, S29]. Notes on eighths tend to be late. Off-beat sixteenths tend to be early.

## A12. Groove and the wish to move

| Study | Material | Result |
|---|---|---|
| Witek and others 2014 [snippet, S30] | 50 drum breaks | Medium syncopation gives the most wish to move |
| Senn and others 2024 [read, S7] | 40 real patterns, 179 people | No effect of complexity (p = .83). It lowers the sense of regularity and raises interest |
| The same paper, new look at the 2014 data [read, S7] | 36 natural patterns of the 50 | Almost no effect (R² = .003). The curve rests on the extreme composed patterns |
| Spiech and others [read, S31] | 63 real clips, 110 to 130 | The curve appears only in 4/4. In 5/4, 7/8 and 9/8 the simplest clips did best |
| Datseris and others 2019 [read, S21] | 12 jazz pieces, 160 people | Exact timing with the swing kept was liked more. Double deviations were liked less. Reversed deviations made no difference |
| Senn and others 2016 [snippet, S32] | Real swing and funk duos, scaled timing | Experts reacted more to changed timing than others |

The first paper is not alone. The 2024 paper lists several later studies that found the curve again. It also cites a test with 250 patterns that found only a tiny positive effect (R² = .01) [read, S7]. So the question is open.

**What a tool should take from this**

- Keep a steady part. In odd metres keep it very clear.
- Offer off-beat hits as a taste control with a middle default.
- The place of a syncopation matters, not only the number [read, S7, which cites it].
- Swing itself matters more than small random errors.
- Do not print a "groove score".

## A13. Morphing between two rhythms by swaps

**Formula.** One swap moves one hit by one step. For equal numbers of hits, sort both lists. The distance is `Σ |a_i − b_i|`. For unequal numbers, every hit of the denser rhythm goes to a hit of the sparser one, and each sparser hit receives at least one. This distance agreed best with human judgement of likeness in one study [snippet, S3].

**Worked example, distances** [measured]

| | shiko | son | rumba | soukous | bossa | gahu |
|---|---|---|---|---|---|---|
| shiko | 0 | 1 | 2 | 2 | 2 | 3 |
| son | 1 | 0 | 1 | 1 | 1 | 2 |
| rumba | 2 | 1 | 0 | 2 | 2 | 3 |
| soukous | 2 | 1 | 2 | 0 | 2 | 3 |
| bossa | 2 | 1 | 2 | 2 | 0 | 1 |
| gahu | 3 | 2 | 3 | 3 | 1 | 0 |

Son is the centre. It is one swap from four of the five others.

**Worked example, path** [measured]. Four on the floor to `x..x..x...x.....` takes five swaps:

```
x...x...x...x...   syncopation 0
x..x....x...x...   2
x..x....x..x....   4
x..x....x.x.....   3
x..x...x..x.....   6
x..x..x...x.....   5
```

Each line is a usable rhythm. The syncopation does not rise evenly. So the order of the swaps is a musical choice. Our order picks the swap that changes syncopation most evenly.

**Compare with a crossfade.** A crossfade by chance makes both patterns play at half strength in the middle. A swap path always has the right number of hits.

## A14. Humanising that follows a pattern

**Formula.** `time = grid + amount · P[drum][place] + loose · d`, where `P` is a fixed shape and `d` is a slow drift. The same form works for loudness.

**Facts for the numbers**

- Loose part: about 8 ms for a top session drummer [read, S19]. About 18.5 ms for jazz piano [read, S21].
- The drift is not white noise. It has memory. The scaling exponent is 0.58 for short and 1.19 for long stretches [read, S19].
- A learned model misses real drummers by 18.5 ms on average. Simply copying the nearest played example misses by 22 ms [read, S29]. So a stored real example is already good.
- Plain random timing has little effect on listeners [read, S29, which cites it].

**Worked example.** Shuffle hats at 84 beats a minute. The shape puts the second note at 64.2 % of the beat, with loudness 1.0 and 0.5. The loose part is 8 ms. The snare gets a fixed few milliseconds late. Every cycle repeats the shape. Only the 8 ms change.

**Our Groove device today** has the drift, but not the shape per drum [read]. At full Loose the spread is about 20 ms at 120, by the note in its code [read].

**Limit in real time.** A live device can delay a note, but it can not play it early. There are two ways out. The step sequencer knows the next step, so it can play early. A device behind a clip must delay everything by the largest early shift, and the track must be moved back by the same time with its track delay [memory]. Whether that works cleanly in Live is not checked.

## A15. Markov and other generators

**Markov chain.** Count which gap follows which gap. Then walk through the table.

**Worked example** [measured]. Son clave has the gaps 3 3 4 2 4. After 3 comes 3 or 4, each half the time. After 4 comes 2 or 3. After 2 always comes 4. The uncertainty is 0.8 bits per hit. Only ten closed walks fill 16 steps. Five are the turns of the son clave. Five are the turns of 3 3 3 3 4, and one of these is the bossa nova pattern. So a tiny table gives a family with one character. Fixing the total length keeps it in the bar.

**Others**

| Generator | Strong side | Weak side | In our suite |
|---|---|---|---|
| Euclidean | Always clean | Soon sounds the same | Yes |
| Chance weighted by metre | Simple density knob | No memory | Partly, in Drum Pattern |
| Markov, longer memory | Learns from the player's clip | Needs enough notes | Yes, in Variation |
| Cellular automaton | Long evolving forms | Hard to aim | Yes, in Evolving Pattern |
| Grammar | Phrases and endings | Hard to edit | No |
| Trained network | Real timing and loudness | Fixed 4/4, the bias of its data | No |
| Swap path between two patterns | Every step is usable | Needs two patterns | No |

## A16. Syllables as an input method

**Idea.** People can say a rhythm before they can program it.

| Count | South Indian spoken form | Beat-based school form |
|---|---|---|
| 2 | ta ka | ta di |
| 3 | ta ki ta | ta ki da (triple beat) |
| 4 | ta ka di mi | ta ka di mi |
| 5 | ta di gi na tom | |
| 8 | ta ka di mi ta ka jo nu | |

Sources: [snippet, S33] and [snippet, S34]. The school form ties each syllable to a place in the beat. The Indian form ties the word to a group length. A tool must say which one it uses.

**Parser rule.** Each syllable is one step. Each word start is an accent. A dot or dash is a rest.

**Worked example.** `taka dimi taka takita` gives groups 2 2 2 3. That is a 9-step bar with accents on 0, 2, 4 and 6. This is the aksak pattern of A1.

**Ending in three.** A phrase is played three times, so that the last hit lands on the one. With phrase length `p` and gap `g`, the last hit lies `3p + 2g − 1` steps after the start. Set this equal to the cycle.

| Cycle | Solutions (phrase, gap) [measured] |
|---|---|
| 16 | 3, 4 and 5, 1 |
| 32 | 3, 12; 5, 9; 7, 6; 9, 3; 11, 0 |
| 14 (7/8) | 3, 3 and 5, 0 |
| 12 | 3, 2 |

The term for this ending differs between north and south India [snippet, S33]. The formula is ours.

**Box notation** is the visual cousin. One box is one time unit. A mark is a hit. It was used for African music from the early 1960s. People without training can read it [snippet, S35]. It shows no feel, unless a mark can move inside its box.

---

# Part B. Tools

**How the tools were studied.** Mostly through search results, some through papers and licence files. No tool was run. Reviews by sellers were treated with care. "Likes" and "dislikes" are single voices, not surveys. The numbers in brackets count the tools.

## B1. Live's own tools

| Tool | What it does | Liked | Disliked or limited |
|---|---|---|---|
| (1) Rhythm generator | Up to 16 steps, pattern, density, split, accents [read, file 03] | Quick layered drum patterns [snippet, S36] | Makes a clip, does not play along. Not automatable in 2024 [read, file 03]. Live 12.3 added a layout for it on Push 3 with Drum Racks [read, file 03] |
| (2) Euclidean generator | Up to four voices with turn and loudness [read, file 03] | | The same limits |
| (3) Clip transformations: quantise, chop, ornament, time warp and others | Change selected notes [read, file 03] | Precise and creative [snippet, S36] | No rhythm measure, no second line |
| (4) Free clip tools pack | Phase, polyrhythm, stages, retrigger, slice shuffle [read, file 03] | Six generators in one polyrhythm tool [snippet, S37] | Not on Push alone, by its page [read, file 03] |
| (5) Generators pack | Six-voice drum patterns and acid lines [read, file 03] | | Clip only |
| (6) Sequencers pack | Step sequencer with conditions, step arpeggiator, four lanes with rules [read, file 03] | The step page is clear for chance [snippet, S37, by the maker] | Suite only |
| (7) Groove Pool | Applies timing and loudness from a groove file to a clip. Can learn from a clip [snippet, S38] | Does not change the notes until you commit | Works on a whole clip. No way to aim at one pad was found. You do not see the effect. Learning is missing in the small editions [snippet, S38] |
| (8) Follow actions | Start another clip after a set time, with odds [snippet, S39] | Easy fills: a loop three times, then a variation | Can not be set up from Push [snippet, S40]. Works on clips, not on notes |
| (9) Chance and loudness range per note | Each note has its own odds [snippet, S39] | Simple | Every note decides alone |
| (10) Step Sequencer in Live 13 | Rows with own length, rate, direction and swing. Steps with offset, length, repeat, bend and chance [read, file 03; snippet, S41] | Good for quick ideas [snippet, S41] | Beta. Release is planned for early 2027 [snippet, S41]. One reviewer wanted more directions [read, file 03] |

**Idea worth having.** Tools that change notes the player already has. **Licence.** Closed. **Gap.** Feel per drum, knowledge of a second track, a view of what the groove does, and all of it on Push alone.

## B2. Push 3's step sequencer

(11) Facts from the manual, seen in search results [snippet, S42]:

- Hold a step and turn a knob for nudge, length, loudness, loudness range and chance.
- Nudge is shown as a percentage, measured from the nearest sixteenth.
- Several steps can be held together. All steps of one pad can be changed with Select.
- Layouts for drums are loop selector, 16 loudness levels, and 64 pads.

Limits:

- Loop length belongs to the whole clip, not to one drum. This is what guides describe [snippet, S43]. A page that says it in plain words was not found.
- The usual way around is one track per drum [estimate].
- One user calls the sequencer on Push alone very limited. Another calls it the best of two worlds. Users miss locks and conditions as on other machines [snippet, S40].
- Live 13 brings the new step sequencer to Push, but expressive step editing is not on Push 2 [snippet, S41].

**Gap.** Lanes of different length, rules between drums, ring fill, and feel. The nudge is already there. We must not sell nudge as new.

## B3. Max for Live devices

| Tool | Idea | Notes |
|---|---|---|
| (12) Strokes | Eight-channel ring sequencer. Stores four patterns and fades between them. Later versions add modulation and a plugin [snippet, S44] | Licence not found. The plugin still needs a helper device in Live |
| (13) Polyrhythmus | Even divisions as an arpeggiator or drum source [snippet, S37] | Free. Licence not found |
| (14) Grids4Live | Port of a map sequencer with a ring mode [snippet, S37] | The original code is GPL, see B4 |
| (15) Prana Tracker | 16 tracks in tracker layout, mapped to a Drum Rack [snippet, S37] | Licence not found |
| (16) sq05 | Two ring voices, up to 16 events [snippet, S37] | Licence not found |
| (17) euclidean-grid | Ring sequencer for a grid controller, made in Max [snippet, S44] | No licence file at the usual place. Do not copy |
| (18) Trifecta | Three lines, each split up to 64 times, with chance [snippet, S43] | Licence not found |
| (19) Magenta Studio | Trained models for drums: continue, groove, turn a tapped rhythm into drums [read, file 03] | Apache-2.0 [read]. Heavy, works on clips |
| (20) kin.rhythmicator | Density, variation, syncopation and metrical strength as knobs. Follows Live's metre [snippet, S10] | Research device from 2010. Licence not found |

**Idea worth having.** Tool 20: knobs that name musical qualities. Tool 12: patterns to fade between. **Gap.** Fading in tool 12 is a crossfade as far as the text says, not a swap path. Few devices are laid out for Push banks. None found gives measured feel per drum.

## B4. Hardware

| Tool | Idea | Liked | Disliked or limited |
|---|---|---|---|
| (21) Euclidean Circles | Rings of lights set by hand [memory]. Also works as a plain step sequencer [snippet, S45] | Fun, direct to play | No control inputs |
| (22) Pamela's Pro Workout | Clock and modulation source with ring rhythms [snippet, S45] | One of the best ring settings: steps, hits, turn | A small screen and many pages [memory] |
| (23) Grids | A map of drum patterns with X, Y, density and chaos [snippet, S46] | No programming needed | Fixed map [estimate]. GPL [read, licence note]. Do not use its code or its map |
| (24) Marbles | Randomness that can lock into a loop [read, file 03] | | MIT [read, file 03] |
| (25) T-1 | 16 tracks, one knob per quality, ring rhythm at the heart [snippet, S47] | Very hands-on | Takes time to learn. Price |
| (26) OXI One | Many modes, up to 128 steps, chance [snippet, S48] | Many functions have their own button | Dense |
| (27) Hapax | Two projects at once, many automation lanes [snippet, S48] | Clear surface | |
| (28) Elektron boxes | Conditions per step: chance, every x of y, fill, first, previous, neighbour [snippet, S49] | Short loops that keep changing | Hidden in menus. Fill may need two hands. The neighbour rule reads conditions, not plain steps. It confuses people |
| (29) TR-8S | Own last step per track, chance per step and for all, sub-steps [snippet, S50] | One master control for all chance | Fine settings are fiddly |
| (30) TR-909 | Six or seven shuffle settings [snippet, S28] | A known feel | One amount for the machine |
| (31) MPC line | Swing in percent, 50 to 75 [snippet, S27] | The number everybody knows | Moves only every second sixteenth |
| (32) Polyend Play | Play modes and random tools per step [snippet, S51] | Fast and lively | Unusual way of working |

**Ideas worth having.** One knob per musical quality. One master chance. Own last step per track. The neighbour rule, but stated clearly. **Gap.** None of these shows how two drums relate. Nothing is known here about feel per drum beyond swing.

## B5. Plugins and apps

| Tool | Idea | Liked | Disliked or limited |
|---|---|---|---|
| (33) Playbeat | Eight lanes. One button makes a new pattern. A slider sets how complex it is [snippet, S52] | Very fast. Easy export | Good moments get lost if not saved. Used beside a main sequencer |
| (34) XO | Drum sounds on a map plus a sequencer [snippet, S53] | Accent shaping under the grid. Swing per track | Users report 4/4 only, two bars, fixed lanes |
| (35) Patterning | Circular drum machine. Each ring has its own length, step, direction, swing and auto-turn [snippet, S54] | Odd lengths become easy | Eight tracks are too few for one user |
| (36) Polybeat | Own length per drum, 1 to 32 [snippet, S43] | | |
| (37) Polymeter | Each track has its own loop length [snippet, S43] | | Licence not checked |
| (38) Dubler 2 | Voice to notes, also mouth drums [snippet, S55] | Good for beats | Delay depends on the microphone. Notes need cleaning |
| (39) XronoMorph | Balanced and well-formed rhythms from shapes [snippet, S2] | Deep and free of the grid | Licence not checked. Abstract for a beat maker [estimate] |

**Idea worth having.** The accent shape under the grid. The complexity slider before the button. **Gap.** Apps rarely work with the player's own Drum Rack without routing. "Undo to the pattern I liked" is missing. A seed solves it, and our devices have seeds.

## B6. Circular displays and box notation

(40) Groove Pizza shows a bar as a circle with shapes. Squares and triangles sound steady. An uneven seven-sided shape gives the bell pattern. Its team names two limits: no live playing mode, and it is not usable for blind people [snippet, S56].

| Display | Good for | Bad for |
|---|---|---|
| Circle | Turn, evenness, opposite hits, different lengths | Exact timing, long patterns, eight pads in a row |
| Boxes in rows | Comparing lines, reading, Push pads | Turn, different lengths |
| Line with moving marks | Feel | Overview |

**Advice** [estimate]. Boxes on the pads. Circle on the screen. Moving marks for feel. Always say the state in text as well.

## B7. Live coding pattern languages

| Tool | Licence | Idea worth having |
|---|---|---|
| (41) TidalCycles | GPL-3 [read] | Short text for rhythm: `bd(3,8)`, `{bd cp hh}%8` [snippet, S57] |
| (42) Strudel | AGPL-3 or later [read] | The same in a browser |
| (43) Sonic Pi | App parts MIT, web app and plugin AGPL-3, whole under AGPL-3 [read] | Friendly start for beginners |
| (44) FoxDot and its follower Renardo | CC BY-SA 4.0 [read, licence file and package page] | Drum text like `x-o-` [memory] |
| (45) SuperCollider | GPL-3 [read] | Patterns as objects |
| (46) Orca | MIT [read] | A grid where letters are machines |
| (47) Gibber | MIT [read] | Browser music with patterns |
| (48) isobar | MIT [read] | A Python library with many generators |
| (49) pattrns, also called afseq | AGPL-3 [read] | Rhythm scripts for a tracker |
| (50) Bol Processor | BSD-style, for the project [snippet, S58] | Rhythm grammars made with tabla players |

**Note.** Sonic Pi is often called MIT [memory]. Its licence page now puts the whole under AGPL-3. Only parts are MIT [read].

**Gap.** All need typing. The text idea is good for one thing here: a pattern as a short word that can be stored, shared and pasted. Our own short form can be `3+3+2` or `5 in 16 turn 6`. The idea of such a notation is free. The code is not ours to take.

## B8. Academic interfaces

| Tool | Idea | Limit |
|---|---|---|
| (51) Models trained on the free drum recordings | Tap a rhythm and get a kit part with real timing. Fill a missing drum. Copy a feel [read, S29] | 4/4, mostly one style family |
| (52) GrooveTransformer | A triangle between pattern A, pattern B and the live player. Density per voice. The player felt as if conducting the drums [read, S59] | Fixed 4/4, fixed tempo, two bars. Western bias. Licence file not found |
| (53) Cognitive drum computer | Finds duple and triple moments and swings each in its own way [read, S12] | One author, small measured set |

Tool 20 also belongs here.

**Idea worth having.** Play against the machine: the more you play, the more it follows. This can be made with rules, without a network.

## B9. What our own devices already do

Read in the code of `Technical/m4l/devices` and in `Technical/docs/ROSTER_M4L.md`. All are unproven in Live. Names in brackets are the planned plain names.

| Device | Does | Missing for rhythm |
|---|---|---|
| spokes (Euclidean Rhythm) | Four lanes, 1 to 32 steps, hits, turn, accent on the first hit, vary, seed. Writes a clip | Known turns (A1). Lanes count from the start of the selection, not of the clip. No live version for Push alone |
| pocket (Groove) | Swing 50 to 75 % on eighths or sixteenths, lean, drifting looseness, accent, strum | One swing for all drums. Only duple swing. 4/4 accents. No measured shapes |
| automaton (Evolving Pattern) | Cellular automaton as notes or rhythm | No aim at density or syncopation |
| beatmap (Drum Pattern) | Map of four corners, density per drum, chaos, fill | 16 steps and 4/4 only. Four corners |
| condition (Chance) | Odds, every n, fill, rolls. Results repeat with the seed | One setting for all notes in range. No rule between drums |
| ghost (Ghost Notes) | Places quiet notes by metre and neighbours. Reads the clip's swing | One drum. Weights for 4/4 |
| hocket (Note Splitter) | Deals notes to 2 to 6 parts | Splits one line, does not make a partner |
| patternarp (Arpeggiator) | 16 steps, accent cycle with its own length | One line |
| gridwork (Step Sequencer) | 64 steps, eight drum lanes or one melody. Loudness, chance, up to 8 repeats, length and pressure per step | One loop length and one rate for all lanes. No nudge, no conditions, no ring fill |
| echoes (Note Echo) | Repeats notes with pitch and chance | No canon that avoids collisions |
| strum (Strummer) | Eight hand movements | Strokes are evenly spaced |
| learner (part of Variation) | Learns from the selected clip | Needs at least eight notes |
| mutate (part of Variation) | Variation with a distance knob. Small changes stay inside larger ones | Goes away from one pattern, not towards a second |

**Good base to keep.** Seeds that repeat. Changes that nest. Eight knobs per bank. Clip tools and live devices share ideas, so one rhythm core can serve both.

**Nothing in the suite does:** clave alignment, canon or phasing, tapped or spoken input, morphing to a target, additive metre, measured feel, a view of contrast between two lines.

**Another team collects the world rhythm data.** This file only gives the maths that can use it.

---

# Part C. Twelve ideas, ranked

Ranked by use to a player with a Push who also plays Ableton's own Drum Racks and instruments. The ranking, effort and risk are [estimate]. All send plain notes, so a Drum Rack or an instrument can follow in the same track. "Live" means a real-time device, the only kind that can reach Push alone. "Clip" means a clip tool.

| Rank | Idea | Goes into | Kind | Effort | Main risk |
|---|---|---|---|---|---|
| 1 | Feel per drum | Groove | Live and clip | Medium | Early notes in real time |
| 2 | Lanes with their own life | Step Sequencer | Live | Medium | Pad control is unproven |
| 3 | One rhythm in, whole kit out | Drum Pattern | Live and clip | Medium | Must not sound like a machine |
| 4 | Rules between drums | Chance | Live | Small | Easy to confuse people |
| 5 | Morph by swaps | Variation | Live and clip | Small | None large |
| 6 | Partner line | New, or Bassline | Live and clip | Medium | Reading another track |
| 7 | Off-beat dial | Groove or Variation | Live and clip | Small | Players may read it as a score |
| 8 | Live ring rhythm with known turns | Euclidean Rhythm | Live | Small | Overlaps with Live's own |
| 9 | Duple to triple slider | Groove | Live and clip | Medium | Early notes in real time |
| 10 | Clave check and turn | Euclidean Rhythm or Drum Pattern | Clip | Small | The rule is not complete |
| 11 | Canon that never collides | Note Echo | Live | Small | Niche |
| 12 | Say it, and end it in three | Step Sequencer | Live and clip | Medium | Typing on Push |

### 1. Feel per drum

Kick, snare, hats and percussion each get a timing and loudness shape. The shape repeats. A small drift lies on top. Shapes to start with: jazz ride that follows the tempo, shuffle at 1.79, jembe short-medium-long, late snare, classic machine swing. One "Amount" knob goes from the grid to the full shape.
**What is new.** Our Groove has one swing for all drums. The Groove Pool works on a whole clip. No tool found offers measured shapes per drum with their source. A picture shows each mark move.
**Uses.** A11, A14.
**Check without Live.** Compare the output offsets with the tables in A11.

### 2. Lanes with their own life

Each drum lane gets its own length, rate, nudge and direction. Hold a lane and set hits and turn to fill it as a ring. The screen shows after how many bars all lanes meet.
**What is new.** For us: all of it. Against Live 13: the ring fill, the "meet after" number, and that it is meant for Live 12 as well. Own length per row is not new there.
**Uses.** A1, A5, A6.

### 3. One rhythm in, whole kit out

Tap one rhythm on a pad, or take it from a clip. The tool writes kick, snare, hats and percussion around it. Strong hits go to the kick. Gaps go to quiet notes. The back beat stays if you want it. Knobs: density, contrast, fill, follow.
**What is new.** It works with rules, not with a trained network. So it can be built for real time and for any metre, and it can show its reason. The trained tools read for this file are fixed to 4/4.
**Uses.** A3, A4, A7.

### 4. Rules between drums

"Play only if the kick did not." "Play only if the last roll played." "Every third time." "Only while I press." One master chance knob on top.
**What is new.** Our Chance has one setting for all notes. The known hardware rule reads only other conditions. Ours reads what really sounded, and says it in a sentence on the screen.
**Uses.** A4, B4.

### 5. Morph by swaps

Store pattern A and pattern B. One knob walks from A to B. Every stop is a full rhythm with the right number of hits. The touch strip or pressure can drive it.
**What is new.** Others crossfade or roll dice. Our Variation goes away from one pattern, but not towards a second one. The order of steps can follow syncopation.
**Uses.** A13.

### 6. Partner line

It listens to the drums and writes a bass, stab or percussion line. One knob goes from "with the kick" to "between the hits". Pitches come from the held chord or the scale of the set.
**What is new.** Contrast between two lines as a knob, with the numbers shown. Our Note Splitter only divides one line. This idea serves Ableton's instruments, not only drums.
**Uses.** A4, A10.

### 7. Off-beat dial

One knob pushes hits to the weaker step before them, or pulls them back onto the beat. Chosen drums stay fixed, for example the back beat.
**What is new.** It changes notes the player already has. Research tools offer this only for generated notes, as far as was found. The value is shown as "off the beat", never as quality.
**Uses.** A3, A7, A12.

### 8. Live ring rhythm with known turns

The Euclidean device as a live device with four lanes for Push alone. A list offers known turns and also patterns that are not Euclidean, such as the claves. Rings can use groups of 2 and 3.
**What is new.** The named list with checked turns, and the jump from a ring to the nearest known rhythm by swap distance. The ring itself is old.
**Uses.** A1, A2, A7, A13.

### 9. Duple to triple slider

One slider moves a whole beat between a triple and a duple feel. It stops at places that were measured in real music. A second control plays 3 against 2 or 4 against 3 on a chosen drum.
**What is new.** Normal swing moves one note of a pair. This moves every note of the beat. The son clave turns into its 6/8 form and back.
**Uses.** A5, A8, A11.

### 10. Clave check and turn

It reads a clip and says 3-2, 2-3 or unclear, and why. One button turns the part by half a cycle. A second lays a chosen bell or clave over it to hear the fit.
**What is new.** No tool found does this inside a music program. It must say "unclear" often enough.
**Uses.** A9.

### 11. Canon that never collides

One rhythm goes to two to six pads or instruments. The entry times come from the tiling list, so no two hits fall together. A phase mode shifts one voice every few bars.
**What is new.** The promise of no collisions. Our Note Echo and Note Splitter can not give it. Good for tuned percussion and for sending parts to several racks.
**Uses.** A10.

### 12. Say it, and end it in three

Type or choose `taka dimi taka takita`, or `2+2+2+3`. The lane is filled, accents included. A button writes an ending that is played three times and lands on the one.
**What is new.** Words as input for odd metres, and an ending that always fits. On Push the words are chosen from a list, because there is no keyboard.
**Uses.** A7, A16.

### Shared work first

All twelve need the same small core: a pattern type, metrical weights for any grouping, the measures of A2 to A4, swap paths, and a feel table. It needs no Live to test. The tables marked [measured] above can be its first tests.

**Suggested feel table.** For each drum role and each place in the cycle: shift as a share of one step, loudness from 0 to 1, tempo range, source, and mark. A shape without a source is labelled "made by us".

## Questions for the day with Live and Push

1. Can a live device delay all notes, and can the track delay move them back without trouble?
2. Do the pads of the step sequencer reach our device on Push with and without a computer?
3. Is loop length on Push 3 really only per clip?
4. Do clip tools appear on Push alone with the current version? What does the Push layout of the Rhythm generator offer?
5. Can one track read the notes of another track fast enough for the partner line?
6. Does Live's own swing on top of our feel shape add up in a sensible way?

## What could not be checked

- Nothing was opened in Live, Max or on Push. No tool in Part B was run.
- Most facts about tools, and many about older papers, come from search results only. The full pages were refused by the network.
- Samba timing values, a table for famous funk drumming, and exact values for modern hip-hop were not found.
- Swing of other classic drum machines was not found. The 909 numbers are one user's test.
- The definition of off-beatness and the weight list for metric complexity are from memory.
- Licences not found: tools 12, 13, 15, 16, 17, 18, 20, 37, 39, 52. Treat them as closed.
- Opinions on tools are few. For several tools only one side was found.
- The owner's own rhythm sources are on another computer. They were not used here.

## Decisions made without asking

- "Tool" counts one product or one built-in function. Our 13 devices are counted apart from the 53 others.
- Product names appear here only to say what was studied. None is meant for our names or texts.
- The word "contrast" and its formula are ours.
- For tool 23 only the licence note at the head of one source file was read. The file was then deleted.

## Sources

| Key | Source |
|---|---|
| S1 | Demaine and others, The Distance Geometry of Music, 2009. https://arxiv.org/abs/0705.4085 |
| S2 | Milne and others, XronoMorph, NIME 2016. https://nime.org/proc/nime2016_milne/ |
| S3 | Toussaint, A Comparison of Rhythmic Similarity Measures, ISMIR 2004. https://archives.ismir.net/ismir2004/paper/000134.pdf . Edit distance and listeners: https://typeset.io/pdf/the-edit-distance-as-a-measure-of-perceived-rhythmic-3nw92262a5.pdf . The ranking came from the same search, page not certain |
| S4 | Fitch and Rosenfeld, Perception and Production of Syncopated Rhythms, 2007, on Longuet-Higgins and Lee 1984 |
| S5 | Gómez and others, Bridges 2005. https://archive.bridgesmathart.org/2005/bridges2005-73.html . Formula seen in https://code.soundsoftware.ac.uk/hg/syncopation-dataset |
| S6 | Hoesl and Senn, 2018. https://journals.sagepub.com/doi/full/10.1177/2059204318791464 |
| S7 | Senn and others, 2024, preprint. https://osf.io/preprints/psyarxiv/5rfw7 |
| S8 | Thesis on rhythm measures, McGill. https://escholarship.mcgill.ca/downloads/rn301491t |
| S9 | Toussaint, The Geometry of Musical Rhythm, chapters on complementary and interlocking rhythms. https://www.taylorfrancis.com/books/9781466512030/chapters/10.1201%2Fb13751-31 |
| S10 | Sioros and Guedes, NIME 2011. https://nime.org/proc/nime2011_sioros/ and https://zenodo.org/records/10083719 |
| S11 | Gómez and others, Binarization and Ternarization, Bridges 2007. https://archive.bridgesmathart.org/2007/bridges2007-99.html |
| S12 | Weede, Polymetric Rhythmic Feel for a Cognitive Drum Computer, 2016. https://arxiv.org/abs/1606.06197 . Quotes Polak 2010: https://www.mtosmt.org/issues/mto.10.16.4/mto.10.16.4.polak.php |
| S13 | Vurkaç, 2012. https://journals.library.columbia.edu/index.php/currentmusicology/article/view/5234 |
| S14 | Clave direction dataset. https://archive.ics.uci.edu/dataset/324/firm+teacher+clave+direction+classification |
| S15 | Bridges 2006, on the clapping piece and the bell. https://archive.bridgesmathart.org/2006/bridges2006-49.html |
| S16 | On tiling canons. https://arxiv.org/abs/2112.05249 |
| S17 | On perfect rhythmic tilings. https://arxiv.org/abs/2612.27446 |
| S18 | Friberg and Sundström, Music Perception 19(3), 2002 |
| S19 | Räsänen and others, 2024. https://arxiv.org/abs/2411.06892 |
| S20 | Honing and de Haas, 2008, on swing and tempo |
| S21 | Datseris and others, 2019. https://arxiv.org/abs/1904.03442 |
| S22 | Nelias and others, 2022. https://www.nature.com/articles/s42005-022-00995-z |
| S23 | Naveda and others, 2011. https://biblio.ugent.be/publication/2111245 |
| S24 | Haugen and Danielsen, 2020, Journal of New Music Research 49(4), and a thesis by the first author |
| S25 | Câmara, thesis, Oslo. https://www.duo.uio.no/handle/10852/79965 |
| S26 | Practitioner and thesis pages: https://gazillionindustries.com/j-dilla/ , https://practice-room.app/studies/dilla , https://www.researchgate.net/publication/322119577 , https://www.ethanhein.com/wp/2022/dilla-time-in-chameleon/ |
| S27 | Interview on swing, Attack Magazine |
| S28 | https://www.kvraudio.com/forum/viewtopic.php?t=261858 and https://www.modwiggler.com/forum/viewtopic.php?t=135002 |
| S29 | Gillick and others, 2019, Learning to Groove. https://arxiv.org/abs/1905.06118 |
| S30 | Witek and others, 2014, PLoS ONE 9(4) e94446, with a later correction |
| S31 | Spiech and others, preprint. https://osf.io/preprints/psyarxiv/vm4x5 |
| S32 | Senn and others, 2016. https://www.frontiersin.org/journals/psychology/articles/10.3389/fpsyg.2016.01487 |
| S33 | https://en.wikipedia.org/wiki/Konnakol and https://musiccycles.arts.ubc.ca/?p=21167 |
| S34 | https://www.takadimi.net/basics.html |
| S35 | https://en.wikipedia.org/wiki/Time_unit_box_system |
| S36 | https://www.soundonsound.com/techniques/ableton-live-12-midi-generators and https://www.recordingmag.com/april-2024-ableton-live-12/ |
| S37 | https://www.ableton.com/en/packs/sequencers/ , https://www.ableton.com/en/packs/midi-tools , https://bedroomproducersblog.com/2014/07/23/polyrhythmus-free/ , https://cycling74.com/projects/prana-tracker-max-for-live , https://cycling74.com/projects/max-for-live-sq05-euclidean-sequencer |
| S38 | https://www.ableton.com/en/live-manual/12/using-grooves/ |
| S39 | https://www.soundonsound.com/techniques/follow-actions , https://www.soundonsound.com/techniques/ableton-spicing-midi-drum-parts , https://musicradar.com/how-to/how-to-vary-your-beats-with-midi-probability-in-ableton-live-11 |
| S40 | https://www.musicradar.com/reviews/ableton-push-3 , https://forum.ableton.com/viewtopic.php?p=1812143 , https://www.elektronauts.com/t/push-3-standalone-vs-octatrack-mk2/194564 |
| S41 | https://www.ableton.com/live/all-new-features/ , https://www.attackmagazine.com/technique/tutorials/building-beats-with-ableton-live-13/ , https://synthanatomy.com/2026/11/ableton-live-13-major-update-brings-step-sequencer-ara-2.html |
| S42 | https://www.ableton.com/en/push/manual/ |
| S43 | https://www.sweetwater.com/sweetcare/articles/ableton-push-3-building-a-live-set/ , https://apps.apple.com/us/app/polybeat/id1542598929 , https://polymeter.sourceforge.io/features.html , https://cycling74.com/ja/projects/trifecta |
| S44 | https://cdm.link/strokes-euclidean-drum-sequencer-max-for-live/ , https://www.soundonsound.com/reviews/cong-burn-strokes , https://github.com/jaseknighter/euclidean-grid |
| S45 | https://musicradar.com/reviews/vpme-euclidean-circles-v2 , https://www.perfectcircuit.com/signal/pams-new-workout-euclidean-sequencing |
| S46 | https://pichenettes.github.io/mutable-instruments-documentation/modules/grids/downloads/grids_quickstart.pdf |
| S47 | https://www.musicradar.com/reviews/torso-electronics-t-1-algorithmic-sequencer , https://magneticmag.com/2024/05/torso-t-1-sequencer-review/ |
| S48 | https://www.perfectcircuit.com/signal/oxi-one-review , https://www.perfectcircuit.com/signal/squarp-hapax-review , https://www.elektronauts.com/t/squarp-instruments-hapax-vs-oxi-one/173271 |
| S49 | https://www.elektronauts.com/t/ot-trig-conditions-trc-thread/44828 |
| S50 | https://www.recordcase.de/en/roland-tr-8s-review , https://synthtopia.com/?p=131543 |
| S51 | https://www.soundonsound.com/reviews/polyend-play , https://www.musicradar.com/reviews/polyend-play |
| S52 | https://www.musicradar.com/reviews/audiomodern-playbeat-3 , https://www.attackmagazine.com/reviews/gear-software/playbeat-4-ai-driven-sequencing-done-right/ |
| S53 | https://www.kvraudio.com/forum/viewtopic.php?p=8268504 , https://musicradar.com/reviews/xln-audio-xo |
| S54 | https://www.soundonsound.com/reviews/olympia-noise-co-patterning |
| S55 | https://musictech.net/reviews/software-instruments/vochlea-dubler-2-review/ , https://www.soundonsound.com/reviews/vochlea-dubler-2 |
| S56 | https://wp.nyu.edu/musedlab/tag/rhythm |
| S57 | https://tidalcycles.org/docs/reference/mini_notation/ |
| S58 | https://sourceforge.net/projects/bolprocessor/ |
| S59 | GrooveTransformer, NIME 2024. https://arxiv.org/abs/2509.05145 |
| file 03 | `Inputs/research/03_instruments_and_midi.md`, which holds its own sources |

Licence files were read on 2026-12-28 from the projects' public repositories, and from the package pages for Strudel and Renardo.
