# start Racks: (tool, mode, Rack name, eight controls of that mode by old id or None = page 1, preset to start from or None)
RACKS='''synth analogue|Analogue Synth|cutoff resonance env detune attack release drift width
synth bass|Bass Synth|cutoff resonance env decay accent slide_time wave drive
synth lead|Lead Synth|hand lift snap tone voice vowel vibrato room
digital-synth wavetable|Wavetable Synth|position warp detune cutoff resonance filter_env motion space
digital-synth fm|FM Synth|voice brightness harmonics clang fade length dynamics chorus
digital-synth phase|Phase Synth|shape_a shape_b distortion resonance sweep sweep_time blend chorus
digital-synth vector|Vector Synth|x y waves path path_time cutoff detune release
digital-synth additive|Additive Synth|tilt odd_even stretch blur formant formant_depth fade drift
digital-synth chip|Chip Synth|voice shape arp sweep decay vibrato bits echo
digital-synth multi|Multi Synth|engine structure brightness texture snap drift decay release
texture-synth granular|Granular Synth|source position size density sparkle spray tone space
texture-synth drone|Drone Synth|voicing detune cross feedback drift tone hold space
texture-synth chaos|Chaos Synth|edge bite branch wind cutoff flare herd release
texture-synth terrain|Terrain Synth|terrain size loops erosion east north travel release
texture-synth weather|Wind and Rain|wind rain density focus ring colour gusts space
texture-synth moving-string|Moving String|motion hammer tension settle wind path cutoff room
strings bowed|Bowed Strings|speed force position vibrato body players bite room
strings plucked|Plucked Strings|pick place decay tone sympathy buzz box room
bells-mallets struck|Mallets|shape hardness bright decay position string box room
bells-mallets bowls|Singing Bowls|bowl strike rub mallet ring beat overtones space
drive saturation|Saturation|drive character tone bias dynamics focus output mix
drive tape|Tape|drive tape speed wow flutter hiss output mix
drive lofi|Lo-fi|drive noise wobble bits space age dropouts level
drive clipper|Clipper|drive ceiling knee low_guard guard_below match output mix
compressor single|Compressor|threshold ratio attack release character low_cut output mix
compressor multiband|Multiband Comp|depth up down time high_tame noise_guard output mix
compressor leveler|Vocal Leveler|target range speed amount breaths gate window output
ducker whole|Sidechain Ducker|amount trigger rate length shape hold drop key_level
ducker spectral|Spectral Ducker|depth precision attack release threshold low high mix
gate whole|Noise Gate|threshold range attack hold release hysteresis lookahead key_low_cut
gate spectral|Spectral Gate|threshold contrast smooth attack release range low output
reverb smooth|Smooth Reverb|decay size pre_delay damping low_cut duck early mix
reverb rooms|Room Reverb|place_a place_b morph size decay tone low_cut mix
reverb shimmer|Shimmer Reverb|interval amount decay swell climb damping duck mix
reverb freeze|Freeze Reverb|freeze blur smear tilt low fade_in drift mix
modulation chorus|Chorus|voice rate depth delay feedback tone width mix
modulation phaser|Phaser|rate beat motion stages centre depth feedback mix
modulation tremolo|Tremolo|rate beat depth pan shape harmonic split drift
modulation rotary|Rotary Speaker|speed drive balance distance spread ramp tone mix
modulation drawn|Volume Shaper|shape length volume filter closed_at resonance smooth mix
stutter repeats|Glitch|chance repeat length pitch fade mutate seed mix
stutter half-time|Half Time|speed window reverse stop crossfade tone low_bypass mix
pitch harmony|Harmony|voice_1 voice_2 voice_3 key scale formant humanise mix
pitch doubler|Doubler|voices detune delay drift width tone keep_below mix
pitch frequency|Frequency Shift|shift direction feedback delay motion tone width mix
meter loudness|Loudness Meter|target peak_limit span slope speed listen trim measure
meter reference|Reference|listen capture slot match band channel averaging smoothing
sampler keys|Sampler|
sampler slices|Sample Slicer|
electric-piano|Electric Piano|
organ|Organ|
string-machine|String Machine|
winds-brass|Winds & Brass|
voice-synth|Choir|
drum-kit|Drum Kit|
kick|Kick|
hand-drums|Hand Drums|
groovebox|Groovebox|
guitar-fx|Guitar Amp|
eq|Equalizer|
filter|Filter|
de-esser|De-Esser|
limiter|Limiter|
transient-shaper|Transient Shaper|
delay|Delay|
vocoder|Vocoder|
resonator|Resonator|
granular-fx|Granular FX|
utility|Stereo Width|
synth bass|Acid Bass|cutoff resonance env decay accent slide_time wave drive|Rubber line
modulation chorus|Flanger|voice rate depth delay feedback tone width mix|Through zero
modulation tremolo|Auto Pan|rate beat depth pan shape harmonic split drift|Slow drift
stutter half-time|Tape Stop|speed window stop stop_time start_time crossfade tone mix|Phrase end tape stop
delay|Dub Delay||Dub chamber
filter|Auto Wah||Funk quack'''.splitlines()
# samples at 48 kHz, smallest and largest a mode can ask for; None = not measured
LAT={'drive':[[82,82],[158,158],[127,127],[5,83]],'compressor':[[5,485],[0,0],[0,4800]],'ducker':[[0,0],[1024,4096]],'gate':[[0,480],[1024,8192]],
 'reverb':[[0,0],[0,0],[0,0],[4096,4096]],'modulation':[[0,240],[0,0],[0,0],[108,108],[82,82]],'stutter':[[16,16],[16,16]],'pitch':[[739,2134],[0,0],[4,4]],'meter':[[0,0],[0,0]],
 'eq':[[0,0],[1024,4096]],'utility':[[0,0]]*3,'guitar-fx':[[79,79]],'filter':[[71,71]],'de-esser':[[0,144]],'limiter':[[486,486]],'transient-shaper':[[101,197]],'delay':[[0,0]],'vocoder':[[0,0]],'resonator':[[0,0]],'granular-fx':[[0,0]],'kick':[[0,0]]}
