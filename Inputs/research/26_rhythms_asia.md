# 26. Rhythms: South Asia, South-East Asia, East Asia, Pacific

Research date 2026-12-28. The data are in [asia.json](../../Technical/data/rhythms/asia.json): 57 rhythms. This text says how they were found, how the traditions count, what the grid loses, where sources disagree and what is missing.

## 0. How to read this

| Mark | Meaning |
|---|---|
| [read] | I read the passage in the paper itself, through a paper service |
| [snippet] | I only saw a search engine's summary of the page |
| [memory] | My background knowledge, no source opened |
| [calc] | My own arithmetic from the facts next to it |
| [estimate] | A guess with musical sense, not taken from a source |

**Almost no source page could be opened.** The network refused the teaching sites, encyclopaedias and journals. Only research papers on one server could be read, and only in part. So 118 of the 123 addresses in the file are marked `snippet`. A search summary is made by a machine and can mix up pages. **Before release, a person should open the sources of every entry that ships.**

Nothing was played, heard or measured here. Nothing was tried in Live or on a Push. The texts on use, mood and care are in my own words, from the snippets and partly from [memory].

## 1. Conclusions first

1. **29 rhythms rest on two sources that do not depend on each other, 24 on one, 4 are put together from a description** [counted by script]. A tool should show this mark to the user.
2. **The Indian talas and the Korean jangdan are the strongest part.** They are taught with spoken syllables, so the web holds them as text.
3. **The gong cycles of Java and Bali are solid as frames and empty inside.** The gongs are right. The drum, the cymbals and the melody are missing.
4. **South-East Asia outside Java and Bali, Central Asia and the Pacific are thin.** Thailand, Cambodia, the Philippines and Hawaii have one entry each. Vietnam, Malaysia, Myanmar, Mongolia, Tibet, Tahiti and the Maori have none. I found names and descriptions but no strokes, and I did not invent any. Section 7 lists it all.
5. **These traditions do not think in bars that start with a heavy one.** In Java, Bali, Thailand and Cambodia the heavy stroke ENDS the cycle. A sequencer for them needs a switch "the cycle ends on the gong".
6. **The most useful idea for a tool is the cycle with marked places,** not the drum loop: claps and waves in India, gong sizes in Java, open and closed cymbal in Thailand. The drummer then varies inside that frame.
7. **No published timing per step was found.** All `timing` lists are empty. Swing values for these rhythms would be guesses.

## 2. What is in the file

