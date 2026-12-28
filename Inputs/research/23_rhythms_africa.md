# Rhythms of Africa south of the Sahara

Written 2026-12-28. This file belongs to `Technical/data/rhythms/africa.json`. That file holds 46 rhythms. This text says what we found, how sure we are, and what is missing.

Nobody here has Live, Max or a Push. Nothing in this file says that something works there.

## 0. How to read this

| Mark | Meaning |
|---|---|
| [measured] | Calculated by us with a small script for this file, or measured by the author named |
| [read] | Read in the paper itself |
| [snippet] | Seen only as a summary of a search result, not in the full source |
| [memory] | Known from general knowledge, not looked up |
| [estimate] | Our own judgement |

**Notation.** `x` is a stroke and `.` is a rest. Steps count from 0. "Gaps" are the distances from one stroke to the next: `x..x..x.` has the gaps 3 3 2. A "turn" is the same circle of gaps begun on another stroke.

**Important limit.** We could open papers on one archive only, and three of them were useful. All web pages of schools, journals and museums were closed to us by the network, so everything from them is [snippet]. A person who knows these traditions should look over the file before it ships.

## 1. Conclusions first

1. **The bells are solid, the drums are thin.** The bell and clap lines come from a paper we read, and we recalculated every turn. Full drum parts are rare in what we could open. 18 of the 46 entries have two or more parts. Only seven entries have two independent sources.
2. **Afrobeat, taarab, Hausa, Kete, Takai and the Ethiopian drums have no entry.** We found no strokes for them that we could stand behind. We left them out instead of guessing. Afrobeat is the most painful gap for users.
3. **A pattern is not finished without its start.** Many peoples use the same circle of strokes, but begin it elsewhere. The same seven strokes are Ewe, Yoruba or Ashanti, depending on the turn. A tool must store the start and must let the user turn the line.
4. **The cycle has no fixed downbeat for everyone.** Bell, lead drum, song and dancers can each feel another start. A tool should let each part have its own start in one shared cycle.
5. **In Mande drumming the uneven pulse is the rhythm.** Measured shifts reach a third of a step. They repeat every beat or every two beats. Random "humanize" timing is the wrong tool for this.
6. **Ghanaian bells are reported as close to even.** So one "African swing" setting would be wrong. Feel belongs to the single rhythm.
7. **The lead drum speaks.** Dùndún, sabar and Ewe lead drums play words and answers. A loop cannot stand for them. We leave lead parts out and say so.
8. **Some music is not ours to put in a menu.** We left out the thunder deity dances of the Ewe, the Domba school of the Venda and other initiation music. Two entries are marked as sacred, and many have a care note.

## 2. What is in the file

"Turns" counts the variations of each entry. For bell lines these are the other starting points.

