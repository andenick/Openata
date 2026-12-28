# tool: (name, kind, vst3 label, shape, [(mode id, mode name, engine folder, old slug)], page1 {role: [id per mode or None, '~id' = reversed]}, window-only ids per old slug)
T={}
def tool(slug,name,kind,vst3,shape,modes,page1=None,window=None,search='',racks=(),effort='',extra=0):
    T[slug]=dict(name=name,kind=kind,vst3=vst3,shape=shape,modes=modes,page1=page1 or {},window=window or {},search=search.split(', ') if search else [],racks=racks,effort=effort,extra=extra)
I,E='instrument','effect'
S='Instrument|Synth'
tool('synth','Synth',I,S,'modes',[('analogue','Analogue','analogue','vesper'),('bass','Bass','bass','nettle'),('lead','Lead','lead','wand')],{
 'Brightness':['cutoff','cutoff','tone'],'Resonance':['resonance','resonance','voice'],'Character':['env','env','vowel'],'Onset':['attack','slide_time','glide'],
 'Length':['release','decay','release'],'Thickness':['detune','sub','double'],'Force':['drive','accent','dynamics'],'Size':['width','drive','room']},
 search='analog, analogue, polysynth, bass, lead, acid, pad, brass, mono synth, theremin')
tool('digital-synth','Digital Synth',I,S,'modes',[('wavetable','Wavetable','wavetable','loom'),('fm','FM','fm','sextet'),('phase','Phase','phase','bend'),('vector','Vector','vector','compass'),('additive','Additive','additive','partials'),('chip','Chip','chip','pixel'),('multi','Multi','multi','mosaic')],{
 'Source':['table','voice','shape_a','waves','morph','voice','engine'],'Shape':['position','harmonics','blend','x','odd_even','shape','structure'],
 'Brightness':['cutoff','brightness','distortion','cutoff','tilt','tone','brightness'],'Edge':['resonance','feedback','resonance','resonance','formant','bits','texture'],
 'Strike':['filter_env','fade','sweep','filter_env','fade','sweep','snap'],'Warp':['warp','clang','shape_b','y','stretch','arp','scatter'],
 'Motion':['motion','length','sweep_time','path','drift','vibrato','drift'],'Space':['space','chorus','chorus','space','blur','echo','space']},
 search='wavetable, FM, FM synth, phase distortion, vector, additive, chiptune, chip, 8-bit, electric piano, bell, digital')
tool('texture-synth','Texture Synth',I,S,'modes',[('granular','Granular','granular','mist'),('drone','Drone','drone','hollow'),('chaos','Chaos','chaos','thicket'),('terrain','Terrain','terrain','orbit'),('weather','Weather','weather','weather'),('moving-string','Moving string','moving-string','tether')],{
 'Source':['source','voicing','interval','terrain','surface','rest'],'Shape':['position','cross','edge','east','focus','path'],'Texture':['size','feedback','bite','size','wind','hammer'],
 'Amount':['density','detune','branch','loops','density','tension'],'Tone':['tone','tone','cutoff','~erosion','colour','cutoff'],'Motion':['wander','drift','wind','travel','gusts','motion'],
 'Extra':['sparkle','grit','flare','north','rain','wind'],'Space':['space','space','space','space','space','room']},
 search='granular, grains, drone, ambient, pad, noise, rain, wind, chaos, wave terrain, soundscape')
tool('sampler','Sampler',I,'Instrument|Sampler','new',[('keys','Keys','sampler-keys',None),('slices','Slices','sampler-slices',None)],search='sample, slice, chop, loop, one shot, multisample',extra=59)
tool('electric-piano','Electric Piano',I,'Instrument|Piano','single',[('main','Electric Piano','electric-piano','tine')],search='e-piano, EP, keys, tine, reed, stage piano')
tool('organ','Organ',I,S,'single',[('main','Organ','organ','drawbar')],search='drawbar, tonewheel, rotary, church, jazz organ')
tool('string-machine','String Machine',I,S,'single',[('main','String Machine','string-machine','hearth')],search='string ensemble, strings pad, synth strings, ensemble')
tool('strings','Strings',I,S,'modes',[('bowed','Bowed','bowed','rosin'),('plucked','Plucked','plucked','zither')],{
 'Bite':['bite','pick'],'Position':['position','place'],'String':['string','tone'],'Ring':['release','decay'],'Body':['body','box'],'Ensemble':['players','sympathy'],'Shimmer':['vibrato','buzz'],'Space':['room','room']},
 search='violin, cello, bowed, plucked, orchestral, zither, harp, sitar, koto')