| Group | Entries |
|---|---|
| North India: tabla (9) | teental, jhaptal, ektal, rupak, keherwa, bhajani, dadra, deepchandi, sitarkhani |
| North India: pakhawaj (4) | dhamar, chautal, tevra, sooltal |
| Qawwali (1) | qawwali of the keherwa type |
| Bengal (2) | jhampak, shashthi (talas of Tagore's songs) |
| Punjab (1) | chaal |
| Nepal (2) | samala taal, slow jhyaure |
| Sri Lanka (1) | tun-tita 2+2+3 |
| Carnatic (10) | adi, rupaka, misra chapu, khanda chapu, dhruva, matya, jhampa, triputa, ata, eka |
| Java (3) | lancaran, ketawang, ladrang |
| Bali (3) | gilak, bapang, kotekan nyog cag |
| Thailand, Cambodia, Philippines (3) | ching and chap, chhing and chhap, tinikling poles |
| Korea (9) | gutgeori, jajinmori, semachi, eotmori, taryeong, hwimori, jungmori, jungjungmori, chilchae |
| Japan (5) | straight ji, horse beat, dongo, matsuri ji, yatai-bayashi small drums |
| China (3) | shan chui, chang chui, yu he ba |
| Hawaii (1) | pa on the ipu heke |

### 2.1 Conventions, for whoever reads the file by program

- `beats` times `beat_is` is always `grid`. `tempo` counts these beats per minute: lowest, usual, highest.
- In uneven cycles (misra chapu, khanda chapu, tun-tita, eotmori, chilchae) one beat is one short pulse. Numbers like 250 are normal there.
- **Some letters are silent.** `w` is a wave of the hand and `f` is a finger count. They stand in lines of the role `clap`. A MIDI file must skip them, or play them very softly as a counting aid. The stroke text says SILENT.
- For tabla, pakhawaj, janggu and madal one drum is split into two lines, one for each hand. Play both together: Dha is both hands.
- **Step 0 holds the great gong** in the Java and Bali entries, and the closed cymbal in the Thai and Khmer ones. Players count that stroke as the last one. To write it their way, turn the line by one beat, so that the gong comes at the end.
- Lines of ching-song-chan and one variation of rupaka are twice as long as `grid`.
- Where nothing falls between the beats, one step is one beat (matra, akshara). Multiply the grid to add ornaments.
- **All tempos are [estimate], except** adi, rupaka and the two chapu talas, which come from measured cycle lengths, the film-song talas (keherwa, bhajani, dadra, fast rupak), the ends of the range for teental and jhaptal, the slow end of rupak, and jungmori, jungjungmori and the slow end of hwimori, which have a printed value. Where only a range is printed, the middle value is [estimate]. Each entry says so.
- Titles in `sources` contain names of sites and groups. They are citations. If the file ships inside a tool, show rhythm names and texts, not these titles.

## 3. How the traditions count and teach

| Tradition | How it is learned | What that means for a tool |
|---|---|---|
| Hindustani tala | The hand claps (tali) and waves (khali). The drum speaks a fixed text of syllables, the theka. In the khali part the open bass drops out [read, snippet] | Show clap and wave. Never fill the khali with bass |
| Pakhawaj | The word thapi is used instead of theka. One teacher writes that players relied on the claps more than on a fixed text [snippet] | Offer the claps first and the line as one version |
| Carnatic tala | The cycle is built from parts: laghu (a clap and finger counts), drutam (clap and wave), anudrutam (one clap). The drum does not repeat the hands. Songs may start after the first beat (eduppu) [snippet, read] | Build cycles from parts. Keep the count and the drum apart. Allow a start offset |
| Chapu talas | Only claps, quick and uneven: 3+4 or 2+3 [snippet] | Use unequal beats, not a slow seven |
| Nepal | Madal syllables differ from village to village; a master wrote that no law fixes them [snippet] | Do not call one version correct |
| Sri Lanka | Drum syllables tat, dit, ton, nam. Small cymbals carry units of two or three strokes with unequal lengths [snippet] | The cymbal line is the metre |
| Java | Gongs of different size divide the cycle in halves and halves again. When the irama changes, the frame stretches to twice its length and the fast players fill it [snippet] | A control for density, which slows the frame and doubles the inside |
| Bali | Short gong cycles have names. Fast lines are split between two people, polos and sangsih [snippet] | Split one line between two players or two pads |
| Thailand, Cambodia | Open and closed strokes of small cymbals. Three levels, each twice as fast as the one before. Thai notation puts the strong note last in its box [snippet] | A switch for the level. Weight at the end |
| Korea | Spoken syllables: deong both hands, kung left, deok right, gideok double, deoreoreo roll [snippet]. The old notation gives one box to one beat; cycles of 4, 6, 8, 10, 12, 16 and 20 boxes are found [read, arXiv 2607.24230] | Boxes and syllables make a better screen than a piano roll |
| Japan | Kuchi shoga: the spoken line is the notation. One player keeps a base beat, the ji [snippet] | Show the syllables. Keep ji and lead apart |
| Peking opera | One syllable names the sound of a whole group: cang is large gong, cymbals and small gong together [snippet] | One pad for one syllable, which plays three instruments |
| Hawaii | Two sounds: u on the ground, te with the fingers. Named patterns are joined to follow the chant [snippet] | Chain short patterns. Do not loop one for minutes |

## 4. What a grid cannot hold

1. **Constant variation.** Tabla players change the surface in every cycle [read, arXiv 2608.30314]. Players say that the printed keherwa is of little use for real accompaniment [snippet]. A theka is a skeleton.
2. **The singer who does not follow.** In khyal, singers mostly lag behind the beat and catch up before the first beat or the wave. The distance can reach about one matra [read, arXiv 2503.21142]. Beat finders fail in pansori where the singer stretches time [read, arXiv 2410.12956].
3. **Stretching frames.** Irama in Java is not a tempo change. The frame slows down and the inside doubles.
4. **Speed that bends.** Opera percussion follows the actor. Gagaku drums speed up inside one roll. The quickest opera patterns have no beat at all, so they are not in the file.
5. **Breath.** Korean players describe the beat as breath. The third part of a beat is not machine-even [memory].
6. **Swing that moves.** The off-beat of sitarkhani, dongo and chaal shifts with tempo and player. Two to one is only the nearest grid.
7. **Unequal beats.** In up-country drumming of Sri Lanka there may be no equal unit underneath [snippet]. Our 2+2+3 is already a simplification.
8. **Tone.** Bass strokes on the bayan slide in pitch. Ge on a grid is one dot; in the hand it is a small melody.

### 4.1 Measured numbers that did turn up

| What | Shortest | Middle | Longest | Source |
|---|---|---|---|---|
| Adi, one cycle of 8 | 2.9 s | 5.4 s | 7.1 s | [read, arXiv 2509.11241] |
| Rupaka, 3 counts | 1.2 s | 2.1 s | 3.1 s | same |
| Misra chapu, 7 pulses | 1.6 s | 2.6 s | 3.6 s | same |
| Khanda chapu, 5 pulses | 0.9 s | 1.8 s | 2.9 s | same |

Six Hindustani talas were recorded between 110 and 240 matras per minute [read, arXiv 2608.30314]. In film songs the ranges are 140 to 320 for dadra, 220 to 400 for keherwa, 300 to 360 for bhajani and 240 to 375 for rupak [read, arXiv 1611.05182].

## 5. Disputes and unsafe places

| Entry | What is disputed or unsafe |
|---|---|
| dhamar | 5+2+3+4 or 3+2+2+3+2+2 [snippet]. The file has the first |
| chautal, sooltal | The grouping differs between teachers. For sooltal only the length and the first four strokes have a source; the rest is [memory] |
| deepchandi | The names Deepchandi, Chanchar and Addha move between 14 and 16 beats [snippet] |
| bhajani | Three sources write three versions. The file has the one that could be read |
| qawwali | No transcription was found. The tabla line is the bhajani form, which one paper links with qawwali songs. The clap line is a guide from [memory] |
| chaal | One source gives the syllables, one the triplet feel. Their fit is my reading. The name is mostly used in Britain |
| suladi talas | Printed tables contain errors: one has 24 for a form that adds up to 23, one has 7 for a form that adds up to 8 [calc]. The file adds up the parts |
| misra chapu | Claps on 1, 4, 6 or on 1, 2, 4, 6; also 4+3 instead of 3+4 [snippet] |
| lancaran, ketawang | The exact order was only found in one encyclopedia. Ladrang also has a gamelan primer as its source |
| semachi | The syllables have a source, their places inside the beat do not. Check the last stroke |
| jungmori | Books agree on the order, not on the rolls |
| chilchae | 36 pulses and seven gong strokes are sure. That each gong opens a group is my reading |
| base beats of taiko | All rest on one encyclopedia. Groups use their own names |
| shan chui, chang chui | Sources give bar lines but no time signature. Two beats are my reading |
| yu he ba | The numbers come from a study of a modern composer who used the form. The folk version may differ |
| pa (Hawaii) | Pa can mean one low and one high sound, or only the low one [snippet] |
| tinikling | In class the poles close on three. Older books call the closing stroke one [memory] |

**Left out because the source is bad:** a paper with a wrong text for teental (arXiv 2601.08537). Its authors have withdrawn it. One mirror of an encyclopaedia page on Korean rhythm (cavac.at) contained planted text that tried to give orders to software. It was not used, and nobody should feed that page to a program.

## 6. Sources, ranked

1. **Research papers that could be read.** arXiv 1611.05182 (table of tabla strokes and film thekas; it decides which hand plays which syllable), 2608.30314, 2501.04742, 2509.11241, 2410.12956. For background: 2503.21142, 2211.15185, 2607.24230.
2. **State and school teaching material of the tradition** [snippet]: the Indian open school (NIOS), the National Gugak Center, the Encyclopedia of Korean Culture, a Korean school publisher.
3. **Scholars** [snippet]: Analytical Approaches to World Music, Music Theory Online, an open-access book on the music of central Nepal, theses from London, Sheffield, Cologne and Georgia, a Balinese glossary, a Javanese gamelan primer in a university reader.
4. **Practitioners' own sites** [snippet]: tabla teachers, a madal teacher in a Nepali newspaper, kirtan sites, taiko groups, writers on hula.
5. **General encyclopaedias** [snippet]: good for names, weak for strokes. Several pages of one encyclopaedia count as one source here.
6. **Forums, study cards, genre pages** [snippet]: used only where nothing better was seen, and named as weak in the entry.

The best next purchases or library loans [memory]: a book by a tabla teacher for the pakhawaj talas, Bakan and Tenzer for Bali, a kendang book for Java, a kulintang thesis with transcriptions, and the open-access Nepal book (free, only the pictures of notation must be read by eye).

## 7. What is missing

Searches were made for all lines without a star. They gave names or descriptions but no strokes that I could trust. **A star means that the search allowance ran out before a real search.**

| Region | Missing | What is known so far |
|---|---|---|
| Kerala | Panchari melam and other temple drumming | Six-beat cycle. The stages shrink: 96, 48, 24, 12, 6 beats [snippet]. Temple music, needs care |
| Bengal | Dhak, khol, and the talas rupakra (3+2+3), nabatal (3+2+2+2), ekadashi (11) | Divisions known, strokes not |
| Punjab, Sindh | Jhummar, luddi, dhamaal | Dhamaal belongs to Sufi shrines |
| Nepal | Khyali, selo, maruni, sangini, fast jhyaure | Khyali has 8 or 4 beats. A newspaper lesson has the first counts of maruni and sangini |
| Sri Lanka | Drum phrases of geta bera and yak bera, vannam | Only the cymbal frame was found. Much is ritual |
| Java, Sunda | Kendang patterns, jaipongan, dangdut | Dangdut: the low "dang" and the high "dut" name the genre; places in the bar not found |
| Bali | Kecak, cymbals of the walking gong bands, longer gong forms | Kecak parts are named by their number of calls. The grid was not confirmed |
| Thailand | Drum cycles (na thap) such as prop kai and song mai | Only pictures of notation |
| Cambodia, Myanmar* | Drum cycles | Only the cymbals for Cambodia |
| Vietnam | Hat van, ca tru, gongs of the highlands | Hat van has one-beat, two-beat and three-beat rhythms. Spirit ceremony, needs care |
| Malaysia, Singapore | Zapin, joget, inang, asli, masri, kompang | Sources disagree whether joget is in six or in two |
| Philippines | Kulintang modes duyug, sinulog, binalig, tidtu, tagunggo; Kalinga gongs | Taught by ear. Tagunggo is ritual. Transcriptions exist in theses |
| Korea | Full samulnori parts, byeoldalgeori, the small gong of chilchae | Metres known |
| Japan | Gagaku, noh drums, Edo and Gion festival music, Awa odori, Okinawan eisa | Gagaku haya-yo-hyoshi has four bars of four beats; sources put the great drum in different bars |
| China | Lion dance, more opera patterns, drum towers | Names only. The fast patterns are free |
| Mongolia*, Tibet* | Everything | Tibetan ritual music should only enter with advice from monks |
| Tahiti, Cook Islands | To'ere patterns (pehe) with names such as pahae, toma, takoto, samba | Names only. A study describes 34 of them |
| Samoa, Fiji | Pate, sasa, lali | Lali signals had meanings; do not copy them blindly |
| Maori* | Haka, poi, action song | A haka belongs to a tribe [memory]. Ask first |
| Hawaii | Ku, kuku, kahela in full, pahu drum | Named but not clearly described |

## 8. Care

- **One entry is marked sacred:** qawwali. It is devotional song that is also played on concert stages.
- Some entries are open but close to ritual: the great gong of Java and Bali, the cymbal frame of Sri Lanka, the Thai cymbal cycle, hula. The field `care` says what to do.
- Living heritage of a named town or people must keep its name: Chichibu for yatai-bayashi, Punjab for chaal, Suzhou and Wuxi area for shifan luogu [memory].
- Left out on purpose: rhythms of healing and spirit ceremonies, signals for death, and one modern taiko exercise that is credited to a living teacher.

## 9. Ideas for tools that follow from this

1. **A cycle builder.** The user puts parts together: 4+2+2, 3+2+2, 5+2+3+4. Each part has a mark: clap, wave, gong size. Drums follow the marks.
2. **"Ends on the gong"** as a switch, with the count shown the way players count.
3. **A density control** that halves the frame and doubles the inside, for Java and Thailand.
4. **Two players, one line.** Split any fast line into on-beat and off-beat halves on two pads or two tracks, with different pitches.
5. **Syllables on the screen.** Dha, deong, don and cang tell more than a dot. Let the user speak or type them to make a pattern.
6. **Variation around a skeleton.** Keep the marked strokes, vary the rest. Tabla and madal need this most.
7. **An honesty mark** beside each preset: two sources, one source, put together.

## 10. How the file was checked

- A script read the finished file: valid JSON, all fields present, unique ids (also against the five other region files that existed then), every line as long as the grid or a multiple, accents as long as their line and never on a rest, every letter explained, every source used in the text, beats times steps equals grid, grouping adds up. Result: 57 entries, no errors [measured].
- The same script was given eight broken copies. It caught all eight [measured].
- Every line was compared by eye with its syllables.
- The sources of the entries were compared again with the raw search texts. This lowered the certainty mark of many entries.
- **Not checked:** the sound. Nobody has listened to these lines. A drummer from each tradition should.

## 11. Assumptions

- The owner's own collection of sources on another computer was not available. It should be compared with this file later.
- Where a source gives only a syllable line, the split between two hands follows the table in arXiv 1611.05182. For the pakhawaj this is a transfer from the tabla [memory].
- When two spellings exist, the entry has the one most used by teachers and lists the others.
