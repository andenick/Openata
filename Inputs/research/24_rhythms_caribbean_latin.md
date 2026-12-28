# 24. Rhythms of the Caribbean, Central and South America

Data file: `Technical/data/rhythms/americas_south.json`. It holds 57 rhythms with 145 parts and 13 variations [measured].

**Marks.** [read] I opened the source. [snippet] I saw only a search summary. [memory] not checked. [measured] computed by my script on the data. [estimate] my own number.

**Read this first.** Almost every site was closed to us. I could open five papers. The other 102 sources are search summaries [measured]. So this file is a careful first draft. It is not a finished library. A drummer from each place should hear it before it ships.

---

## 1. Conclusions

1. **Nineteen rhythms have two independent sources for their main line.** The other 38 rest on one source, on a description, or on a dispute. Section 2 lists them all.
2. **Do not ship every entry with the same trust.** Show the `certainty` word in the tool. Offer the 19 first. Keep the 13 "reconstructed" ones behind a mark until someone has listened.
3. **Three or four short cells explain much of the region.** They are tresillo, cinquillo, habanera and long-short-short. What makes a style is who plays the cell, where the low drum falls, the tempo and the feel. A tool should store these things apart.
4. **A guide line is a promise between players.** Clave, the samba line and the 12-pulse bell tell all other parts where they are. A tool needs one shared guide line per song, and a way to turn a part to fit it. It must never turn a part without being asked.
5. **The lead drum is the music, and a grid can not store it.** Quinto, primo, alegre, repique, repeater and manman answer a dancer or a singer. I left them out and said so. A tool should leave room for a player there.
6. **The feel is the second half of the data, and I have no numbers for it.** Samba, candombe and rumba are measured as uneven. No source gave a table by step. All `timing` lists are empty on purpose.
7. **Haiti, Peru and the French Antilles are the big holes.** Also candomblé drums, maracatu nação, Venezuelan coast drums, tassa and porro. The owner's own sources may close part of this.

---

## 2. What is in the file

| Trust | Number | Rhythms |
|---|---|---|
| Two independent sources agree on the main line | 19 | son clave, rumba clave, tresillo, cinquillo, habanera, bembé bell, zouk, one drop, steppers, dembow, samba batucada, baião, cumbia (traditional), cumbia (dance band), joropo corrío, joropo derecho, huayno, milonga, chamamé |
| One source | 17 | clave in twelve pulses, son montuno section, danzón, cha-cha-chá, columbia, bachata, salve canto de vela, biguine and bèlè, paranda, ska, bossa nova, xote, capoeira Angola, São Bento Grande, Cavalaria, tango, candombe |
| Reconstructed from a description | 13 | changüí, conga de comparsa, songo, bomba sicá, plena, merengue (Dominican), calypso, soca, samba-reggae, maracatu de baque solto, gaita zuliana, cueca, Mexican sones |
| Disputed | 8 | guaguancó, nyabinghi, rockers, teleco-teco, ijexá, bambuco, merengue venezolano, chacarera |

**How strict I was.** Two pages of one encyclopedia count as one source. This moved danzón, biguine, capoeira and the conga part of son montuno down.

**The label speaks for the main line only.** Each entry says in `notes`, under "Evidence by part", where each line comes from. Counting variations, 109 lines cite a source, 18 mix a source with memory, 28 are memory only, and 3 are plain beat markers [measured]. Some of the 109 are my reading of words, and the note says so.

**Tempo.** Nearly all tempo values are [estimate]. The exceptions are maracatu de baque solto [read 5], chacarera and candombe [snippet].

### Conventions

- One `grid` is one cycle. Duple cycles have 16 or 8 steps. Triple cycles have 12 or 6. Venezuelan merengue has 5.
- `beat_is` is the number of steps in one beat. `tempo` counts these beats in a minute.
- Cuban two-bar patterns are written in 16 steps, so one step is an eighth note of the usual score. The beat is then a half note. A salsa at 184 quarters is 92 here.
- The role `rim` also holds claves, cáscara, palito, tibwa and madera. All are dry wood sounds.
- The role `frame` with "for orientation" marks steps or beats. It is not an instrument of the ensemble. Mute it by default.
- Long and short scrapes have their own letters, `L` and `s`.

---

## 3. What I found, by place

### 3.1 Cuba