| Id | People or place | Main parts | Turns or variations | Certainty |
|---|---|---|---|---|
| standard-pattern-12 | Ewe and many neighbours in West and Central Africa | bell `x.x.xx.x.x.x` | 6 | two agree |
| standard-pattern-16 | Yoruba in Benin and others in West Africa | bell `x..x..xx..x.x..x` | 6 | one source |
| yoruba-bell-12 | Yoruba | bell `x.x.xx.x.xx.` | 0 | one source |
| five-stroke-12 | Many peoples from West to Southern Africa | bell `x.x..x.x.x..` | 4 | one source |
| fume-fume | Ga, Accra | bell `x.x.x..x.x..` | 0 | disputed |
| nigerian-bell-16 | Yoruba and Igbo | bell `x..x...x..x.x...` | 4 | one source |
| three-three-two | Ewe, Akan, Aka and many others | bell `x..x..x.` | 4 | two agree |
| five-in-eight | Many peoples in West Africa | bell `x.xx.xx.` | 4 | one source |
| shiko | Yoruba and others | bell `x...x.x...x.x...` | 4 | one source |
| soukous | Kinshasa and Brazzaville | rim `x..x..x...xx....`; low `x...x...x...x...` | 4 | reconstructed |
| nine-in-sixteen | Chokwe and Luvale area, Luba, Ngbaka-Maibo | bell `x.x.x.xx.x.x.xx.` | 8 | one source |
| aka-24-eleven | Aka | clap `x.x.x.x.x.x..x.x.x.x.x..` | 10 | one source |
| bobangi-24 | Aka, with a Bobangi name | clap `x.x.x.xx.x.x.x.x.xx.x.x.` | 12 | one source |
| clap-16-ghana | Ghana, people not named in the source | clap `x.x.x.x..x.x.x..` | 6 | one source |
| nine-pulse-cycles | Venda; south-western Congo | middle `x.x.x.xx.` | 1 | one source |
| five-pulse-2-3 | Rwanda, Central Africa, Namibia | clap `x.x..` | 1 | two agree |
| cross-rhythm-12 | Taught in Ewe, Yoruba, Beti and other schools | low `x..x..x..x..`; clap `x.x.x.x.x.x.`; high `x...x...x...` | 0 | two agree |
| agbadza | Ewe | bell `x.x.xx.x.x.x`; shaker `x.xoxxoxoxox`; high `.xx.xx.xx.xx` | 1 | two agree |
| gahu | Ewe, with roots among Ogu (Egun) people | bell `x..x..x...x...x.`; shaker `x..xx.x.x.x.x.x.`; high `..xx..xx..xx..xx` | 6 | two agree |
| kpanlogo | Ga, Accra | bell `x..x..x...x.x...` | 4 | one source |
| highlife | Akan and Ga towns, later all of southern Nigeria | bell `......x...x...x.` | 3 | one source |
| adowa | Akan (Ashanti) | bell `x.x.x..x.xx.` | 2 | disputed |
| ikorodo | Igbo, Nsukka area | shaker `x.x.x..x.x..` | 0 | one source |
| manjanin | Bamana and Maninka, Bamako | low `x.x..x..x.x.`; middle `x.xx.xx.xx.x` | 0 | reconstructed |
| mendiani | Malinke | bell `x.xx.xx.xx.x`; low `x.....x.....` | 0 | one source |
| makru | Susu | bell `x.x.x.x.`; low `x...x...` | 0 | one source |
| soli | Malinke | bell `x.x.x.x.xx.x` | 6 | one source |
| sorsonet | Baga | bell `xxx.x.x.x.x.` | 6 | one source |
| dundunbe | Malinke, Hamana | high `tsstsstsstss`; middle `x........x..` | 1 | one source |
| djaa | Malinke | high `tsstsstsstss` | 1 | one source |
| sunu | Bamana and Maninka of western Mali | high `s.tts..ss.tts...`; middle `o...o...m...o...`; low `o.......o.......` | 0 | one source |
| djole | Temne and coastal peoples | high `b.ttb.ss` | 0 | one source |
| djembe-accompaniments | Djembe schools of Guinea and Mali | high `s..ss.tt`; high `b..sb.tt` | 0 | one source |
| sabar-kaolack | Wolof sabar drummers | middle `ssgssgssgssg` | 0 | reconstructed |
| sabar-ceebu-jen | Wolof sabar drummers | middle `g.ssg.ss` | 0 | reconstructed |
| bikutsi | Beti | cymbal `xx.xx.xx.xx.`; low `x..x..x..x..`; high `x...x...x...` | 0 | one source |
| chakacha | Swahili women, coast of Kenya and Tanzania | high `x.x..x.x.x..` | 0 | one source |
| amadinda-interlock | Baganda | melody `x.x.x.x.x.x.`; melody `.x.x.x.x.x.x` | 0 | two agree |
| benga | Luo, Nyanza and Nairobi | cymbal `x..x.x..x.x.x.x.`; low `x...x...x...x...`; bass `x...x...x...x...` | 0 | reconstructed |
| mbira-hosho | Shona | shaker `xo.xo.xo.xo.` | 0 | reconstructed |
| mhande | Karanga (Shona) | middle `xx.xxxx.xxx.` | 0 | reconstructed |
| tshikona | Venda | middle `x..x..x..x..`; low `x......x....` | 0 | one source |
| amapiano | Townships of Gauteng | shaker `xxxxxxxxxxxxxxxx`; low `x...x...x...x...`; rim `...x..x...x...x.`; bass `x..x...x..x..x..`; cymbal `..x...x...x...x.` | 0 | one source |
| kuduro | Luanda | low `x...x...x...x...`; middle `....x.......x...`; cymbal `..xx..xx..xx..xx`; bass `x..x.x..x..x.x..` | 0 | one source |
| kizomba | Luanda | bass `x.......x.......`; middle `....x.......x...`; shaker `x.x.x.x.x.x.x.x.` | 0 | disputed |
| batuque | Santiago | low `x..x..`; high `x.x.x.` | 0 | reconstructed |

The line numbers of the evidence stand in the field `notes` of each entry, part by part. The number in square brackets there is the number of the source in the same entry.

## 3. Bell patterns and their turns

