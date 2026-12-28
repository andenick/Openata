# 27. Rhythms of Europe and North America

This report belongs to the data file `Technical/data/rhythms/europe_north_america.json`. The file holds 60 rhythms with 182 written lines. This text says what they are worth, how the traditions count, what a step grid loses, where sources disagree, and what is missing.

**Marks.** [read] I opened the source. [snippet] I saw only a search result. [measured] measured by me on a public data set of drum performances. [calc] my calculation. [memory] not checked. [estimate] my guess.

**Limits of this work.** The network refused nearly every website, so most sources are search results and not pages. Of 119 different sources in the file, 5 were read and 114 were seen as snippets. 22 of the 60 rhythms rest on at least one source that was read or measured; the other 38 rest on snippets only. The shared search budget ran out near the end. Nobody has played these patterns in a music program or to a player of the tradition. The collection the owner has made is not included; it should be compared later.

---

## 1. Conclusions

1. **One grid is not enough.** The file needs grids of 3, 4, 6, 8, 9, 10, 12 and 16 steps. A rhythm tool must let the user choose the number of beats and the steps in each beat, and let beats have unequal length.
2. **Start point and accents matter more than the notes in flamenco.** Five of its forms share one ring of five accents. They differ in where the count begins, which accent moves by one step, the speed and the song [read 1]. A "rotate" control and an "accent" lane do more here than fifty presets.
3. **Some unevenness is the rhythm itself.** In telespringar the three beats take about 38, 34 and 28 % of the bar [snippet 9]. Making them equal destroys the dance. Such a shift must not sit under a "humanise" knob that people turn to zero.
4. **Other unevenness belongs to the player.** In five swing performances the ratio of long to short ran from 1.0 to 2.0, and the same drummer gave 1.0 and 1.5 at the same tempo [measured]. There is no single "swing amount" for jazz.
5. **New Orleans really is in between.** In all eight New Orleans funk performances, by four drummers, the inner sixteenths came late, by 0.12 to 0.21 of a step [measured]. That is about 1.3 to 1.5 to one [calc]: neither straight nor triplet. For general funk the range is wide, from -0.08 to +0.24 [measured].
6. **Each drum needs its own timing.** In the gospel performance the foot was early while the soft snare strokes were late [measured]. Our data format has one shift per step for all parts. I propose an optional field `part` in the timing list.
7. **Four entries are marked sacred.** Even-beat and long-short powwow drumming, tammurriata, and gospel shout. I propose that the two powwow entries stay in the documentation and do not become a preset until a drum group has been asked.
8. **Tempo is the weakest column.** For 54 of 60 rhythms the tempo is my estimate, fully (50) or in part (4), and is marked so.

---

## 2. What is in the file

| Group | Rhythms | Worth |
|---|---|---|
| Flamenco (11) | soleá, bulerías, alegrías, seguiriyas, guajiras, fandangos de Huelva, sevillanas, tangos, tientos, tanguillos, rumba | Accents are strong [read 1, 2]. Only palmas are complete; cajón and guitar are missing. |
| Ireland, Scotland (6) | reel, double jig, slip jig, polka, hornpipe, strathspey | Reel, jig and hornpipe good; the other three are built from descriptions. |
| Basque, Iberian (5) | zortziko, txalaparta, jota, muiñeira in the new and old way, adufe | Muiñeira good. Txalaparta is one example of an improvisation. |
| Italy (3) | tarantella, pizzica, tammurriata | Strokes good for the first; tammurriata is only a frame. |
| Nordic (2) | telespringar, polska with two types | Telespringar has measured beat lengths. |
| Central and eastern Europe (4) | polka, Viennese waltz, mazur with oberek, polonez | Good for the bare pattern. |
| Early music (3) | pavane, galliard, six rhythmic modes | Theory and steps are clear; drum lines hardly exist. |
| Military (2) | Three Camps (one measure), quick march | Skeletons only. |
| Native American (2) | even beat, long-short beat | Good description, on purpose without honour beats. |
| African American roots and dance (4) | hambone, ragtime, second line, New Orleans funk | The last two are measured. |
| Jazz, blues, gospel (5) | swing with brushes, shuffle, slow blues, half-time shuffle, shout | Strong: text and measurement agree. |
| Rock, soul, funk, metal (9) | hambone clave beat, rock beat, punk and D-beat, blast, gallop, soul with four snares, Memphis soul, funk with ghosts, go-go | Mostly strong. Go-go lacks its conga parts. |
| Country, Louisiana (4) | train beat, bluegrass, Cajun two-step and waltz, zydeco | Train beat measured; Louisiana weak. |