- **Clave.** Son clave is `x..x..x...x.x...`. Rumba clave is `x..x...x..x.x...` [read 2 for the first, snippet for both]. The third stroke is one step later in rumba.
- **Cáscara and palito.** I use `x.xx.x.xx.x.xx.x` for the 3-2 order. The line is [memory]. Two checks support it. One source says that the rumba stick part holds all strokes of the clave [snippet]. Our line does, for the rumba clave [measured]. Another says that the timbale patterns come from this part [snippet].
- **A useful trap.** The cáscara does not hold the third stroke of the son clave [measured]. Bands still use it over son clave. So "holds the clave" is not a rule for a checker.
- **Danzón.** The baqueteo is a cinquillo plus four even strokes. It holds every stroke of the son clave [snippet, confirmed by script].
- **Conga.** Eight strokes: heel, tip, slap, tip, heel, tip, open, open [snippet]. The two open tones make the push into the next bar.
- **Guaguancó.** The low drum opens on the fourth beat of each bar [snippet]. The middle drum answers with two tones on the two-side. Players disagree about the place.
- **Changüí** has no clave. The scraper is on the beat and the tres is off it [snippet].
- **Songo and timba.** Songo is a way of playing the drum set, not one pattern. Timba uses the same parts and changes them by section. I did not write a timba entry.

### 3.2 Puerto Rico and the Dominican Republic

- **Bomba** is a family: sicá, yubá, holandé, cuembé, seis corrido and more. The high drum follows the dancer [snippet]. For sicá I found the grouping 3-3-2, not the strokes.
- **Plena.** One newspaper gives the middle drum as spoken syllables, "tun-tun-pa" [snippet]. This is how the tradition teaches. The steps are my reading.
- **Merengue.** The tambora has slaps, rim strokes and open tones, with a run in the second part [snippet]. The order of the strokes in my line needs an ear.
- **Bachata** is well described in one lesson [snippet]: all eighths, accents on one, three and four, deep tone on four.
- **Salve.** One paper names a five-stroke bell from a song for the Virgin [read 1].

### 3.3 French Antilles, Haiti, Garifuna

- The **tibwa** is a two-stick timeline of cinquillo and tresillo [snippet]. In zouk it became 3+3+2 rim shots [snippet].
- **Haiti.** I found names, roles and settings. I found no line that I trust. So Haiti appears only under cinquillo, from memory.
- **Gwoka** has seven rhythms by the usual count: léwoz, kaladja, toumblak, padjanbèl, woulé, graj, menndé. The boula repeats and the makè speaks [snippet]. No strokes were found.
- **Paranda.** One page spells the low drum in words: quarter and eighth in the centre, eighth on the rim [snippet].

### 3.4 Jamaica and Trinidad

- The three reggae beats differ by the bass drum. One drop: only on three. Rockers: on one and three. Steppers: on all four [snippet]. One page calls steppers "rockers".
- **Dembow** is the best supported modern beat: four beats plus 3+3+2 [read 3, snippet].
- **Soca** has the same skeleton as dembow in my data. That is fair for a skeleton. It also shows that a pattern alone does not make a style.
- **Tassa** has clear drum roles and hand names, such as wedding hand and dingolay [snippet]. No lines were found.

### 3.5 Brazil

- **Samba.** Recordings show the strongest low accent on beat two of a 2/4 bar [read 4]. The first surdo plays there. The second answers on beat one [snippet].
- **The samba line.** All forms I found are turns of one cycle, with or without two small extra strokes [measured]:

| Form | Line | Source |
|---|---|---|
| Seven strokes, "the actual samba rhythm" | `x.x..x.x.x..x.x.` | [read 1] |
| Paradigm of Estácio, 2+2+3+2+2+2+3 | `x.x.x..x.x.x.x..` | [snippet] |
| Nine strokes, a samba bell | `x.x.xx.x.x.x.xx.` | [read 1] |

- **Bossa nova.** `x..x..x...x..x..` is the usual line. Another start is documented too [read 1]. The word "bossa clave" is a teaching word.
- **Baião.** Closed stroke on the beat, open stroke just before beat two [snippet, two sources].
- **Ijexá.** A study says that ijexá and cabula share one row of strokes and rests [snippet]. My start point is from memory. The high and low bells are missing. This entry is not ready.
- **Maracatu de baque solto.** Marcha runs near 165 and samba near 180 beats a minute. Bell and friction drum hold the beat. Snare, shaker and small drum play about nine strokes a second [read 5].
- **Capoeira.** The toques are written as buzz, low and high. Cavalaria copies a horse [snippet].