All turns that begin on a stroke are stored as variations. The table shows only the turns with a name. The names in this table are [read] unless marked, from *The Distance Geometry of Music*, which gives the first source for each.

| Circle | Turn, as gaps | Who plays it |
|---|---|---|
| 7 strokes in 12 | 2 2 1 2 2 2 1 | Ewe and many others, "standard pattern" |
| | 2 2 1 2 2 1 2 | Yoruba; Babenzele; Mende |
| | 2 1 2 2 1 2 2 | Mpre, Ashanti |
| | 1 2 2 1 2 2 2 | Described as a West African clapping line; bell in Cuba |
| | 2 1 2 2 2 1 2 | Bemba, after Toussaint; gaps [memory] |
| 7 in 12, second circle | 2 2 2 2 1 2 1 | Soli [snippet] |
| | 2 2 2 1 2 1 2 | Asaadua, Akan; name [snippet], gaps [memory] |
| 7 in 12, third circle | 1 1 2 2 2 2 2 | Sorsonet, Baga; name [snippet], gaps [memory] |
| 5 in 12 | 3 2 3 2 2 | Aka; clapping of Venda children |
| | 2 3 2 2 3 | "Columbia" bell in West Africa and Cuba; Chakacha drum line |
| | 3 2 2 3 2 | Bemba bell |
| | 2 2 3 2 3 | Fume Fume, Ghana; also the rattle of Igbo Ikorodo [snippet] |
| 3 in 8 | 3 3 2 | Ewe, Aka, Akan |
| | 2 3 3 | Nandom Bawaa, Dagarti, north-west Ghana |
| 5 in 8 | 2 1 2 1 2 | Common in West Africa |
| | 1 2 1 2 2 | Timini, Senegal; Adzogbo, Benin |
| 5 in 16 | 3 3 4 4 2 | Gahu, Ewe [snippet] |
| | 3 3 4 2 4 | Kpanlogo and highlife [snippet]; son clave in Cuba |
| | 3 4 3 2 4 | Yoruba and Igbo [snippet]; rumba clave in Cuba |
| | 4 2 4 2 4 | Shiko; gaps [memory], checked |
| | 3 3 4 1 5 | Soukous; gaps [memory], checked |
| 7 in 16 | 2 2 2 3 2 2 3 | Clapping line from Ghana |
| 9 in 16 | 2 1 2 2 2 1 2 2 2 | Central African Republic |
| | 1 2 2 2 1 2 2 2 2 | Luba, Congo |
| | 2 2 1 2 2 2 2 1 2 | West and Central Africa |
| | 2 2 2 1 2 2 2 1 2 | Ngbaka-Maibo; fits the "nine plus seven" of Angola [snippet] |
| 11 in 24 | 2 2 2 2 2 3 2 2 2 2 3 | Aka |
| 13 in 24 | 2 2 2 1 2 2 2 2 2 1 2 2 2 | Bobangi blade line of the Aka |
| 2 in 5 | 2 3 and 3 2 | Rwanda, Namibia, Central Africa |
| 5 in 9, 4 in 9 | 2 2 2 1 2 and 2 2 2 3 | Venda drum; lullaby from south-western Congo |

**Checks we made** [measured]

- Every named turn was calculated again from the base line and the stroke number in the paper. All 20 fit.
- Toussaint publishes one evenness number for each of six bell patterns [snippet]. We calculated it from our lines. All six fit: bossa nova 1.2, son 1.8, rumba 2.0, gahu 2.2, shiko 2.4, soukous 2.8. This supports the two lines that we knew only from memory. It does not prove them, because other lines can have the same number.
- With five long and two short gaps there are only three circles. The standard pattern and Soli take two of them. So the third must be the one that Toussaint sets apart for Sorsonet.
- The Aka line of 24 pulses and the line 3 2 3 2 2 can never be cut in two equal halves on a stroke. This was first described by Simha Arom.

**Twelve and sixteen.** Several twelve-pulse bells have a twin in sixteen: `x.x.xx.x.x.x` and `x..x..xx..x.x..x`, or `x.x..x.x.x..` and `x..x...x..x.x...` [snippet for the first pair, memory for the second]. Players can lie between the two. A slider between the twins would be a real musical control, not a gimmick [estimate].

## 4. How the traditions count and teach

