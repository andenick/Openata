# 25. Rhythms: Middle East, Maghreb, Caucasus, Central Asia, Greece, Balkans

Research date 2026-12-28. The data are in [middle_east_balkans.json](../../Technical/data/rhythms/middle_east_balkans.json): 60 rhythms. This text says how they were found, how the traditions count, what the grid loses and where the file is weak.

## 0. How to read this

| Mark | Meaning |
|---|---|
| [snippet] | I only saw a search engine's summary of the page |
| [memory] | My background knowledge, no source opened |
| [calc] | My own arithmetic from the facts next to it |
| [estimate] | A guess with musical sense, not taken from a source |

**No source page could be opened.** The network refused every teaching site, encyclopaedia and journal tried. So every source in the file is marked `snippet`. The summaries come from a machine and can mix up names; I compared several searches where I could. The shared search budget ran out near the end, so a last round of checks (section 7) was not made. **Before release, a person should open the pages of the rhythms that matter most and compare.**

Nothing was played, heard or measured here. Nothing was tried in Live or on a Push.

The strokes and groupings have sources. The sentences on use, dance and mood (`what_it_is`, `feel`, `care`) are written by me from the snippets and, in part, from [memory].

## 1. Conclusions first

1. **23 rhythms rest on two independent sources, 23 on one, 13 are put together from a description, 1 is disputed** [counted by script]. A tool should show this mark.
2. **The Arab and Turkish core is solid as a skeleton.** Maqsum, baladi, saidi, malfuf, ayyub, wahda, masmudi kabir, sama'i thaqil, aksak and curcuna agree across sites that do not depend on each other.
3. **The Balkan part is solid in its groupings and thin in its drum parts.** I found no written tapan part that could be used. The file marks the first stroke of each group and says so. Do not sell these lines as "authentic tapan patterns".
4. **Most entries hold one drum, because that is what the sources write.** Two real layers exist for the Moroccan shaabi, and the Turkish usuls are split over the low and the high kudüm drum. Riqq, finger cymbals, claps, bass and the Gulf ensembles are missing.
5. **The best tool idea of this region is not a list of patterns but a way to build them:** cells of two and three, a skeleton of low and high strokes, a fill level, and one stretch control for the long group.
6. **Ten entries are marked sacred:** eight daf rhythms of Kurdish Sufi orders and two Gnawa castanet patterns. All of them are taught openly.

## 2. What is in the file

| Group | Entries |
|---|---|
| Arab iqa'at (17) | maqsum (with fallahi), baladi, saidi, nawari (dabke, katakufti), malfuf, ayyub, karachi, wahda, wahda w-nuss, masmudi kabir, çiftetelli, zaffa, hacha' (Iraq), khaleeji (Gulf), sama'i thaqil, nawakht, khosh rank |
| Shared by Arab and Turkish music (4) | darij or semâî, yürük semâî, devr-i hindî, curcuna or jurjina |
| Turkish and Ottoman (11) | sofyan, türk aksağı, devr-i tûran, düyek, müsemmen, aksak, raks aksağı, aksak semâî, ceng-i harbî, karşılama, Roman havası |
| Kurdish and Persian daf (9) | dâ'em, haddâdi, hay Allah, hay Allah Allah, maddâhi, saqqezi, garyân, halgerten, daf 6/8 |
| Maghreb (5) | two Gnawa qraqeb patterns, Moroccan shaabi, berouali, allaoui |
| Greece (4) | kalamatianos, zeibekiko, leventikos, daoular tsalar |
| Bulgaria, Macedonia, Romania (8) | paidushko, lesnoto, rachenitsa, elenino horo, daichovo, kopanitsa, buchimish, geampara |
| Caucasus (2) | tamzara (Armenia), khorumi (Georgia) |

### 2.1 Conventions, for whoever reads the file by program