tool('winds-brass','Winds & Brass',I,S,'single',[('main','Winds & Brass','winds','reed')],search='flute, sax, saxophone, clarinet, trumpet, horn, woodwind, brass')
tool('voice-synth','Voice Synth',I,S,'single',[('main','Voice Synth','voice','vowel')],search='choir, vocal, vowel, formant, singer, aah, ooh')
tool('bells-mallets','Bells & Mallets',I,S,'modes',[('struck','Struck','struck','anvil'),('bowls','Bowls','bowls','bowl')],{
 'Material':['shape','bowl'],'Hardness':['hardness','mallet'],'Brightness':['bright','overtones'],'Ring':['decay','ring'],'Rub':['bow','rub'],'Scrape':['scrape','scrape'],'Character':['string','beat'],'Space':['room','space']},
 search='marimba, vibraphone, xylophone, kalimba, bell, singing bowl, glass, percussion, celesta')
tool('drum-kit','Drum Kit',I,'Instrument|Drum','single',[('main','Drum Kit','drum-kit','rudiment')],search='drums, drum machine, snare, hat, clap, tom, cymbal')
tool('kick','Kick',I,'Instrument|Drum','single',[('main','Kick','kick','thud')],search='bass drum, sub, kick drum, boom')
tool('hand-drums','Hand Drums',I,'Instrument|Drum','single',[('main','Hand Drums','hand-drums','palm')],search='percussion, conga, tabla, bongo, djembe')
tool('groovebox','Groovebox',I,S,'single',[('main','Groovebox','groovebox','satchel')],window={'satchel':['length']},search='sequencer, step sequencer, beat maker, pocket, pattern')
D='Fx|Distortion'
tool('drive','Drive',E,D,'modes',[('saturation','Saturation','saturation','ember'),('tape','Tape','tape','reel'),('lofi','Lo-fi','lofi','keepsake'),('clipper','Clipper','clipper','shear')],{
 'Drive':['drive','drive','drive','drive'],'Character':['character','speed','bits','knee'],'Colour':['tone','bias','tone','low_guard'],'Movement':['dynamics','wow','wobble',None],
 'Detail':['focus','flutter','age','ceiling'],'Extra':['bias','hiss','noise','guard_below'],'Output':['output','output','level','output'],'Mix':['mix']*4},
 search='saturation, saturator, distortion, overdrive, tape, lo-fi, lofi, vinyl, clipper, bitcrusher, warmth')
tool('guitar-fx','Guitar FX',E,'Fx|Guitar|Distortion','chain',[('amp','Amp and cabinet','amp','backline')],search='guitar, amp, amplifier, cabinet, cab, amp sim, pedal, pedalboard, tuner, bass guitar',extra=56)
tool('eq','EQ',E,'Fx|EQ','chain',[('bands','Bands','eq-bands','contour'),('resonances','Resonances','resonances','balm')],search='equalizer, equaliser, dynamic EQ, tone, resonance, harsh, low cut, high cut',extra=60)
tool('filter','Filter',E,'Fx|Filter','single',[('main','Filter','filter','sluice')],search='low pass, high pass, wah, sweep, envelope filter, comb, morph')
tool('compressor','Compressor',E,'Fx|Dynamics','modes',[('single','Single band','compressor','squeeze'),('multiband','Multiband','multiband','press'),('leveler','Leveler','leveler','ride')],{
 'Threshold':['threshold','noise_guard','target'],'Amount':['ratio','depth','amount'],'Attack':['attack','time','window'],'Release':['release',None,None],'Character':['character','high_tame','breaths'],'Range':['range','down','range'],
 'Output':['output','output','output'],'Mix':['mix','mix',None]},
 search='compression, multiband, glue, leveler, leveller, volume ride, vocal level, upward compression, sidechain')
tool('ducker','Ducker',E,'Fx|Dynamics','modes',[('whole','Whole sound','duck','pump'),('spectral','Spectral','spectral-duck','berth')],{
 'Amount':['amount','depth'],'Attack':['drop','attack'],'Release':['length','release'],'Shape':['shape','precision'],'Threshold':['key_level','threshold'],'Focus':['highs','mid_side'],'Rate':['rate',None],'Mix':['+mix','mix']},
 search='sidechain, side chain, ducking, pump, pumping, volume shaper, spectral ducking, make room')
tool('gate','Gate',E,'Fx|Dynamics','modes',[('whole','Whole sound','gate','latch'),('spectral','Spectral','spectral-gate','sieve')],{
 'Threshold':['threshold','threshold'],'Range':['range','range'],'Ratio':['ratio','contrast'],'Attack':['attack','attack'],'Hold':['hold',None],'Release':['release','release'],'Low limit':['key_low_cut','low'],'High limit':['key_high_cut','high']},
 search='noise gate, expander, spectral gate, denoise, clean up, scramble')