Certainty in the file: 44 "two independent sources agree", 10 "reconstructed from description", 4 "one source", 2 "disputed". **Read "two sources agree" with care: in most cases both were snippets.**

The kit lines for New Orleans, funk and soul are **averages of many bars**. They copy no single performance and no record.

---

## 3. How the traditions count and teach

**Flamenco counts a cycle, not bars.** Players say "compás de soleá" or "compás de tango" and not "three-four" [snippet 3]. The hands teach it: loud claps (fuertes or claras) on the accents, soft cupped claps (sordas) between [read 1]. Seguiriyas is counted as five strokes, two short, two long and one short, and not as twelve [snippet 4]. Bulerías is felt from 12. Singing floats over the compás and must meet it at the close [read 1].

**Irish drumming is taught by stroke direction.** Down and up strokes run without a break; accents and gaps shape the tune [snippet 5]. In a jig the second main accent falls on the weak up stroke, and teachers spend their time on that.

**Galicia and Italy teach by the parts of the hand.** Galician players name the way of playing by the hand: fingertips and thumb with the accent on the first stroke (the new way), or knuckles and wrist with the accent on the second (the old way) [snippet 6]. In southern Italy the hand that *holds* the drum rocks it, and that motion makes the jingles sound [snippet 7]. A pattern without the strokes is only half the rhythm.

**The adufe is spoken.** "Low, low, high" for the round dance, "low, low, high, high" for the step [snippet 8].

**Txalaparta has roles, not a pattern.** One player keeps the balance with two even strokes. The other answers with two, one or none [snippet 10]. A tool for it is a small set of rules with chance, not a loop.

**Nordic dance is learned by foot and body.** The fiddler's foot marks the uneven beats, and the first stamp is the strongest [snippet 9].

**Early music has theory but few drum lines.** The six modes order long and short in threes. For the dances, Arbeau's book of 1589 gives full drum rhythms only for marching, the pavane and the basse danse [snippet 11]. Anything else played on a drum today is a modern choice. No percussion is written for the medieval saltarello, so I left it out.

**Powwow drummers show rather than name.** Musicians use the words for drum beats loosely and often tap to explain [snippet 12]. Three kinds are described: even, long-short, and even in turn with trembling beats. The singing does not land with the drum, on purpose.

**African American traditions teach by ear, on the job.** Second line drumming has no official pattern [snippet 13]. Players call the feel "in the crack". Gospel drummers follow preacher, organ and dancers.

**Jazz teaches limbs.** Ride, then hi-hat on 2 and 4, then a bass drum that is "felt rather than heard" [snippet 14]. With brushes the right hand taps the ride pattern while the left stirs.

---

## 4. What a grid cannot hold

| Rhythm | What gets lost | Numbers |
|---|---|---|
| Telespringar | unequal beats | 38 : 34 : 28 % of the bar [snippet 9]; steps 4 and 8 of 12 move by +0.56 and +0.64 [calc] |
| Viennese waltz | early second beat | beat lengths 1 : 1.37 : 1.28 on average in the uneven group of recordings [snippet 15]; steps move by -0.71 and -0.21 [calc] |
| Half-time shuffle | the third triplet is early | 0.642 of the beat instead of 0.667; ratio 1.79 [read 3] |
| Jazz swing | the ratio is a choice | 1.57 to 2.11 for one pianist between 130 and 190 [read 4]; 1.0 to 2.0 in five drum performances [measured] |
| New Orleans funk | late inner sixteenths | +0.12 to +0.21 of a step in eight of eight performances [measured] |
| Second line | the same, but not always | +0.11 at 94, +0.07 at 99, none at 124 [measured] |
| Gospel shout | soft strokes late, foot early | snare +0.10 to +0.18, foot about -0.15 [measured, one performance] |
| Laid-back soul | the back beat waits | 17.4 ms on average at 96 [snippet 16], which is 0.11 of a sixteenth [calc] |
| Go-go | swung sixteenths | described as triplets, which is +0.33 [snippet 17]; another teacher hears straight |

More losses that no number shows:

- **Rolls and buzzes.** Three Camps, second line and pipe bands live on them. One letter in a line stands for many bounces.
- **Loudness.** Ghost notes in funk lie near 55 against back beats near 112 on the scale to 127 [measured]. Without that distance the pattern is wrong even if every step is right.
- **Rubato over a fixed cycle.** Soleá breathes; oberek does not, because it is too fast [snippet 18].
- **Two metres at once.** Tanguillos, jota and fandango run a two against a three. One line shows only one of them.
- **Call and answer.** Hambone, gospel and go-go react to a voice. A loop cannot.

