# Page 1 and page 2 by hand; the rest is laid out by layout.py.  '-' idle, '+' planned (the sweep adds the control), '~' runs backwards
P12={}
def t(slug,p1,p2='',more='',order='',names=None): P12[slug]=dict(p1=p1,p2=p2,more=more,order=order.split(),names=names or {})
t('synth','''Cutoff|cutoff cutoff tone
Resonance|resonance resonance voice
Filter env|env env vowel
Attack|attack decay attack
Release|release release release
Detune|detune wave double
Drive|drive drive air
Width|width accent room''','''Glide|glide slide_time glide
Sustain|sustain sustain -
Vibrato|- - vibrato
Sub|sub sub -
Level|level level level
Velocity|velocity - dynamics
Tune|tune tune tune''',names={'filter_attack':'Filter attack','filter_decay':'Filter decay','filter_sustain':'Filter sustain','decay':'Amp decay','mix':'Osc balance'})
DS=1
t('digital-synth','''Source|table voice shape_a waves morph voice engine
Shape|position harmonics blend x odd_even shape structure
Brightness|cutoff brightness distortion cutoff tilt tone brightness
Edge|resonance feedback resonance resonance formant bits texture
Pluck|filter_env fade sweep filter_env fade sweep snap
Warp|warp clang shape_b y stretch arp scatter
Motion|motion length sweep_time path drift vibrato drift
Space|space chorus chorus space blur echo space''','''Attack|=attack
Decay|=decay
Sustain|=sustain
Release|=release
Glide|=glide
Velocity|velocity dynamics velocity velocity velocity - velocity
Play|- mode mode voices mode mode voices''','DETAIL',names={})
t('texture-synth','''Source|source voicing interval terrain surface rest
Shape|position shape edge east focus path
Texture|size feedback bite size wind hammer
Amount|density detune branch loops density tension
Tone|tone tone cutoff ~erosion colour cutoff
Motion|wander drift wind travel gusts motion
Extra|sparkle cross flare north rain wind
Space|space space space space space room''','''Attack|=attack
Decay|=decay
Sustain|=sustain
Release|=release
Velocity|=velocity
Glide|=glide
Space decay|=space_decay''','DETAIL')
t('strings','''Bite|bite pick
Position|position place
String|string tone
Force|force decay
Vibrato|vibrato buzz
Ensemble|players sympathy
Release|release release
Space|room room''','''Bow speed|speed -
Attack|attack -
Body|body box
Course detune|- course
Width|spread width
Velocity|dynamics velocity
Level|level level''',names={'halo':'Sympathy ring','size':'Body size','low':'Lowest note'})
t('bells-mallets','''Material|shape bowl
Hardness|hardness mallet
Brightness|bright overtones
Ring|decay ring
Hit|position strike
Rub|bow rub
Character|string beat
Space|room space''','''Release|release -
Damp|- damp
Box|box -
Build|- build
Width|width width
Velocity|velocity velocity
Level|level level''',names={'strike':'Hit level','room_time':'Room time'})
t('drive','''Drive|drive drive drive drive
Character|character speed bits knee
Tone|tone ~bias tone low_guard
Movement|dynamics wow wobble -
Texture|bias flutter age -
Noise|focus hiss noise -
Output|output output level output
Mix|mix mix mix mix''','''Ceiling|- - - ceiling
Tape type|- tape - -
Head bump|- bump - -
Small room|- - space -
Drop-outs|- - dropouts -
Clean below|clean_below - - -
Level match|match - - match''',names={'age':'Tape wear','drive_kind':'Drive type','noise_kind':'Noise type','space_kind':'Room type','seconds':'Room length','wobble_rate':'Wobble rate','smooth':'Bit smooth','follow':'Noise follows'})
t('compressor','''Threshold|threshold up target
Amount|ratio depth amount
Attack|attack - -
Release|release time speed
Character|character high_tame breaths
Range|range down range
Output|output output output
Mix|mix mix -''','''Key low cut|low_cut - -
Knee|knee - -
Look ahead|lookahead - lookahead
Noise guard|- noise_guard -
Listens over|- - window
Rest below|- - gate
Level match|level_match level_match -''',names={'colour':'Colour'})
t('ducker','''Amount|amount depth
Attack|drop attack
Hold|hold -
Release|length release
Shape|shape precision
Threshold|key_level threshold
Trigger|trigger -
Output|+ output''','''Rate|rate -
Low limit|- low
High limit|- high
Resolution|- resolution
Mix|- mix
Free time|free_time -
Listen|- listen''')
t('gate','''Threshold|threshold threshold
Range|range range
Ratio|ratio contrast
Attack|attack attack
Hold|hold -
Release|release release
Smooth|hysteresis smooth
Low limit|key_low_cut low''','''Look ahead|lookahead -
Resolution|- resolution
High limit|key_high_cut high
Tilt|- tilt
Listen|listen -
Mix|- mix
Output|+ output''')
t('reverb','''Decay|decay decay decay blur
Size|size size size smear
Type|- place_a interval -
Character|early morph amount drift
Tone|~damping tone ~damping tilt
Low cut|low_cut low_cut low_cut low
Duck|duck duck duck -
Mix|mix mix mix mix''','''Freeze|freeze - hold freeze
Pre-delay|pre_delay pre_delay - -
Swell|- - swell fade_in
Motion|motion - motion -
High cut|high_cut - - high
Width|width width - spread
Output|+ + + output''',names={'place_b':'Second place','duck_return':'Duck return','bass':'Bass length','reverse':'Backwards'})
t('modulation','''Type|voice motion wave - shape
Rate|rate rate rate speed free_rate
Beat|beat beat beat - length
Depth|depth depth depth ~distance volume
Width|width spread pan spread spread
Colour|feedback feedback shape drive filter
Tone|tone centre split tone closed_at
Mix|mix mix - mix mix''','''Stages|- stages - - -
Delay|delay - - - -
Harmonic|- - harmonic - -
Balance|- - - balance -
Smooth|- - - - smooth
Keep below|keep_below keep_below - - keep_below
Level|level level level output level''',names={'filter_type':'Filter type','drive':'Line drive','pan':'Line pan','tremolo':'Loudness swing','box':'Reflections','join':'Join points'})
t('stutter','''Division|repeat window
Pitch|pitch speed
Chance|chance -
Length|length -
Fade|fade crossfade
Low bypass|low_bypass low_bypass
Tone|- tone
Mix|mix mix''','''Stop|- stop
Reverse|- reverse
Smooth|smooth -
Variation|variation -
Mutate|mutate -
Stop time|- stop_time
Output|+ +''')
t('pitch','''Shift|voice_1 detune shift
Voices|voice_2 voices feedback
Key|key - -
Delay|- delay delay
Motion|humanise drift motion
Tone|formant tone tone
Width|spread width width
Mix|mix mix mix''','''Scale|scale - -
Voice 3|voice_3 - -
Direction|- - direction
Low bypass|- keep_below low_bypass
Breath|breath - -
Glide|glide - -
Output|+ output +''',names={'lean':'Tuning'})
t('meter','''Listen|listen listen
Compare with|target slot
Averaging|speed averaging
Spectrum|slope smoothing
Time span|span -
Band|- band
Capture|- capture
Trim|trim reference_trim''','''Peak limit|peak_limit -
Tolerance|tolerance -
Measure|measure -
Fresh on play|restart_on_play -
Level match|- match
Channel|- channel
Capture from|- capture_from''')
# single tools whose order changes: first ids in order, the rest follows as in the old plugin
FIRST={
 'electric-piano':'type hardness offset tone decay bell drive tremolo MODE distance speaker room rate stereo release level',
 'organ':'rotor percussion click vibrato drive mic_distance level bar_16 bar_5_1_3 bar_8 bar_4 bar_2_2_3 bar_2 bar_1_3_5 bar_1_1_3 bar_1',
 'groovebox':'engine tone shape motion tail space swing level mode rate length scale',
 'delay':'time feedback character tone diffuse wobble duck mix MODE ping_pong low_cut drive free free_time reverse slide tap_1 tap_2 tap_3 tap_4 tap_5 tap_6 tap_7 tap_8 steps duck_return +output',
 'vocoder':'bands formant attack release carrier chord noise mix',
}
PLANNED_OUTPUT={'vocoder','de-esser','granular-fx'}
SNAMES={'groovebox':{'mode':'Sequencer'},'electric-piano':{'offset':'Pickup','distance':'Pickup distance'},'limiter':{'clip':'Clipping'},'de-esser':{'mode':'Turns down'}}
O={
'synth':'press_to press slide_to slide key_follow accent_from hand lift wave_1 wave_2 pitch_2 mix pulse_width pulse_motion snap root filter_type filter_attack filter_decay filter_sustain scale lowest octaves harmony decay voices drift sync cross_mod pitch_sweep looseness vibrato_rate noise',
'digital-synth':'press_to press slide_to slide tune octave width level ratio_1 ratio_2 ratio_3 ratio_4 ratio_5 ratio_6',
'strings':'press_to press slide_to slide looseness rosin twang scale size glide play tremolo tune halo root low vibrato_rate vibrato_after',
'bells-mallets':'press_to press slide_to slide scrape grit edge swirl room_time box_tone rise strike tune water turn space_decay stretch',
'drive':'clean_above age wow_rate flutter_rate space_kind noise_kind quality strict azimuth seconds wobble_kind wobble_rate drive_kind bits_style spread guard_below smooth follow listen',
'compressor':'low_split high_split low_level mid_level high_level colour listen moves low_ceiling mid_ceiling high_ceiling low_floor mid_floor high_floor key follow auto_release detector link',
'reverb':'duck_return damp_from decay_lock place_b treble climb second blend bass_decay duck_focus bass build cut_off reverse detune',
'modulation':'grit hiss env peak ramp box resonance filter_type flip env_speed lean drift horn_fast drum_fast horn_slow drive touch drum_slow crossover doppler tremolo points join run '+' '.join(f'p{i:02}' for i in range(1,17))+' keep_loudness offset pan once sensitivity swing',
'stutter':'start_time auto_stop snap glide steps step_size seed swing '+' '.join(f'{k}_{i}' for k in('fx','amount') for i in range(1,17))+' join restart',
'pitch':'level_1 level_2 level_3 tune lean mono_proof lfo_rate lfo_shape formant_follow range follow delay_sync delay_first',
}
for k,v in O.items(): P12[k]['order']=v.split()
P12['digital-synth']['names'].update({'width':'Width'})
FIRST['electric-piano']+=' press_to press slide_to slide action tune chorus velocity wear'
FIRST['organ']+=' press_to press slide_to slide brilliance perc_tone perc_decay leakage'