| Tradition | How it is taught | Mark |
|---|---|---|
| Ewe | The bell comes first, then rattle, then drums. The rattle has syllables: *pa* down on the thigh, *ti* up against the palm. The part starts on the second bell stroke, not on the first. Four dance beats carry a constant three with two. | [snippet] |
| Anlo Ewe, after Pantaleoni | Players do not count a pulse. They fit their part to the bell and to the soft high sounds. | [snippet] |
| Akan | The bell of Adowa has to start off the beat. Scholars write the start in different places. One of them says that only Akan hearing can settle it. | [snippet] |
| Yoruba | Drums speak, because the language has tones. The talking drum set has *ìyáàlù*, *kẹríkẹrì*, *ìsáájú*, *ìkẹ́hìn* and *gudugudu*. The bell is spoken with syllables such as *kon* and *ko*. | [snippet], syllables [memory] |
| Wolof sabar | Phrases are learned with syllables: *gin*, *pin*, *pax* for the hand; *tan*, *tac*, *ce* for the stick; *rwan* and *drin* for both. There is no standard notation. | [snippet] |
| Mande djembe and dunun | Learned by ear. A rhythm is known by the *sangban* melody, not by the djembe line. The dunun phrase may lie across the start of the cycle. | [snippet] |
| Baganda amadinda | Each player learns one line as his own beat. The other player falls exactly in the gaps. Numbers for the keys are a tool of scholars. | [snippet] |
| Shona Mhande | The drum line is spoken as groups: 1 2, 1 2 3 4, 1 2 3. Call drum and answer drum have names. | [snippet] |
| Venda | Teachers correct the count. In Domba, beginners often play as if the base were a plain quarter note, and masters say that this is wrong. | [snippet] |
| Aka | Nobody states a rule. The voices, claps and blades lock over a line of 24 pulses without a midpoint. | [read] for the line, rest [memory] |

What this means for a tool [estimate]:

- Show syllables next to steps where the tradition has them.
- Let the user learn one part against the bell, not against a click.
- Never call step 0 "the one" without saying for whom.

## 5. What a grid cannot hold

**Measured pulse shapes.** The numbers are shifts in parts of one step. Zero means exactly on the grid. A minus sign means early. We calculated them from published pulse lengths [measured].

| Rhythm | Shape of the group | Shift of each step | From |
|---|---|---|---|
| Manjanin, Bamako | 27 : 33 : 40 | 0, -0.19, -0.20 | Polak [snippet] |
| Mendiani | .135 .165 .200 | 0, -0.19, -0.20 | Polak in Weede [read] |
| Soli | .110 .170 .220 | 0, -0.34, -0.32 | Polak in Weede [read] |
| "Long, medium, short" feel | 40 : 34 : 26 | 0, +0.20, +0.22 | Polak in Weede [read] |
| Woloso-dòn, in threes | 25 : 33 : 42 | 0, -0.25, -0.26 | Polak [snippet] |
| Woloso-dòn, in twos | 53 : 47 to 58 : 42 | 0, +0.06 to +0.16 | Polak [snippet] |
| Dundunbé, line in threes | .146 .182 .178 .132 .193 .171 | 0, -0.13, -0.04, +0.03, -0.18, -0.02 | Weede, 30 cycles [read] |
| Dundunbé, line in twos | .165 .162 .183 .138 .186 .164 | 0, -0.01, -0.03, +0.07, -0.10, +0.01 | Weede, 62 cycles [read] |
| Djaa, line in threes | .194 .141 .168 .181 .159 .158 | 0, +0.16, +0.01, +0.01, +0.10, +0.05 | Weede, 26 cycles [read] |
| Djaa, line in twos | .180 .152 .178 .164 .168 .157 | 0, +0.08, -0.01, +0.06, +0.05, +0.06 | Weede, 32 cycles [read] |

These shapes are ready to use as groove templates. The first six repeat every beat. The four shapes measured by Weede repeat every two beats. The players in the Weede recordings are Famoudou Konaté and Billy Nankouma Konaté.

**Reported as close to even** [snippet]. Gahu bell 75:75:100:100:50, kagan 50:25:25, highlife bell 74:74:52, in percent of a beat. We saw these numbers once in a search summary. A second search did not find them again. We could not fix which paper they come from. The file says so.

**Other things a grid loses**

- **Tempo that climbs.** Mande dance pieces speed up a lot on purpose [memory]. A fixed tempo makes them stiff.
- **Two meters at once.** The clash is the point. A grid view with one bar line hides it.
- **Speech.** Lead drums change length and pitch with the words.
- **Colour.** A damped stroke, a press or a ghost stroke can define a part. We store the stroke types where a source gave them.
- **The swoosh of the hosho.** It is a long sound that swells, not a point.
- **Sliding pitch.** The log drum of amapiano and the talking drum both glide.
- **Dance and song.** In many of these forms the feet carry the main beat, and nobody plays it.