A fact worth keeping for our own "feel" control: in one study listeners rated performances with a steady, even swing ratio slightly *higher* than the originals with their natural deviations [read 4]. Random deviation is not what makes music swing.

---

## 5. Disputes

1. **Bulerías accents.** 12, 3, 6, 8, 10 in many lessons; 3, 7, 8, 10, 12 in the study I read and in one teaching sheet. Both are in use. The file has both.
2. **Guajira.** One source writes 1, 4, 7, 9, 11, others 12, 3, 6, 8, 10. This is the same sound with another first number.
3. **Zortziko.** Usually written in five-eight with dotted notes. Basque writers hold that this notation is modern.
4. **Jota.** Three-four, three-eight or six-eight.
5. **Viennese waltz.** The early second beat is real but not a rule. The same researcher gives the pattern a chance of 39 % in the most famous Viennese orchestra and 18 % elsewhere [snippet 15].
6. **Hambo.** All agree on a heavy first beat. Whether the second or the third comes next is told both ways. It is only mentioned in the polska entry.
7. **D-beat.** Written with the snare after every beat, or on 2 and 4. It is the same pattern at half speed [calc].
8. **Slow blues.** One site puts the bass drum on 2 and 4, against all others.
9. **Three Camps.** Versions differ, and the tale of three army camps has no evidence [snippet 19].
10. **Go-go hi-hat.** Swung in one lesson, straight in another.

---

## 6. Care

- **Powwow.** The drum has keepers. People outside the drum group do not touch or play it. Songs belong to people, families and nations. Honour beats honour the Creator, the dancers and the drum [snippet 12]. The file explains them in words and gives no pattern for them.
- **Tammurriata** belongs to the feasts of the Madonnas in Campania. The file has only the main beats.
- **Gospel shout** is worship. Name it as such.
- **Ring shout** is left out. It is sacred, and the clapping pattern was not confirmed.
- **Hambone** was born under slavery. **Second line** can be a funeral. **Pizzica** has an older healing form that concerned real suffering.
- **Names.** Some usual names are the names of living or late musicians or of record companies. The file uses a plain name first and keeps the usual one under `other_names`. Do not show brand names in the interface.

---

## 7. What this suggests for our rhythm tools [estimate]

1. **Uneven beats** as a setting of the grid: a short list of shares such as 38 : 34 : 28.
2. **Rotate** and **"count starts at"** as two separate controls. The first moves sound, the second moves only the numbers.
3. **Loud and soft lanes** for one instrument, as with palmas.
4. **Stroke names** from the data shown on the pads, for example fingers, thumb, wrist.
5. **Timing per part**, with the source shown and a control from none to full.
6. **A rule mode** for txalaparta: the second player chooses two, one or none.
7. **The `care` text next to the pattern**, not hidden in a manual.

---

## 8. Sources, ranked

**A. Read in full or measured**

1. J. M. Díaz-Báñez, Mathematics and Flamenco, University of Seville. https://arxiv.org/abs/2209.13538. Best source here for the flamenco accents. A second paper of the group confirms it: https://arxiv.org/abs/2209.10970
2. Flamenco page of an open theory site, based on two guitar methods. https://chromatone.center/theory/rhythm/system/flamenco/ (text read from its public repository, MIT licence)
3. Timing and Dynamics of the Rosanna Shuffle. https://arxiv.org/abs/2411.06892
4. Does it Swing? https://arxiv.org/abs/1904.03442
5. Groove MIDI data set, CC BY 4.0. https://magenta.tensorflow.org/datasets/groove. Drummers on an electronic kit. Styles are uneven: 5298 rock bars, but only 94 of blues and 70 in the one gospel performance I used for timing. If the measured averages ship, name the data set and its licence.

**B. Snippets from universities, museums, public bodies and practitioners**