### 3.6 Colombia, Venezuela and the Andes

- **Cumbia.** The cell is long, short, short [read 1]. The llamador calls on the off-beat [snippet]. In the band version the slap and open tone of the conga fall on the same two places [measured].
- **Joropo.** Por corrío puts the bass on one and three. Por derecho puts it on two and three [snippet, two theses].
- **Merengue venezolano** has five strums. The first and fifth go down [snippet].
- **Huayno** has long, short, short on every beat [snippet, two sources]. It is the same cell as cumbia with another weight, sound and step.

### 3.7 The south and Mexico

- **Chacarera, cueca, chamamé, joropo, bambuco and the Mexican sones** all live between 3/4 and 6/8. They differ in which drum or hand holds which side.
- **Milonga** puts 3+3+2 in the thumb. **Tango** has no drummer. Marcato, habanera base and 3-3-2 are ways to mark the time.
- **Candombe.** Recordings show strong low accents at steps 4, 9 and 13 of 16, and none on beat two [read 4]. A normal beat finder fails on it. The same paper shows a beat score of only 16 % for a model trained on Western music, and 99 % after training on candombe [read 4].

---

## 4. How the traditions count and teach

- **By voice.** Tun-tun-pa in plena, chu-chucu-chu for the cumbia scraper, boom-ch-boom-chick for dembow, teleco-teco for samba [snippet]. A tool could show such syllables next to the pads. Ask first which ones a community uses.
- **By relation, not by number.** A player learns "my open tone falls after your slap". The son montuno entry is one groove in eight layers. Practice tools should let a user mute one layer and play it.
- **By role.** Almost every ensemble has the same three jobs: a low or middle drum that repeats, a timeline of wood or metal, and a lead that speaks. The names differ, and so does the size. In Cuba and in candomblé the lead is often the lowest drum. In bomba, rumba and nyabinghi it is the highest [snippet, partly memory].
- **By dance.** Bomba, columbia and rumba judge a drummer by how he follows a body. Zapateado in Mexico and Peru is itself percussion [snippet].
- **By 3-2 and 2-3.** Salsa players name the order of the halves. Older Cuban players often do not use these words [memory].
- **By toque.** In capoeira and candomblé the rhythm is a message with a name. It tells people what to do.
- **By onomatopoeia and body in samba schools.** The caixa accents of a school are its signature [snippet, partly memory]. I did not write "the" samba snare for this reason.

---

## 5. What a grid can not hold

| Thing | Evidence | What a tool can do |
|---|---|---|
| Uneven sixteenths in samba | Third and fourth sixteenth up to about 30 ms early in one study. Others report medium-medium-medium-long. Uneven at 69, 100 and 133 beats a minute. Differences between neighbours were 8 to 54 ms [snippet] | One feel shape per beat with an amount knob. No default values until we have a table |
| Candombe small drum | The chico squeezes its strokes. The repique leans to triple [snippet] | Feel per part, not per song |
| Rumba clave | Strokes three and four sit between duple and triple [snippet] | A slider from 12 to 16 pulses, as in report 29 |
| 3/4 and 6/8 together | Chacarera, chamamé, cueca, joropo, bambuco, sones [snippet] | Two accent layers over six steps. Let the user choose which one the click follows |
| Five that is not five | Merengue venezolano [snippet] | Allow uneven beats, 3+2 with a stretch |
| Changing bar length | Huayno adds bars of one or three beats [snippet] | Bars of free length in a chain |
| Rising tempo | Candombe often gets faster [read 4] | Tempo curve, not only one number |
| Timing that depends on the reference | Maracatu de baque solto [snippet] | Say which part is the clock |
| Tone | Open, slap, edge, damped, buzz | Stroke letters. One pad per stroke, or pressure for the change |
| Lead drums | Every ensemble here | Leave a free lane for the player |

**From 12 to 16.** The triple son clave is `x.x.x..x.x..`. If you multiply each place by 16/12 and round up, you get exactly the son clave [measured]. Rounding to the nearest step does not work.

---

## 6. Disputes that a tool should show