tool('de-esser','De-Esser',E,'Fx|Dynamics|Vocals','single',[('main','De-Esser','de-esser','hush')],search='deesser, de esser, sibilance, s sounds, vocal')
tool('limiter','Limiter',E,'Fx|Dynamics|Mastering','single',[('main','Limiter','limiter','ceiling')],search='maximizer, maximiser, loudness, true peak, mastering, ceiling')
tool('transient-shaper','Transient Shaper',E,'Fx|Dynamics','single',[('main','Transient Shaper','transients','snap')],search='punch, attack, sustain, envelope shaper, hit')
tool('reverb','Reverb',E,'Fx|Reverb','modes',[('smooth','Smooth','smooth','clearing'),('rooms','Rooms','rooms','places'),('shimmer','Shimmer','shimmer','lantern'),('freeze','Freeze','freeze','stillness')],{
 'Decay':['decay','decay','decay','blur'],'Size':['size','size','size',None],'Type':[None,'place_a','interval',None],'Amount':['early','morph','amount','smear'],'Tone':['~damping','tone','~damping','tilt'],
 'Onset':['pre_delay','pre_delay','swell','fade_in'],'Freeze':['freeze',None,'hold','freeze'],'Mix':['mix']*4},
 search='hall, room, plate, spring, shimmer, freeze, convolution, ambience, space, infinite')
tool('delay','Delay',E,'Fx|Delay','single',[('main','Delay','delay','orchard')],search='echo, dub, ping pong, tape echo, analog delay, repeats')
tool('modulation','Modulation',E,'Fx|Modulation','modes',[('chorus','Chorus','chorus','sway'),('phaser','Phaser','phaser','spiral'),('tremolo','Tremolo','tremolo','tide'),('rotary','Rotary','rotary','whirl'),('drawn','Drawn','drawn','tracer')],{
 'Type':['voice','motion','wave',None,'shape'],'Rate':['rate','rate','rate','speed','free_rate'],'Beat':['beat','beat','beat',None,'length'],'Depth':['depth','depth','depth','tremolo','volume'],
 'Width':['width','spread','pan','spread','spread'],'Colour':['feedback','feedback','shape','balance','filter'],'Tone':['tone','centre','split','tone','closed_at'],'Mix':['mix','mix',None,'mix','mix']},
 window={'tracer':[f'p{i:02}' for i in range(17,33)]},
 search='chorus, ensemble, flanger, phaser, tremolo, auto pan, autopan, rotary, vibrato, volume shaper, trance gate, sidechain shape')
tool('stutter','Stutter',E,'Fx|Modulation','modes',[('repeats','Repeats','repeats','scatter'),('half-time','Half-time','half-time','slowtime')],{
 'Division':['repeat','window'],'Pitch':['pitch','speed'],'Break':['chance','stop'],'Flip':['mutate','reverse'],'Length':['length',None],'Fade':['fade','crossfade'],'Tone':[None,'tone'],'Mix':['mix','mix']},
 search='glitch, beat repeat, half time, tape stop, reverse, buffer, chop, gate')
tool('pitch','Pitch',E,'Fx|Pitch Shift','modes',[('harmony','Harmony','harmony','chorale'),('doubler','Doubler','doubler','twin'),('frequency','Frequency shift','frequency','skew')],{
 'Shift':['voice_1','detune','shift'],'Voices':['voice_2','voices','direction'],'Detail':['key','delay','delay'],'Extra':['voice_3','output','feedback'],'Motion':['humanise','drift','motion'],'Tone':['formant','tone','tone'],'Width':['spread','width','width'],'Mix':['mix']*3},
 search='harmony, harmonies, choir, pitch shifter, doubler, detune, thickener, octave, formant, frequency shifter, ring modulator')
tool('vocoder','Vocoder',E,'Fx|Vocals','single',[('main','Vocoder','vocoder','graft')],search='robot voice, talkbox, cross synthesis, carrier')
tool('resonator','Resonator',E,'Fx|Filter','single',[('main','Resonator','resonator','sympathy')],search='sympathetic, tuned, comb, strings, chord resonance')
tool('granular-fx','Granular FX',E,'Fx|Delay','single',[('main','Granular FX','granular-fx','cloudbank')],search='granular, texture, cloud, freeze, grains')
tool('utility','Utility',E,'Fx|Tools|Spatial','chain',[('low-end','Low end','low-end','footing'),('width','Width','width','breadth'),('level','Level','level','keel')],search='gain, volume, stereo width, widener, mono, balance, low end, sub, phase, polarity',extra=23)
tool('meter','Meter',E,'Fx|Analyzer','modes',[('loudness','Loudness','loudness','plumb'),('reference','Reference','reference','yardstick')],{
 'Listen':['listen','listen'],'Reference':['target','slot'],'Measure':['measure','capture'],'Time':['span','averaging'],'Detail':['slope','smoothing'],'Extra':['peak_limit','match'],'View':['speed','band'],'Level':['trim','reference_trim']},
 search='LUFS, loudness, analyzer, analyser, spectrum, true peak, correlation, reference, compare')