## 6. Disputes

| Question | What the sources say | What we did |
|---|---|---|
| Where does the bell of Adowa begin? | Anku and Kongo write a phrase with a lead-in of eight pulses. Nketia writes another form. Dor says it must begin off the beat. | Marked as disputed. Three versions are stored. |
| Is Fume Fume in twelve or in sixteen? | One line of sources has 2 2 3 2 3 in twelve. Another has "fufume" in four-four. | Twelve stored, sixteen described. |
| Rattle of Gahu | Alberta: strokes on 1, 4, 5, 7, 9, 11, 13, 15. Victoria: gaps 3 1 2 2 3 1 2 2. | Alberta is the main line, because it meets every bell stroke. Victoria is a variation. |
| What does the standard pattern mean? | Agawu compares several readings of it [snippet]. The usual ones are four beats, six beats, or uneven groups [memory]. | Four beats in the data, the others in the notes. |
| Feel of Sunun | Long-short-short in one text, a very short first pulse in another summary. | No numbers given. |
| Mendiani, Manjanin, Bundiani | Names overlap between Mali and Guinea. Beer writes the pulses as short, long, medium. Polak writes short, medium, long [snippet]. | Two entries, both with a note. |
| Two or three classes of uneven pulses in Mande music | Polak names short, medium and long. London argues that listeners keep only two. | Numbers stored as measured. |
| Accent of the hosho | One source puts the main sound on the beat, another puts the stress on the second pulse. | Both kept: dry stroke on the beat, stress on the swoosh. |
| Bells on Djole | A teacher says that the older djole on frame drums has no bells. | No bell part. |
| Home of the Bemba bell | The paper says northern Zimbabwe. The Bemba live mainly in northern Zambia [memory]. | Noted as a probable slip. |
| Kizomba steps | The guide contradicts itself between text and table. | Marked as disputed. |

## 7. Sacred music and care

**Left out on purpose**

- **Yewevu** of the Ewe, the music of the thunder deity. Its bells are printed in open journals [snippet]. We still leave the pieces out, because the names stand for a closed society.
- **Domba** of the Venda, the last school of girls' initiation, and **Mungongi** of the Luchazi. The drum figures are published. The setting is not public.
- **Bàtá salutes** for the òrìṣà, and **bori** music of the Hausa.
- **Royal drum music** of Rwanda, Burundi and the Asante court. We name it and give no invented pattern.

**In the file with the mark `sacred`:** the hosho pattern for mbira, and Mhande. Both are also taught and played in public.