SIDE={'berth','contour','footing','graft','latch','pump','ride','sluice','squeeze','tracer','yardstick'}
NO_REPLAY={('bells-mallets','struck'),('sampler','slices'),('strings','plucked')}
MODENAMES={('modulation','drawn'):('shaper','Shaper'),('ducker','whole'):('volume','Volume'),('gate','whole'):('volume','Volume')}
PLANNED_MODES={'electric-piano':['Clavichord'],'delay':['Tape heads']}
ABOUT={'synth':'Analogue-style synthesiser: chords, basses and leads','digital-synth':'Seven digital ways to make a tone behind the same eight knobs','texture-synth':'Clouds, drones, weather and slow strings','sampler':'Your own recordings over the keys or cut onto the pads','electric-piano':'Struck metal in front of a pickup','organ':'Drawbars, percussion and a turning speaker','string-machine':'The string ensemble keyboards of the seventies','strings':'Bowed and plucked strings, alone or as a group','winds-brass':'Reeds, flutes and brass, blown by pressure','voice-synth':'A singer or a choir made of vowels','bells-mallets':'Bars, plates, bells and bowls, struck or rubbed','drum-kit':'Eleven drums made by synthesis','kick':'One bass drum, in detail','hand-drums':'Skin drums played with fingers and palms','groovebox':'One sound with a sixteen-step pattern','drive':'Warmth, tape, old machines and clean clipping','guitar-fx':'Pedals, amp, cabinet and room in one chain','eq':'Eight bands and a tamer for harsh resonances','filter':'Two filters that follow playing and tempo','compressor':'One band, three bands, or an even voice','ducker':'Makes room for another sound, in time or by frequency','gate':'Silence between the notes, or noise taken out','de-esser':'Softer s sounds','limiter':'Loud without going over','transient-shaper':'More or less attack and sustain','reverb':'Smooth tails, real rooms, shimmer and frozen sound','delay':'Echoes with rhythm and colour','modulation':'Chorus, phaser, tremolo, rotary speaker and shaped volume','stutter':'Repeats, chops, half-time and tape stops','pitch':'Harmonies, doubling and frequency shift','vocoder':'Makes a synth speak','resonator':'Strings that ring along','granular-fx':'Any sound as a cloud of grains','utility':'Level, width and a firm low end','meter':'Loudness, spectrum and comparison'}