# ---- page 2 of the two large synths: eight 'Detail' knobs, own label in the value text
DETAIL={
 'loom':'warp_type unison detune filter drive key_follow env_position sub',
 'sextet':'op_1 op_2 op_3 op_4 op_5 op_6',
 'bend':'interval detune ring sweep_rise b_offset',
 'compass':'path_time path_mode path_sync wander detune',
 'partials':'formant_depth count bloom',
 'pixel':'echo_time arp_speed twin sweep_time shape_move vibrato_speed hit_shape stepped',
 'mosaic':'snap_time colour drift_rate sub',
 'mist':'shape spray detune interval reverse timing body',
 'hollow':'voices wiring grit loop hold',
 'thicket':'leash graft herd wind_rate calm flare_time root resonance',
 'orbit':'petals stretch angle spin travel_time fall body',
 'weather':'ring drop_notes drop_octave splash gust_speed',
 'tether':'stiffness settle rest_level place path_kind resonance follow spread'}
DETAIL={k:v.split() for k,v in DETAIL.items()}
# same meaning under another id: old id -> shared slot id
ALIAS={'loom':{'spread':'width'},'sextet':{'dynamics':'velocity','mode':'play'},'bend':{'mode':'play'},'partials':{'mode':'play'},'pixel':{'mode':'play'},
 'compass':{'voices':'play'},'mosaic':{'voices':'play'},'thicket':{'voices':'play'},'orbit':{'voices':'play'},
 'rosin':{'spread':'width','dynamics':'velocity'},'wand':{'dynamics':'velocity'}}
T['digital-synth']['window']={'loom':['motion_rate','env_warp'],
 'compass':[f'{c}_{k}' for c in('sw','se','nw','ne') for k in('wave','tune')]+[f'p{i}_{a}' for i in range(1,5) for a in 'xy'],
 'partials':[f'drawn_{i}' for i in range(1,17)]}
T['ducker']['page1']['Mix']=[None,'mix']
T['eq']['window']={'contour':[f'b{i}_{k}' for i in range(5,9) for k in('dyn','thresh','place')],'balm':['mix']}
# Max for Live: folder -> (new folder, name, merged into which folder or None, tool or None)
M={}
for l in '''hearth_m string-machine-lite|String Machine Lite|string-machine
nettle_m synth-lite|Synth Lite|synth
bend_m digital-synth-lite|Digital Synth Lite|digital-synth
hollow_m texture-synth-lite|Texture Synth Lite|texture-synth
weather_m >hollow_m
anvil_m bells-mallets-lite|Bells & Mallets Lite|bells-mallets
thud_m kick-lite|Kick Lite|kick
rudiment_m drum-kit-lite|Drum Kit Lite|drum-kit
tine_m electric-piano-lite|Electric Piano Lite|electric-piano
ebb delay-lite|Delay Lite|delay
skew_m >ebb
clearing_m reverb-lite|Reverb Lite|reverb
pump_m ducker-lite|Ducker Lite|ducker
ember_m drive-lite|Drive Lite|drive
keepsake_m >ember_m
cloud_m granular-fx-lite|Granular FX Lite|granular-fx
spiral_m modulation-lite|Modulation Lite|modulation
steps_m >spiral_m
sympathy_m resonator-lite|Resonator Lite|resonator
snap_m transient-shaper-lite|Transient Shaper Lite|transient-shaper
gridwork step-sequencer|Step Sequencer|
patternarp arpeggiator|Arpeggiator|
deja random-melody|Random Melody|
condition chance|Chance|
onekey chords|Chords|
roots >onekey
strum strummer|Strummer|
echoes note-echo|Note Echo|
hocket note-splitter|Note Splitter|
dig pad-pressure|Pad Pressure|
lens camera-control|Camera Control|
progress chord-progression|Chord Progression|
hook melody|Melody|
acidline bassline|Bassline|
walker >acidline
beatmap drum-pattern|Drum Pattern|
spokes euclidean-rhythm|Euclidean Rhythm|
automaton evolving-pattern|Evolving Pattern|
pocket groove|Groove|
ghost ghost-notes|Ghost Notes|
doctor note-repair|Note Repair|
voicelead voice-leading|Voice Leading|
mutate variation|Variation|
learner >mutate
motif motif|Motif|
remap key-and-scale|Key & Scale|
bridge agent-access|Agent Access|'''.splitlines():
    k,r=l.split(' ',1)
    M[k]=r[1:] if r[0]=='>' else tuple(r.split('|'))