- Letters: `o` low (dum, düm, heavy beater), `x` high and strong (tak, tek), `g` light (ka, te, ke, small letters of the daf source), `s` slap. Each part says what its letters mean.
- `beats` times `beat_is` is always `grid`. `tempo` counts these beats per minute. In uneven metres one beat is one short count, so numbers like 480 are normal.
- `grouping` adds up to `beats`. Where the groups cut across the beats (malfuf, khaleeji, some six-eights) it adds up to `grid`.
- For usuls the two `parts` are the low and the high drum. The variation "in one line" holds the **same** strokes. Play one or the other, not both.
- Five variation lines are twice as long as `grid` (maqsum, baladi twice, saidi, sama'i thaqil). The bar lasts as long as before; the steps are half as long.
- **All tempos are [estimate],** except the usual values of rachenitsa and daoular tsalar, which follow from published timings.
- Titles in `sources` contain names of sites and shops. They are citations. If the file ships inside a tool, show rhythm names and texts, not these titles.

## 3. How the traditions count and teach

| Tradition | How it is learned | What that means for a tool |
|---|---|---|
| Arab iqa' | Spoken as dum, tak, ka and iss (rest). The iqa' is a skeleton; players flesh it out with extra strokes [snippet, MaqamWorld, University of Alberta] | Store the skeleton. Give a "fill" amount and keep the dums fixed |
| Turkish usul | Struck with the hands on the knees while singing: right hand düm and te, left hand tek and ke. Student and master sing together (meşk) [snippet, TDV, education ministry]. Strong beats are mostly düm. Long usuls are chains of short ones; only two are "simple" | Build long cycles from cells. Show the syllables, not only dots |
| Levels of one usul | The same strokes have other names at other speeds: curcuna fast, aksak semâî middle, ağır aksak semâî slow [snippet] | Tempo is part of the identity. Warn when a preset leaves its range |
| Kurdish daf | Named rhythms (maqam), 7 to 10 in one order, tied to the words of the zikr. Speed rises and two can turn into three [snippet] | A slow rise in tempo is more useful than a swing knob |
| Gnawa | The iron castanets hold one of two patterns through the whole piece; the guembri carries the form [snippet, African Music] | Choose the castanet pattern once per piece |
| Balkan dance | Steps, "quick" and "slow". Musicians teach with pattern models, not with time signatures [snippet, Goldberg] | Offer grouping as short and long steps; the number 11/16 is a label for paper |
| Uzbek and Tajik doira | Syllables: bum low, bak or tak high, ka light, ist rest; Khorezm says gup and taq. Suites run from slow to fast and end in ufar [snippet] | Same model as dum and tak |
| Armenian and Georgian dance | Learned as steps in a line; the counts are later notation [memory] | As for the Balkans |

## 4. What a grid cannot hold

1. **The long group is not one and a half short ones exactly.** Rachenitsa: two bars last 1,615 ms on average, about 115 ms per count. The long step of the first bar was found 23 ms short, a fifth of a count; most other steps lay within 10 ms [snippet, Clayton and the report on Goldberg]. Elenino horo: nine recordings fit 7/8 best, but the last step was always short, which is why others write 13/16 [snippet, Goldberg].
2. **Sometimes the grid is nearly right.** The fast section of a Greek Macedonian dance has the shares 17:25:25:16:17 of a 1.97 s cycle [snippet, Bernacki]. On twelve steps that is never more than 0.04 of a step away [calc]. It is the only entry with `timing` values.
3. **Pulse can be absent, then grow.** The same dance opens almost without a beat, led by the first dancer, and tightens until the drum leads. Teshkoto and slow zeybeks behave in a similar way [snippet].
4. **"Swing" that sources refuse to draw.** One dance musician writes that the last three beats of the karşılama have a swing that cannot be diagrammed. Persian 6/8 "should swing". Fazzani of Tunisia has the accents of a maqsum with a triplet feel [snippet].
5. **Between two and three.** Gnawa and much Moroccan music sit between duple and triple. A study warns against Western beat and subdivision [snippet, Witulski]. Our two patterns are two readings on paper.
6. **Sound.** Rings of the daf, jingles of the riqq, rolls, finger snaps, the buzz of the bendir's snare. A line of letters keeps none of it.
7. **Who leads.** Singer, dancer or drum can own the time. A steady clock is itself a change to this music.

**Suggestion [estimate]:** give uneven rhythms one control "long step", from 1.3 to 1.6 short steps, start value 1.5, and show measured values as named settings only where a source gives them.

## 5. Disputes

| Question | Positions | What the file does |
|---|---|---|
| Name wahda w-nuss | One chart uses it for the maqsum itself; one site calls the same strokes wahda kabira; MaqamWorld calls them wahda w-nuss | Follows MaqamWorld, lists the others |
| Baladi or masmudi saghir | Same rhythm for some, an "Egyptian" and a "theory" name for others | One entry |
| Nawari, dabke, katakufti | Same strokes, three names. Dabke is a dance with many rhythms | One entry, with a warning |
| Grouping of sama'i thaqil | 3+2+3+2, 3+2+2+3 or 5+5 | 3+2+2+3, noted |
| Grouping of aksak semâî and curcuna | 5+5 is called foreign to the tradition by one article; others give 3+2+2+3, 2+3+3+2, 2+3+2+3 | 3+2+2+3, noted |
| Devr-i hindî | The encyclopaedia says 3+4, one web page 4+3 | 3+4 |
| Sofyan | düm te ke, or düm tek tek düm for the mehter | düm te ke |
| Roman 9/8 | Four sources, four sets of low strokes. One scholar shows that the label was shaped by the records of the 1960s | Marked disputed |
| Zeibekiko | 2+2+2+3 or 4+4+1. The figure on Wikipedia is an eight-step cell twice, plus one beat [calc], so it supports the second | 2+2+2+3 as grouping, the other in the notes |
| Elenino horo | 7/8, 13/16 or 12/16 | 2+2+1+2 |
| Leventikos, pushteno, beranche | Same twelve counts, names tied to nations | All names, no side taken |
| Sandansko horo | 22 counts as 2+2+2+3 twice with 2+2, or 9+13 | Left out |
| Karachi | The name points to Pakistan, the use is Egyptian and North African | Noted |

## 6. Sacred music and care

- **Kurdish daf.** The rhythms carry zikr, prayer by repetition. They are published in books, taught in schools and played on stage. Credit the tradition, never label them "trance", keep them away from party presets.
- **Gnawa.** The lila is a healing night with a fixed order of songs and spirits. The file holds only the two castanet patterns from an open academic journal. No song of a spirit is in it.
- **Zar and zikr use of ayyub.** The rhythm is common property; the ceremony is not a sound effect.
- **Left out on purpose:** the daf rhythm zekr-e dovvom ("second zikr"), printed openly but tied by name to one part of the ceremony; everything about Alevi semah, Yezidi and Mevlevi rites, which I did not research well enough.
- **People.** Say Roman or Roma. Tamzara and other Armenian dances come from towns whose people were killed or driven out in 1915; name the place. Ceng-i harbî is war music.

## 7. What is missing

**Metre known, strokes not found** [snippet unless marked]:

| Rhythm | What is known |
|---|---|
| Sawt (Kuwait, Bahrain) | One type on six or twelve beats (sawt arabi), one on four or eight (sawt shami). Mirwas drums and interlocking claps |
| Fijiri, adsani (Bahrain) | Metre grows from 4 to 8, 32 and 64 beats |
| Samri, ardah, liwa (Gulf) | Frame drums and rows of singers; samri written in 3/4 by one site |
| Das'a, wusta, sari' (Yemen, Sanaa) | A suite from slow to fast; the das'a heard as 7/8 or 11/8 (Lambert, <https://halshs.archives-ouvertes.fr/halshs-00440753>) |
| Andalusi mizan (Morocco, Algeria, Tunisia) | basit 6/4, qa'im wa nisf 8/4, btayhi 8/4 as 3+3+2, darj 4/4, quddam 3/4 or 6/8 |
| Ufar, lazgi, talqin, nasr (Uzbekistan, Tajikistan) | ufar 6/8, lazgi 6/8 and rising, nasr 6/4, talqin uneven |
| Persian tombak and reng, bandari, chaharmezrab | Six-eight core; no strokes from a trustworthy page. Old cycles of a historical treatise exist on paper |
| Yallı, lezginka, kartuli, kochari, shalakho | Yallı changes metre and grows faster; lezginka and kartuli in 6/8; strokes only on a loop shop's page, not used |
| Romanian hora, sârba, rustem, învârtita | hora 2/4, sârba 2/4 with triplets, rustem 5/16; învârtita not found |
| Serbian kolo, čoček | čoček in 2/4, 7/8, 9/8, 10/8; no drum part. **Serbia has no entry of its own** |
| Tsamiko, syrtos, hasapiko, pentozali (Greece) | 3/4; 4/4 slow quick quick; 4/4 and 2/4; no strokes |
| Iraqi chobi | Spoken as nine syllables on one teaching page; their lengths are not clear |

**Lines found but left out:**

| Rhythm | Line | Why |
|---|---|---|
| Aqsaq (Arab, 9/8) | one beat shorter than sama'i thaqil | The text does not say which beat goes |
| Ahidous (Middle Atlas) | `go.g..go.g..` | Damaged text of one page; the real thing has four bendir parts |
| Laz or mantilatos (7/8, 2+2+3) | dum tek dum, or dum dum tek | The same site contradicts itself |
| Khafif (Egypt, fast 4/4) | `o.xg.gx.xg.gx.g.` | One private site |
| Kurdish daf 7/8 (2+2+3) | `ogxgoxg` | One lesson page; garyân already covers seven |
| Jove male mome (18 = 7+11), sedi donka (25 = 7+7+11), sandansko (22) | groups only | Built from entries that are in the file |

Checks that the search limit stopped: the other note lengths in the Turkish usul table, Thracian 9/8 in Turkish journals, more Iraqi and Gulf entries of the darbuka library.

**Best next steps, with the owner's own collection and an open network:** (1) compare the 23 "one source" entries; (2) take tapan, daouli and davul parts from the owner's books or from recordings he may use; (3) find the Gulf ensembles, Yemen, doira and tombak in printed methods; (4) let a player of each tradition look at the result.

## 8. Sources, ranked

All [snippet]. Links stand with each rhythm in the JSON file (100 different pages).

| Rank | Source | Good for | Weak in |
|---|---|---|---|
| 1 | TDV Islam Ansiklopedisi (Turkish scholarly encyclopaedia), CompMusic of Universitat Pompeu Fabra, Turkish journals on DergiPark, the education ministry | Usul: beats, strokes, make-up, theory | Folk practice, real tempo |
| 1 | Analytical Approaches to World Music, Music Theory Online (Goldberg, Clayton, Bernacki) | Measured timing, teaching practice in Bulgaria and Greek Macedonia | Few dances |
| 1 | African Music (journal), World Music Textbook | Gnawa and sacred music of Morocco | No drum scores |
| 2 | University of Alberta, ensemble pages and iqa' chart | Arab iqa'at in plain letters, muwashshah cycles | Names differ from page to page |
| 2 | MaqamWorld | Use, relations and character of Arab iqa'at | Strokes stand in pictures the search cannot see |
| 2 | The drummer's FAQ at khafif.com | Long experience, exact strings, honest doubts, the two-part shaabi | One man's view, old spellings |
| 2 | Eliznik, Houshamadyan, Karin ensemble, Encyclopaedia Iranica | Dance context, groupings, history | Drum parts |
| 3 | RhythmWeb (daf), Kurdish Academy, KurdNote | The only daf strokes found | One cassette written down by one person |
| 3 | Society of Folk Dance Historians, folk dance federations, Folkdance Footnotes, Arizona textbook | Groupings of Balkan dances | They describe dance clubs abroad |
| 3 | Play Darbuka, rythm.organology.net | Clear strokes for many rhythms | No sources named; may copy each other or older sites, so their agreement counts for less |
| 4 | Wikipedia, Vikipedi, Chromatone, Baba Yaga Music, Darbuka Planet, Oud for Guitarists | Cross-checks | Mixed quality |

**A warning on "two independent sources".** Teaching sites borrow from each other. I counted two sites as independent when they use different notation and belong to different people. I cannot prove it.

## 9. Check

A script tested the file: valid JSON, 60 unique ids, all keys present, every line as long as the grid or a whole multiple, accents only on strokes, every letter explained, beats times steps equal to the grid, groupings that add up, allowed roles and marks, numbered sources, every source with a statement of what it gives. Result: no errors. A second script confirmed that every link in the file came out of the searches, none from memory. The scripts were temporary and are not in the repository.