**In the file with a care note:** Adowa and Agbadza (often at funerals), Soli and Sorsonet (initiation and mask), Chakacha (closed women's parties), Batuque, Adzogbo, Tshikona, the Aka lines and others.

**Suggested rules for our tools** [estimate]

1. Show people and place next to the name of a rhythm.
2. Show the care text before a rhythm is loaded for the first time.
3. Do not mix a sacred entry into random choice.
4. Say "after" or "based on", not "authentic".
5. Say Aka or BaAka, never the old outsider word.

## 8. What is missing

In order of use for the project. The right place to look stands next to each.

| Gap | Where the answer is |
|---|---|
| Afrobeat drum kit, sticks, shekere and conga parts | Tony Allen's own teaching: he named five main patterns in a film clip. Transcriptions of "No Agreement" and others exist on drummer sites. |
| Drum parts of Kpanlogo, Agbadza (sogo), Gahu (sogo, kidi, boba with start points), Agbekor | Books and pages by David Locke: *Drum Gahu*, *Agbadza*, and the Tufts site. Teaching pages of the Ladzekpo family. |
| Sangban, kenkeni and dununba parts for nearly all Mande rhythms; Kassa, Kuku, Lamban, Yankadi | Books with recordings by Mamady Keïta and Famoudou Konaté. Rainer Polak's articles and corpus. |
| Highlife, jùjú, fuji, àpàlà, sákárà | Kit and percussion methods from Ghana and Nigeria. Akin Euba on dùndún. |
| Kete, Fontomfrom, Sikyi, Bobobo | Nketia; Paulding on Kete in *African Music*. |
| Takai and other Dagbamba music | The Tufts Dagomba pages. Only the roles and the strike points of the dancers were visible. |
| Hausa kalangu and ganga | Nothing with notes was found. |
| Taarab, kumbwaya, vugo, Sengenya | Kubik, Barz, and the Sengenya article in *African Music*. |
| Baakisimba and other Baganda drum dances; whole amadinda pieces | Kubik and Wade. The pieces need names and permission checks. |
| Ethiopia and Eritrea: kebero, chikchika | Nothing with notes was found. |
| Burundi and Rwanda drum sets | Only the roles were found. Work with a troupe is better than a guess. |
| Mbira pieces, makwa claps, jit, sungura, chimurenga | Berliner; the teaching sites named below. |
| Mbaqanga, maskanda, isicathulo, kwaito, gqom, Shangaan electro | Kick families of gqom were described without steps. The others gave nothing exact. |
| Pedi dinaka and kiba | Chambers in *African Music*. The support pattern is a figure that we could not see. |
| Salegy, tsapiky, maloya, séga | Salegy is fast, in six or twelve, and the label "6/8" is contested by its players. No steps were found. |
| Funaná | The scraper line is described as continuous and syncopated, without steps. |

The shared budget for web searches ran out at the end. Seven questions could not be asked: Igbo Ikorodo bell lines, Kassa, the kenkeni of the Dununba family, further dunun notations, kwaito, jit and chimurenga kit, and gumboot dance.

## 9. Sources, ranked

**A. Read in full or in the needed parts**

1. Demaine and others, *The Distance Geometry of Music*, https://arxiv.org/abs/0705.4085. The backbone for all bell lines. It is a mathematics paper, but it names a first source for each rhythm.
2. Weede, *Polymetric Rhythmic Feel for a Cognitive Drum Computer*, https://arxiv.org/abs/1606.06197. Measured pulse lengths of master players.
3. Jedrzejewski, *Counting Words Satisfying the Rhythmic Oddity Property*, https://arxiv.org/abs/1607.07175. The Aka line and its rule.

**B. Specialist journals and universities, seen only as search summaries**

- Polak, and Polak and London, in *Music Theory Online* 16.4 and 20.1; Morford and David in 29.3. The best work on Mande timing.
- Locke at Tufts University and in *Analytical Approaches to World Music* 1.1. The best teacher's view of Ewe music.
- *African Music*, journal of the International Library of African Music: Tshikona, benga, amadinda, Anlo timing, Kubik reviews.
- Johnston and Dor on Akan bells; Gerstin on Ewe, Cuba and Martinique; Agawu on the standard pattern; Burns on bell shapes.
- Rutsate, thesis on Mhande, Rhodes University. Dissertation on Ikorodo, RWTH Aachen.
- Course pages: Massachusetts Institute of Technology (sabar), University of Alberta and University of Victoria (Ewe).
- Royal Museum for Central Africa, Tervuren (instruments).

**C. Teaching sites, seen only as search summaries**

- djemberhythms.com and Bob Miller's site for djembe and dunun. Useful, but each page shows one teacher's version, written down by students.
- mbira.org and Mbira Magic for hosho. Drumeo and Modern Drummer for bikutsi.

**D. Weak**

- Wikipedia articles. Good for names, not enough for strokes.
- Production guides for amapiano, kuduro and kizomba. Two of the three come from one promotional site.

Toussaint's papers stand between A and B. They are careful with numbers, but their field sources are second hand.

## 10. Ideas for our tools

All [estimate].

1. **Turn with names.** A bell device that shows who plays the current turn.
2. **Own start per part.** One cycle, but each lane can begin on another pulse.
3. **Pulse shapes as grooves.** The ten shapes of section 5, with an amount control from even to full.
4. **Twin slider.** Move a bell between its form in twelve and its form in sixteen.
5. **Three with two on the pads.** Four, six and three beats shown as three colours over the same twelve pulses.
6. **Partner practice.** The machine plays one half of an interlock, the player adds the other half.
7. **Speed curve.** A slow rise of tempo over a piece, as in Mande dances.

## 11. How the data was checked

A script tested the file: valid JSON, the same fields in the same order for each entry, unique ids, line length equal to the grid or a whole multiple, legends that match the strokes, accents only on strokes, allowed words for role and certainty, tempo in order, and each listed source cited in the notes. It found no error at the end.

Things a script cannot test:

- Whether the summaries of closed pages were right. We corrected one case: measured numbers were first booked to the wrong article.
- Whether players from the tradition would accept a line. Nobody from these traditions has seen the file.
- Tempo. Except for Tshikona, amapiano, kuduro and kizomba, all tempo values are [estimate] or [memory].
- The short descriptions. They are general knowledge [memory] unless a source is named.