- 3\. University of Granada, https://www.ugr.es/~berlanga/captulo_4_el_comps_y_la_sonoridad_flamenca.html
- 4\. https://en.wikipedia.org/wiki/Siguiriyas and https://cuevaflamencalacomino.com/es/compas-flamenco/
- 5\. Online Academy of Irish Music, https://oaim.ie/bodhran/bodhran-basics/
- 6\. Council of Galician Culture, https://consellodacultura.gal/asg/instrumentos/os-membranofonos/pandeireta/
- 7\. Archivio Antropologico Mediterraneo, https://www.archivioantropologicomediterraneo.it/riviste/estratti_17-2/estratti_17-2_08.pdf
- 8\. Roots of Rhythm, https://rootsofrhythm.net/wp-content/uploads/2022/07/01RoR-Adufe.pdf
- 9\. Haugen, University of Oslo, https://bjmh.gold.ac.uk/index.php/sysmus14/article/view/233 and https://duo.uio.no/bitstream/handle/10852/52905/PhD-Haugen-DUO.pdf
- 10\. Basque folk music centre, https://herrimusika.org/en/encyclopedia/txalaparta/er-10/
- 11\. J. Montagu, https://www.jeremymontagu.co.uk/drumrhythms.pdf
- 12\. A. Hoefnagels, MUSICultures 31, https://journals.lib.unb.ca/index.php/MC/article/view/21605, and ICT News, https://ictnews.org/archive/the-true-language-of-a-pow-wow-drum/
- 13\. Ethnomusicology Review 18, https://ethnomusicologyreview.ucla.edu/journal/volume/18/piece/699
- 14\. Brigham Young University percussion, https://percussion.byu.edu/jazz-style and https://percussion.byu.edu/brushes
- 15\. Musicologica Austriaca 2022, https://musau.org/parts/neue-article-page/view/135
- 16\. https://tnp.mtsnys.org/assets/articles/carter-von-appen/carter-von-appen.pdf
- 17\. Drumeo, https://www.drumeo.com/beat/5-drumming-styles-youve-probably-never-heard/; the other view at Drummer Cafe, https://drummercafe.com/education/lessons/chuck-brown-and-the-soul-searchers-bustin-loose.html
- 18\. Polish Music Center, https://polishmusic.usc.edu/research/dances/oberek/
- 19\. https://bloomdrums.com/reveille-beatings/ and https://drumminaround.com/resources/rudimental-solos/three-camps/

The snippet numbers in this text (3 to 19) point to list B, the read numbers (1 to 4) to list A.

**C. Weak, used only beside something better:** encyclopedias written by users, general music blogs, shop and metronome sites. For eight facts the search named the site or magazine but not the exact page; the file says so in `gives`.

**A licence warning for all teams.** The licence of the tune collection behind the largest Irish session site (`adactio/TheSession-data`) forbids processing with language models. I deleted my copy unread and use nothing from it. Large folk tune sets and drum notation programs with a GPL or unclear licence were not opened.

---

## 9. Checks done [measured]

A small script tested the finished file. Result: 60 entries, 182 lines, no errors.

- It is valid JSON; all identifiers are unique; every object has the same fields in the same order.
- Every line is as long as its grid or a whole multiple; accents fall only on strokes; every stroke letter is explained.
- Groups add up to the beats; tempos rise from low to high; certainty uses only the four allowed values.
- Every source is used in the notes or the timing list, and no unknown source is named.

A second script compared the main lines with the counts in the sources: flamenco accents, go-go, D-beat, clave, note lengths of zortziko, polonez, mazur, jota, pavane and the modes. It also turned the shifts back into the published ratios. All agree.

Two of my own errors were found on the way. The jazz swing shift was first an average that hid very different performances. The bass drum of the second line was first credited to the wrong article. Both are corrected. **No sound was made or judged in these checks.**

---

## 10. What is missing

1. **Exact lines I could not confirm, so they are not in the file:** contra claps in bulerías, castanets in sevillanas, cajón parts, the damped strum of the rumba, Basque pandero, tamboril, the tammorra strokes, pipe-band snare scores, Portuguese vira and bombos, the zydeco bass drum, go-go congas and cowbell, the ring shout clap.
2. **Whole forms only mentioned or left out:** farruca, Irish slide, hambo, halling and gangar, springar from Valdres, krakowiak, schottische, Breton dances, saltarello, basse danse, Basel drumming, rockabilly, jazz waltz, country two-step.
3. **Tempos**, for most entries.
4. **Measured timing** for flamenco, Irish and Polish playing. A public set for Swedish polska exists (https://data.4tu.nl/datasets/b722ff25-578a-4c9a-9082-b55e69a023b4), but the host was refused here.
5. **Ears.** Next steps: compare with the owner's own collection, then ask at least one player for flamenco, Irish, New Orleans and go-go. For powwow, ask a drum group before anything else.