1. **Teleco-teco:** where does the cycle start? Three forms are above. One more web page gives ten strokes that do not fit the cycle [snippet]. I left it out.
2. **Guaguancó:** the middle drum in Havana, in Matanzas and on old records.
3. **Nyabinghi:** funde on one and three, or on two and four.
4. **Rockers and steppers:** the names cross.
5. **Bambuco:** 6/8 or 3/4. This quarrel is old and also political.
6. **Merengue venezolano:** 5/8, 6/8 or 2/4.
7. **Joropo:** which golpe is called 6/8.
8. **Bembé drums:** which of caja, mula and cachimbo is lowest.
9. **Ijexá:** the first stroke of the bell line.
10. **Chacarera:** two lesson pages give two basic patterns.
11. **Milonga campera:** one page puts the bass on eighths one, three and seven [snippet]. That does not add up to 3+3+2. I used one, four and seven.
12. **Cumbia:** llamador on two and four, or on the off-beat. This is only a different way to count.

---

## 7. Care and respect

- **Marked sacred:** bembé bell, salve, nyabinghi, ijexá. Each has a `care` text. Show it in the tool.
- **Left out on purpose:** abakuá signs and chants, batá drum patterns for the orichas, Vodou service rhythms, candomblé calls for single orixás, and Garifuna dügü. Some are taught in public. I had no safe source and no advice from the community.
- **Names.** Do not name presets after orichas, orixás, lwa or saints. Name the place and the instrument.
- **Credit.** Put the place in the name line: "Rumba guaguancó, Havana and Matanzas".
- **Living groups.** Blocos afro, llamadas, comparsas and samba schools are communities, not styles from a box.
- **Lyrics.** The song that named dembow attacks gay people [memory]. Use the beat and leave the words.
- **UNESCO statements** in the `care` texts are [memory]. Check them before they ship.

---

## 8. What this means for our tools

These are proposals. Nothing was tried in Live, Max or on a Push.

1. **Guide line lane.** One lane holds clave, bell or samba line. Other lanes show "fits", "against" or "unclear". Report 29 has the counting rule. Do not use "holds all strokes" as the test. The cáscara fails it.
2. **Layers with roles.** Load an entry, get one lane per part, and map roles to any Drum Rack, including Ableton's own sounds. Stroke letters choose the pad.
3. **Mute one and play it.** This is how people learn these grooves.
4. **Two metres at once.** Six steps with a 3/4 and a 6/8 accent layer would cover at least seven rhythms here.
5. **Trust shown as a word.** Take `certainty` and `care` straight from the file.
6. **Cells as building blocks.** Tresillo, cinquillo, habanera and long-short-short, each on any role.
7. **Free lane for the lead drum.** Pressure and slide on the pads fit slap, open and muffled strokes well [estimate].

---

## 9. Missing, and where to look

| Missing | Known so far | Best next step |
|---|---|---|
| Haiti: yanvalou, petwo, kongo, ibo, nago, rara kata, kompa | Drum names, roles, kase breaks [snippet] | A Haitian teacher. University of Hawaii thesis on Vodou drumming |
| Peru: festejo, landó, marinera, vals | Landó has a two-bar cajón figure close to an African bell, in 12/8 or 6/4. One player holds a base. A festejo lesson adds up to ten eighths, not twelve, so I dropped it [snippet] | University of Wisconsin thesis on Afro-Peruvian jazz. Texts by the drummer Hugo Alcázar |
| Candomblé: cabula, congo de ouro, barravento, ilú, vassi, alujá | A UNIRIO teaching book covers these claves [snippet] | That book, and advice from a house |
| Ijexá bell tones | Theses for two and four bells exist [snippet] | UFU thesis, USP article |
| Maracatu nação | Drums marcante, meião, repique. Baques marcação, arrasto, martelo, malê, trovão, parada [snippet] | UFMG article with figures, USP thesis |
| Frevo, coco, ciranda, carimbó, partido alto, samba de roda | Frevo: a syncopated snare figure ends in a roll [snippet] | Louisville thesis for frevo |
| Funk carioca | Three bases: Volt Mix in the 1990s, Tamborzão in the 2000s, Beatbox from 2010. Speed rose from 130 to 150 [snippet]. Layouts conflict | Journal article of 2014 in Redalyc |
| Gwoka, grand bèlè | Names and roles | Teaching pages of the gwoka schools |
| Bomba yubá, holandé, cuembé | Metre and speed | Bomba schools in Santurce and Loíza |
| Tassa, chutney | Drum and hand names | A dissertation on chutney music |
| Mozambique, timba, pilón | Mozambique: Havana 1963 on rumba clave. The New York version fixes only the bell [snippet] | Percussion methods |
| Venezuelan coast: culo'e puya, quitiplás, sangueo | Drum names [snippet] | Caracas teaching groups |
| Colombia: porro, mapalé, bullerengue, currulao, vallenato, pasillo | Currulao: golpeador strong, arrullador soft, guasá steady, 6/8 against 3/4 [snippet] | Theses of UIS and El Bosque, with pattern tables |
| Ecuador and Bolivia: sanjuanito, albazo, bomba del Chota, tinku, caporal | Bomba del Chota has a strong accent on the fifth eighth [snippet] | Theses of Cuenca and USFQ |
| Argentina: zamba, malambo, chaya | Tempo ranges [snippet] | Bombo teachers |
| Mexico: named strums, banda, danzón mexicano | Only the mix of metres | Son jarocho workshops |

**The owner's own collection** will come later and should be checked against this list first.

**One open lead needs the owner's decision.** A public repository with Latin rhythm data under the MIT licence, `MrWayne7/ritmos-latinos`, came up in a search. My request to attach it to the session was refused by the permission system. I did not open it in any other way. The owner can decide to add it.

---

## 10. Sources, ranked

**A. Opened and read [read]**

1. Demaine and others, The Distance Geometry of Music, 2007. https://arxiv.org/abs/0705.4085 . A mathematics paper. It lists many timelines from drum books. Good for exact lines, but second hand.
2. Weede, Polymetric Rhythmic Feel for a Cognitive Drum Computer, 2016. https://arxiv.org/abs/1606.06197 . Exact son clave.
3. Towards a computational definition of the tresillo rhythm, 2021. https://arxiv.org/abs/2109.10256 . Tresillo and reggaeton in notation.
4. Maia, Rocamora, Biscainho and Fuentes, Adapting Meter Tracking Models to Latin American Music, 2022. https://arxiv.org/abs/2304.07186 . From universities in Brazil and Uruguay. Measured accents of samba and candombe.
5. Towards Human-in-the-Loop Onset Detection: Maracatu, 2025. https://arxiv.org/abs/2507.04858 . Tempo and density of maracatu de baque solto.

**B. Universities of the region, seen as summaries [snippet].** UNIRIO, UFBA, USP, UFU, Unespar, Universidad de la República, UCV, UNELLEZ, Universidad del Valle, UNAC, El Bosque, UDLAP. These are the best sources to open next.

**C. Practitioners and teachers [snippet].** Alex Pertout's lessons, the conga players' forum, tango musicians' pages, cuatro and charango schools, Bombómetro, Movimiento Afrolatino, Modern Drummer. Good for how it is played. They disagree with each other, which is useful.

**D. Encyclopedia pages [snippet].** Broad and often right on strokes. Many pages copy each other. Eight entries rest on them alone: danzón, conga de comparsa, paranda, ska, soca and the three capoeira toques.

**E. Lesson and shop articles [snippet].** Used for bongo, bachata, rumba clave and one drop. Weakest for names and history.

Each entry in the data file lists its own sources with what they confirm.

---

## 11. Method and limits

- **Refused hosts.** Direct access failed for the encyclopedia, candombe.com, alexpertout.com, archives.ismir.net and others. I did not retry or work around this. The Scholar Gateway search was denied too.
- **Search limit.** The shared search budget ran out during the last round. Four planned searches were not done: bomba strokes, Haitian bells, son jarocho steps and the landó figure.
- **Rights.** Only facts were taken. No recordings, MIDI files, pictures of notation or code were used.
- **Check.** A script tested the file: valid JSON, same keys everywhere, unique ids, allowed roles and trust words, line and accent length, every stroke letter explained, no accent on a rest, every source named in the notes. It found no faults [measured]. It can not test whether a line is right.
- **Pattern tests** [measured]: palito holds the rumba clave; danzón holds the son clave; the seven-stroke samba lines are turns of each other; the ijexá line is a turn of the nine-stroke bell.
- **Assumptions.** The scope word "Caribbean" includes the French Antilles and the Garifuna coast. Suriname is outside, but [read 1] gives a Kromanti line, which is ritual music of the Maroons [memory].
- **Not heard.** I compared no line with a recording.
