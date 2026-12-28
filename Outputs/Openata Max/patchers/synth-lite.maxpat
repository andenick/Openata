{
	"patcher": {
		"fileversion": 1,
		"appversion": {
			"major": 9,
			"minor": 1,
			"revision": 5,
			"architecture": "x64",
			"modernui": 1
		},
		"classnamespace": "box",
		"rect": [
			100,
			100,
			1500,
			800
		],
		"openrect": [
			0,
			0,
			1742,
			169
		],
		"openrectmode": 0,
		"bglocked": 0,
		"openinpresentation": 1,
		"default_fontsize": 10,
		"default_fontface": 0,
		"default_fontname": "Ableton Sans Medium",
		"gridonopen": 1,
		"gridsize": [
			8,
			8
		],
		"gridsnaponopen": 1,
		"boxanimatetime": 500,
		"devicewidth": 1742,
		"integercoordinates": 1,
		"description": "An analogue-style synth for chords, leads and basses that needs no computer beside a Push. Every finger bends, opens or shakes its own note of a chord.",
		"digest": "An analogue-style synth for chords, leads and basses that needs no computer beside a Push. Every finger bends, opens or shakes its own note of a chord.",
		"tags": "Common Tone Synth",
		"boxes": [
			{
				"box": {
					"id": "obj-1",
					"maxclass": "comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						20,
						10,
						700,
						20
					],
					"text": "Openata Synth Lite, Common Tone. An analogue-style synth for chords, leads and basses that needs no computer beside a Push. Every finger bends, opens or shakes its own note of a chord. MIT OR Apache-2.0."
				}
			},
			{
				"box": {
					"id": "obj-2",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"bang",
						"int",
						"int"
					],
					"patching_rect": [
						20,
						40,
						117,
						22
					],
					"text": "live.thisdevice"
				}
			},
			{
				"box": {
					"id": "obj-3",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						160,
						40,
						82,
						22
					],
					"text": "live.banks"
				}
			},
			{
				"box": {
					"id": "obj-4",
					"maxclass": "v8ui",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1000,
						700,
						200,
						100
					],
					"border": 0,
					"filename": "ct-synth_lite-display-0ef8ae8b.js",
					"ignoreclick": 1,
					"parameter_enable": 0,
					"varname": "display",
					"embed": 0,
					"textfile": {
						"filename": "ct-synth_lite-display-0ef8ae8b.js",
						"flags": 0,
						"embed": 0,
						"autowatch": 1
					},
					"presentation": 1,
					"presentation_rect": [
						6,
						6,
						250,
						157
					]
				}
			},
			{
				"box": {
					"id": "obj-5",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						475,
						96,
						22
					],
					"text": "prepend midi"
				}
			},
			{
				"box": {
					"id": "obj-6",
					"maxclass": "v8.codebox",
					"numinlets": 1,
					"numoutlets": 6,
					"outlettype": [
						"",
						"",
						"",
						"",
						"",
						""
					],
					"patching_rect": [
						20,
						510,
						420,
						120
					],
					"code": "// Openata Synth Lite, Common Tone. MIT OR Apache-2.0. Built from Technical/m4l; edit the source there, not here.\nvar P = {\"pads\":0,\"keys\":0,\"brass\":0,\"leads\":0,\"basses\":0,\"plucks\":0,\"cutoff\":700,\"resonance\":16,\"filter_env\":40,\"attack\":12,\"release\":600,\"detune\":10,\"drive\":6,\"width\":70,\"wave_1\":0,\"wave_2\":2,\"balance\":50,\"pitch_2\":0,\"pulse_width\":50,\"pulse_motion\":35,\"sub_osc\":0,\"hiss\":0,\"slope\":0,\"key_follow\":45,\"filter_attack\":8,\"filter_decay\":1500,\"filter_sustain\":30,\"decay\":2500,\"sustain\":75,\"touch\":55,\"vibrato\":0,\"vibrato_rate\":5.2,\"lfo_filter\":0,\"wobble\":0,\"wobble_to\":0,\"wobble_shape\":0,\"wobble_sync\":0,\"wobble_rate\":4,\"glide\":0,\"tune\":0,\"drift\":25,\"chorus\":20,\"echo\":0,\"echo_time\":3,\"room\":15,\"level\":-2,\"rest\":100,\"press_to\":2,\"press_amt\":45,\"press_curve\":0,\"slide_to\":5,\"slide_amt\":80,\"slide_curve\":0,\"side_to\":1,\"side_amt\":100,\"strip_to\":1,\"strip_amt\":100,\"wheel_to\":4,\"wheel_amt\":80,\"chord\":0,\"spread\":0,\"strum\":0,\"mode\":0,\"priority\":0,\"tempo\":120};\nvar VOICE = {\"cutoff\":1,\"resonance\":1,\"filter_env\":1,\"attack\":1,\"release\":1,\"detune\":1,\"drive\":1,\"width\":1,\"wave_1\":1,\"wave_2\":1,\"balance\":1,\"pitch_2\":1,\"pulse_width\":1,\"pulse_motion\":1,\"sub_osc\":1,\"hiss\":1,\"slope\":1,\"key_follow\":1,\"filter_attack\":1,\"filter_decay\":1,\"filter_sustain\":1,\"decay\":1,\"sustain\":1,\"touch\":1,\"vibrato\":1,\"vibrato_rate\":1,\"lfo_filter\":1,\"wobble_to\":1,\"glide\":1,\"tune\":1,\"drift\":1,\"rest\":1,\"mode\":1,\"bright\":1,\"swell\":1,\"shake\":1,\"peak\":1,\"apart\":1,\"thin\":1,\"bite\":1,\"ring\":1,\"pitch\":1}, SHARED = {\"wobble\":1,\"wobble_shape\":1,\"wobble_sync\":1,\"wobble_rate\":1,\"deep\":1,\"tempo\":1}, BUS = {\"chorus\":1,\"echo\":1,\"echo_time\":1,\"room\":1,\"level\":1,\"tempo\":1}, VOICES = 24;\nvar PLAY = {\"goals\":[\"bright\",\"swell\",\"shake\",\"peak\",\"apart\",\"thin\",\"bite\",\"deep\",\"ring\"],\"all\":[0,0,0,0,0,0,0,1,0],\"pitch\":\"bend\",\"raw\":[],\"sources\":[],\"menu\":[1,1,1,1,1,0],\"bends\":[1,1,0,0,0,0],\"to\":[2,5,1,1,4,0],\"amount\":[45,80,100,100,80,0],\"curve\":[0,0,0,0,0,0],\"route\":{\"press_to\":1,\"press_amt\":1,\"press_curve\":1,\"slide_to\":1,\"slide_amt\":1,\"slide_curve\":1,\"side_to\":1,\"side_amt\":1,\"strip_to\":1,\"strip_amt\":1,\"wheel_to\":1,\"wheel_amt\":1},\"landing\":1,\"ring\":0,\"stores\":1,\"chords\":[[0],[0,12],[0,7],[0,7,12],[0,4,7],[0,3,7],[0,2,7],[0,5,7],[0,3,6],[0,4,8],[0,4,7,9],[0,3,7,9],[0,4,7,11],[0,3,7,10],[0,4,7,10],[0,4,7,11,14],[0,3,7,10,14],[0,4,7,10,14]]};\nvar SOUND = [\"cutoff\",\"resonance\",\"filter_env\",\"attack\",\"release\",\"detune\",\"drive\",\"width\",\"wave_1\",\"wave_2\",\"balance\",\"pitch_2\",\"pulse_width\",\"pulse_motion\",\"sub_osc\",\"hiss\",\"slope\",\"key_follow\",\"filter_attack\",\"filter_decay\",\"filter_sustain\",\"decay\",\"sustain\",\"touch\",\"vibrato\",\"vibrato_rate\",\"lfo_filter\",\"wobble\",\"wobble_to\",\"wobble_shape\",\"wobble_sync\",\"wobble_rate\",\"glide\",\"tune\",\"drift\",\"chorus\",\"echo\",\"echo_time\",\"room\",\"level\",\"rest\",\"press_to\",\"press_amt\",\"press_curve\",\"slide_to\",\"slide_amt\",\"slide_curve\",\"side_to\",\"side_amt\",\"strip_to\",\"strip_amt\",\"wheel_to\",\"wheel_amt\",\"mode\",\"priority\"], PRESETS = {\"pads\":[[360,10,10,480,3600,13,4,100,3,1,55,0,50,60,0,0,0,35,700,3000,50,2500,100,55,0,5.2,0,0,0,0,0,4,0,0,25,45,0,3,35,-2,100,2,55,0,7,70,0,1,100,1,100,4,40,0,0],[2600,24,-8,260,2400,9,2,95,1,1,45,12,30,80,0,22,1,70,8,1500,30,2500,95,55,0,5.2,0,0,0,0,0,4,0,0,25,40,0,3,30,-0.8,55,3,50,20,5,90,0,1,100,1,100,2,60,0,0],[300,16,50,180,2200,12,8,90,0,0,50,0,50,35,0,0,0,40,420,12000,5,2500,90,55,0,5.2,0,0,0,0,0,4,0,0,45,25,0,3,25,0.4,100,2,45,0,6,60,0,1,100,1,100,4,50,0,0],[700,5,8,340,2800,6,0,80,3,3,42,7,50,35,0,20,1,45,8,1500,60,2500,100,55,0,5.2,0,0,0,0,0,4,0,0,50,35,0,3,40,-4.2,100,4,50,0,2,70,0,1,100,1,100,3,40,0,0],[700,16,20,40,1500,13,5,100,2,2,50,0,50,60,0,15,1,45,8,1500,80,2500,100,55,0,5.2,0,0,0,0,0,4,0,0,25,40,0,3,30,-2.9,30,3,95,0,2,80,0,1,100,1,100,4,60,0,0],[650,30,5,300,2000,14,6,90,0,2,50,0,50,35,0,0,0,45,8,1500,30,2500,100,55,0,5.2,0,45,0,0,2,4,0,0,25,30,0,3,30,-2.6,100,9,50,0,5,90,0,1,100,1,100,2,50,0,0],[1300,14,0,20,900,11,7,85,0,0,40,-12,50,35,0,0,0,45,8,1500,30,2500,100,55,0,5.2,0,95,1,1,4,4,0,0,25,20,22,3,20,-1.8,100,2,60,0,7,70,0,1,100,1,100,9,-60,0,0],[2200,35,10,600,4000,8,2,100,3,0,35,12,50,35,0,0,0,45,8,1500,30,2500,100,55,0,0.25,40,0,0,0,0,4,0,0,60,50,20,5,45,-1,100,5,45,0,2,60,0,2,50,1,100,3,40,0,0]],\"keys\":[[900,5,36,1,320,4,9,55,3,3,14,24,50,35,0,0,1,60,0.3,900,10,6500,0,85,0,5.2,0,0,1,0,0,5,0,0,25,25,0,3,15,0.9,100,4,70,0,2,60,0,1,100,1,100,9,60,0,0],[4200,5,0,1.5,45,2,8,35,1,3,40,19,50,0,40,0,0,30,8,1500,30,100,100,15,0,5.2,0,0,1,0,0,6.2,0,0,12,20,0,3,10,-5.5,100,2,35,0,7,70,0,1,100,1,100,9,45,0,0],[850,42,42,0.4,70,3,12,30,1,1,50,0,14,5,0,0,1,60,0.3,650,15,2800,25,80,0,5.2,0,0,0,0,0,4,0,0,15,8,0,3,8,2.3,100,7,60,0,2,60,0,1,100,1,100,5,70,0,0],[640,34,48,0.6,180,9,10,60,1,1,35,12,50,0,0,0,0,45,0.5,700,8,1900,35,40,0,5.2,0,0,0,0,0,4,0,0,25,15,18,3,18,2.2,100,2,65,0,7,65,0,1,100,1,100,5,70,0,0],[620,6,34,1.5,420,5,5,50,1,3,55,0,50,10,0,0,0,70,0.3,1300,12,7000,5,80,0,5.2,0,0,0,0,0,4,0,0,25,12,0,3,22,0.5,100,2,40,0,7,60,0,1,100,1,100,4,40,0,0],[3200,16,4,35,380,3,1,70,3,1,30,12,40,0,22,18,0,40,8,1500,30,2500,100,20,0,5.2,0,0,0,0,0,4,0,0,30,18,0,3,60,-4.4,70,3,50,0,2,60,0,1,100,1,100,4,25,0,0],[800,12,24,3,500,16,13,60,3,2,35,0,50,35,0,20,0,45,1,1200,25,5000,30,60,14,0.8,0,0,0,0,0,4,0,0,75,35,0,3,15,0.5,100,4,70,0,2,60,0,1,100,1,100,6,60,0,0],[5000,3,10,0.8,1200,3,0,75,3,3,8,36,50,35,0,0,1,30,0.3,600,20,9000,0,75,0,5.2,0,0,0,0,0,4,0,0,25,30,0,3,35,-1.8,100,4,40,0,7,60,0,1,100,1,100,3,-50,0,0]],\"brass\":[[430,10,50,22,260,9,9,75,0,0,50,0,50,35,0,0,1,45,55,1600,45,2500,85,55,0,5.2,0,0,0,0,0,4,0,0,25,15,0,3,20,-1.1,100,2,50,0,5,80,0,1,100,1,100,4,55,0,0],[420,14,58,2,150,10,11,70,0,2,50,0,50,35,0,0,1,45,9,1500,8,1900,25,70,0,5.2,0,0,0,0,0,4,0,0,25,12,0,3,15,2.4,100,2,45,0,5,90,0,1,100,1,100,4,60,0,0],[330,6,30,90,700,6,5,65,0,3,45,0,50,35,0,0,0,45,160,3000,60,2500,90,75,0,5.2,0,0,0,0,0,4,0,0,25,10,0,3,60,-0.9,55,3,55,-20,2,60,0,1,100,1,100,4,40,0,0],[700,18,50,8,180,7,12,80,0,1,36,12,35,20,0,0,1,45,28,900,55,2500,90,60,8,5.2,0,0,0,0,0,4,0,0,25,10,0,3,25,-2.1,100,4,80,0,2,70,0,1,100,1,100,7,65,0,0],[2600,8,12,420,1700,14,3,100,1,1,50,0,50,80,0,0,1,45,900,1500,30,2500,100,55,0,5.2,0,0,0,0,0,4,0,0,45,45,0,3,30,-4.2,100,2,40,0,7,70,0,1,100,1,100,4,45,0,0],[3400,0,0,90,900,0,0,40,0,0,35,12,50,35,0,0,1,20,8,1500,30,2500,100,10,0,5.2,0,0,0,0,0,4,0,0,10,100,0,3,20,-3.1,70,3,50,0,2,70,0,1,100,1,100,4,40,0,0],[480,20,18,130,420,11,10,60,0,0,50,0,50,35,12,12,0,45,120,2500,60,2500,95,55,9,4.8,0,0,0,0,0,4,0,0,25,12,0,3,35,-1,100,8,55,0,2,60,0,1,100,1,100,4,60,0,0],[1700,52,20,260,1300,8,2,95,2,0,40,12,20,50,0,18,0,80,500,1500,60,2500,100,55,0,5.2,0,0,0,0,0,4,0,0,25,35,0,3,45,-2.3,100,4,60,0,7,70,0,2,60,1,100,2,50,0,0]],\"leads\":[[2600,14,24,2,160,9,9,70,0,0,50,0,50,35,0,0,0,45,1,1200,40,2500,95,55,0,5.2,0,0,0,0,0,4,60,0,25,18,18,3,15,5,100,4,80,0,2,60,0,1,100,1,100,4,70,2,0],[1500,14,16,14,140,10,5,70,1,2,0,0,50,0,0,12,0,70,8,1500,60,2500,100,55,0,5.2,0,0,0,0,0,4,45,0,25,20,0,3,25,2.3,100,2,50,0,7,60,0,1,100,1,100,4,60,2,0],[523.25,100,0,18,220,10,0,70,3,2,0,0,50,35,0,0,0,100,8,1500,30,2500,100,30,10,5.2,0,0,0,0,0,4,90,0,0,20,15,4,35,-2.6,100,4,70,0,3,90,0,1,100,1,100,4,60,2,0],[750,26,28,3,130,13,12,70,2,0,50,0,50,35,25,0,0,45,3,900,45,2500,100,55,0,5.2,0,0,0,0,0,4,55,0,25,10,0,3,14,3.4,100,8,80,0,2,70,0,1,100,1,100,4,80,2,0],[1500,38,18,10,110,5,10,70,1,1,35,12,12,8,0,0,0,60,8,1500,70,2500,100,55,12,5.8,0,0,0,0,0,4,35,0,25,20,0,3,20,3.7,100,7,70,0,2,60,0,1,100,1,100,4,60,2,0],[1000,20,14,28,170,10,1,70,3,1,0,0,50,0,0,30,0,90,20,300,50,2500,95,55,0,6,0,0,0,0,0,4,30,0,25,20,0,3,40,4,100,4,100,0,2,80,0,1,100,1,100,3,-60,2,0],[1800,16,30,1,120,5,14,70,0,0,45,7,50,35,0,0,0,45,1,800,30,2500,90,55,0,5.2,0,0,0,0,0,4,25,0,25,22,0,3,15,4.9,100,2,60,0,5,80,0,1,100,1,100,4,70,1,0],[1700,18,26,5,260,8,8,60,0,1,50,0,50,20,0,0,0,45,4,1500,45,2500,90,55,0,5.2,0,0,0,0,4,4,0,0,25,15,15,2,20,-2.6,100,4,90,0,2,80,0,1,100,1,100,9,60,0,0]],\"basses\":[[170,26,46,0.5,90,6,10,0,0,1,50,0,50,0,55,0,0,30,0.3,420,12,2500,85,60,0,5.2,0,0,0,0,4,4,0,0,25,0,0,3,0,5.6,100,2,55,0,5,80,0,1,100,1,100,9,60,2,0],[300,5,40,1,120,10,5,0,3,2,0,0,50,35,14,0,0,70,0.3,240,12,2500,95,35,0,5.2,0,0,0,0,0,4,30,0,5,0,0,3,0,5.9,100,8,60,0,7,70,0,1,100,1,100,2,60,2,0],[300,48,54,0.8,80,2,9,0,1,3,50,0,38,0,0,0,0,40,4,620,0,2600,62,70,0,5.2,0,0,0,0,0,4,0,0,25,0,0,3,0,9.3,100,5,60,0,2,60,0,1,100,1,100,2,50,1,0],[280,84,52,0.5,60,10,13,0,0,2,0,0,50,35,0,0,0,25,0.3,1300,0,2500,80,85,0,5.2,0,0,0,0,0,4,70,0,10,0,0,3,0,8.1,100,2,45,0,7,70,0,1,100,1,100,8,60,2,0],[520,12,8,4,110,34,14,0,0,0,50,0,50,35,30,0,0,35,8,1500,30,2500,100,55,0,5.2,0,0,0,0,3,4,40,0,20,12,0,3,0,6.9,100,6,60,0,2,60,0,1,100,1,100,9,80,2,0],[260,42,4,2,90,12,15,0,2,2,50,0,50,0,50,0,0,20,8,1500,30,2500,100,55,0,5.2,0,8,0,0,4,4,35,0,25,8,0,3,0,5,100,9,75,0,7,70,0,1,100,1,100,2,50,2,0],[520,32,46,0.4,50,4,12,0,1,0,35,0,28,0,20,0,0,45,0.3,420,14,1300,45,75,0,5.2,0,0,0,0,0,4,0,0,25,0,0,3,0,10.6,100,7,60,0,2,70,0,1,100,1,100,5,60,1,0],[300,30,14,60,900,14,11,0,3,0,45,0,50,35,45,0,0,45,180,4000,50,2500,100,55,0,0.3,22,0,0,0,0,4,160,0,35,15,0,3,10,8.4,100,2,60,0,5,95,0,2,60,1,100,4,30,2,0]],\"plucks\":[[700,30,48,0.4,700,4,3,95,3,1,30,12,50,0,0,0,1,70,0.3,420,0,1500,0,55,0,5.2,0,0,0,0,0,4,0,0,25,20,30,3,40,1.6,100,4,50,0,2,90,0,1,100,1,100,10,70,0,0],[560,12,42,0.4,90,5,9,55,0,1,40,0,30,0,0,0,0,60,0.3,380,0,1000,0,75,0,5.2,0,0,0,0,0,4,0,0,25,8,0,3,14,6.6,100,2,60,0,7,90,0,1,100,1,100,2,70,0,0],[600,24,50,0.5,350,7,6,90,1,0,35,12,35,20,0,0,0,45,0.3,500,4,1600,0,55,0,5.2,0,0,0,0,0,4,0,0,25,18,50,3,22,3,100,10,65,0,2,85,0,1,100,1,100,7,95,0,0],[900,6,26,0.6,2600,3,2,100,3,3,22,12,50,35,0,0,1,70,0.3,700,8,4200,0,80,0,5.2,0,0,0,0,0,4,0,0,25,14,0,3,42,-1.1,100,4,45,0,2,60,0,1,100,1,100,3,-50,0,0],[620,16,62,0.4,420,17,9,100,0,0,50,0,50,35,0,0,0,45,0.3,620,6,1700,12,55,0,5.2,0,0,0,0,0,4,0,0,25,35,25,3,35,4.2,100,2,70,0,6,70,0,1,100,1,100,5,90,0,0],[650,34,44,0.3,120,0,8,70,3,3,28,19,50,35,0,30,0,80,0.3,170,0,900,0,85,0,5.2,0,0,0,0,0,4,0,0,25,0,0,3,18,7.6,100,10,80,0,2,100,0,1,100,1,100,4,90,0,0],[900,62,30,0.3,240,6,2,100,1,1,30,24,18,30,0,0,0,50,0.3,240,0,850,0,55,0,5.2,0,35,0,3,6,4,0,0,70,10,24,1,30,4.1,100,10,90,0,2,90,0,1,100,1,100,9,80,0,0],[900,8,30,0.6,500,10,7,85,0,2,50,0,50,70,0,0,0,45,0.4,700,10,2200,22,55,0,5.2,0,0,0,0,0,4,0,0,25,25,16,4,30,2.4,55,3,60,0,2,70,0,1,100,1,100,4,60,0,0]]};\n// Voices and fingers of an instrument that has play=Play(...) in device.py. Every note gets a voice, every finger reaches its own notes only,\n// and every way to move a finger, the touch strip or a wheel can be led to a part of the sound. DEVICE_GUIDE.md, \"Notes and fingers\".\n//\n// The builder writes above this: P (controls), VOICES, VOICE, SHARED, BUS (which gen~ knows which name), PLAY, SOUND and PRESETS.\n// The device may add: struck(voice) after a key went down, moved() after anything else that fingers and pedals do, changed(id, value), and\n// loud(voice), a guess in dB of how loud a voice still is. Names that end in _ are private.\n//\n// With MPE a note has a channel of its own or shares one, and the first channel speaks for all notes (MPE specification RP-053, 2018; MIDI 1.0,\n// 1996). Without it everything comes on one channel. Max runs this in its MIDI thread, so playing makes no new objects: all lists are made here.\n// Outlets: 0 poly~, 1 gen~ behind it, 2 controls (\"set\" only), 3 display, 4 gen~ before it, 5 the pipe that holds strummed notes back.\ninlets = 1; outlets = 6;\nvar PRESS = 0, SLIDE = 1, SIDE = 2, STRIP = 3, WHEEL = 4, LIFT = 5, SOURCE_ = [\"press\", \"slide\", \"side\", \"strip\", \"wheel\", \"lift\"];\nvar OFF = 0, PITCH = 1;                                                             // the first two goals of every menu; then come those of PLAY\nvar WIDE = 2;                                                                       // semitones left or right that count as a full move when they do not bend the pitch\nvar ready = false, awake = true, status_ = 0, first_ = -1, order_ = 0, mode_ = P.mode || 0, wheel = 0, pedal = false, middle_ = false, aimed_ = -1, low_ = 15, high_ = 0;\n\nfunction list_(n, v) { var a = [], i; for (i = 0; i < n; i++) a.push(v); return a; }\nfunction fill_(a, v) { for (var i = 0; i < a.length; i++) a[i] = v; }\nfunction reals_(n) { var a = list_(n, 0.5); fill_(a, 0); return a; }                // begun with 0.5, so that the engine makes room for fractions at once\n// One number for each voice. stateOf: 0 let go, 1 a finger holds it, 2 only a pedal holds it. The voices of a chord on one key share keyOf.\nvar stateOf = list_(VOICES, 0), pitchOf = list_(VOICES, -1), keyOf = list_(VOICES, -1), channelOf = list_(VOICES, 0), velocityOf = list_(VOICES, 0), timeOf = reals_(VOICES);\nvar orderOf = list_(VOICES, 0), caughtOf = list_(VOICES, 0), pressOf = reals_(VOICES), slideOf = reals_(VOICES);\nvar ownPress_ = reals_(VOICES), ownSlide_ = reals_(VOICES), ownBend_ = reals_(VOICES), landed_ = reals_(VOICES), lift_ = reals_(VOICES), off_ = reals_(VOICES);\n// One for each channel (bend from -1 to 1, range in semitones), and pressure for each key of each channel.\nvar chPress_ = reals_(16), chSlide_ = reals_(16), chBend_ = reals_(16), range_ = reals_(16), master_ = list_(16, 0), rpn_ = list_(16, 16383), keyPress_ = reals_(2048);\n// The keys that are down, oldest first.\nvar HELD_ = 128, held = 0, heldKey = list_(HELD_, 0), heldChannel = list_(HELD_, 0), heldVelocity = list_(HELD_, 0);\n// Strummed notes that wait. live: 1 the key is down, 2 only the pedal keeps them.\nvar WAIT_ = 64, waits_ = 0, waitLive_ = list_(WAIT_, 0), waitMark_ = list_(WAIT_, 0), waitKey_ = list_(WAIT_, 0), waitChannel_ = list_(WAIT_, 0), waitPitch_ = list_(WAIT_, 0), waitVelocity_ = list_(WAIT_, 0);\nvar waitLanding_ = reals_(WAIT_), waitSlide_ = reals_(WAIT_), waitBend_ = reals_(WAIT_);\nvar CHORDS_ = PLAY.chords, group_ = list_(32, 0), played_ = list_(16, 0), plays_ = 0, kept_ = list_(16, 0), keeps_ = 1;\n// What the voices were told last, one list for each name in SIGNAL_: the pitch bend, the goals, and what goes to them as it is.\nvar GOALS_ = PLAY.goals, SIGNAL_ = [PLAY.pitch].concat(GOALS_, PLAY.raw), told_ = [], i_;\nvar goal_ = list_(6, 0), gain_ = reals_(6), bent_ = reals_(6), now_ = reals_(6), sum_ = reals_(GOALS_.length + 1), whole_ = reals_(GOALS_.length + 1), lifts_ = false;\nfor (i_ = 0; i_ < SIGNAL_.length; i_++) told_.push(reals_(VOICES));\nzone_(0, 15); route_();\n\n// ---- MIDI\nmidi.immediate = 1;               // run in the MIDI thread where Max allows it; otherwise timing jitters\ndue.immediate = 1;\nfunction midi(byte_) {\n  var a;\n  if (!(byte_ >= 0 && byte_ < 248)) return;                                          // clock and the like, or no byte at all\n  if (byte_ >= 128) { status_ = byte_ < 240 ? byte_ : 0; first_ = -1; return; }\n  if (!status_) return;\n  if ((status_ & 240) === 192 || (status_ & 240) === 208) heard_(status_ & 240, status_ & 15, byte_, 0);\n  else if (first_ < 0) first_ = byte_;\n  else { a = first_; first_ = -1; heard_(status_ & 240, status_ & 15, a, byte_); }\n}\nfunction heard_(kind, c, a, b) {\n  if (!awake) return;\n  if (kind === 144 && b > 0) strike(c, a, b);\n  else if (kind === 144 || kind === 128) letGo(c, a, kind === 128 ? b : 0);\n  else if (kind === 160) { keyPress_[c * 128 + a] = b / 127; touch_(c, a); }\n  else if (kind === 208) { chPress_[c] = a / 127; touch_(c, -1); }\n  else if (kind === 224) { a += 128 * b - 8192; chBend_[c] = a > 0 ? a / 8191 : a / 8192; touch_(c, -1); }\n  else if (kind === 176) control_(c, a, b);\n}\nfunction control_(c, n, v) {\n  if (n === 1) { wheel = v / 127; all_(); }\n  else if (n === 74) { chSlide_[c] = v / 127; touch_(c, -1); }\n  else if (n === 64) sustain(v >= 64);\n  else if (n === 66) sostenuto(v >= 64);\n  else if (n === 101) rpn_[c] = v * 128 + rpn_[c] % 128;\n  else if (n === 100) rpn_[c] = rpn_[c] - rpn_[c] % 128 + v;\n  else if (n === 98 || n === 99) rpn_[c] = 16383;\n  else if (n === 6 && rpn_[c] === 0) reach_(c, v);\n  else if (n === 38 && rpn_[c] === 0) reach_(c, Math.floor(range_[c]) + Math.min(v, 99) / 100);\n  else if (n === 6 && rpn_[c] === 6) { if (c === 0 || c === 15) { panic(); zone_(c, v); } }\n  else if (n === 121) { rest_(); sustain(false); sostenuto(false); all_(); }\n  else if (n === 120 || n >= 123) { if (master_[c] === c) panic(); else silence_(c); }\n}\n/** The MPE setting: channel 1 leads the n channels above it, channel 16 those below it. Until it comes, channel 1 leads all others. */\nfunction zone_(c, n) {\n  n = Math.min(n, 15);\n  if (c === 0) { low_ = n; high_ = Math.max(0, Math.min(high_, 14 - n)); } else { high_ = n; low_ = Math.max(0, Math.min(low_, 14 - n)); }\n  for (var i = 0; i < 16; i++) {\n    master_[i] = i > 0 && i <= low_ ? 0 : i < 15 && i >= 15 - high_ ? 15 : i;\n    range_[i] = master_[i] === i ? 2 : 48;\n  }\n}\n/** How far a bend goes, in semitones. One finger's channel speaks for all fingers of its zone. */\nfunction reach_(c, semitones) {\n  for (var i = 0; i < 16; i++) if (i === c || (master_[c] !== c && master_[i] === master_[c] && master_[i] !== i)) range_[i] = semitones;\n  for (i = 0; i < VOICES; i++) if (stateOf[i] === 1) own_(i);\n  all_();\n}\n\n// ---- notes\nfunction now() { return max.time; }                                                  // ms\nfunction strike(c, k, v) {\n  var n, i = -1, j, p, step, before = stateOf[0] === 1;\n  hold_(c, k, v); keyPress_[c * 128 + k] = 0;\n  if (mode_) {\n    j = chosen_(); if (j !== held - 1) return;                                       // another key goes first\n    if (mode_ === 2 && before && held > 1) { i = 0; slide_(j); } else i = sound_(c, k, k, v, -1);\n  } else {\n    n = chord_(k); step = Math.abs(P.strum || 0);\n    drop_(c, k, 0);\n    for (j = 0; j < VOICES; j++) if (stateOf[j] === 1 && keyOf[j] === k && channelOf[j] === c && !within_(pitchOf[j], n)) end_(j);\n    for (j = 0; j < n; j++) {\n      p = group_[P.strum < 0 ? n - 1 - j : j];\n      if (step * j < 1 || !wait_(c, k, p, v, step * j)) i = sound_(c, k, p, v, -1);\n    }\n    remember_();\n  }\n  whole_goals_();\n  if (typeof struck === \"function\") struck(i);\n}\nfunction letGo(c, k, v) {\n  var i, x = v > 0 ? Math.max(-1, (v - 64) / 63) : 0;                                // 64 is usual, and what keyboards without release velocity send\n  unhold_(c, k);\n  if (mode_) {\n    if (stateOf[0] === 1 && keyOf[0] === k && channelOf[0] === c) { if (held) slide_(chosen_()); else leave_(0, x); }\n  } else {\n    drop_(c, k, pedal ? 2 : 0);\n    for (i = 0; i < VOICES; i++) if (stateOf[i] === 1 && keyOf[i] === k && channelOf[i] === c) leave_(i, x);\n  }\n  keyPress_[c * 128 + k] = 0;\n  after_();\n}\n/** Starts a note on a voice of its own. First what the finger says, then the blow. slot is -1 unless the note waited for a strum. */\nfunction sound_(c, k, p, v, slot) {\n  var i = pick_(c, k, p);\n  if (pitchOf[i] !== p) caughtOf[i] = 0;\n  pitchOf[i] = p; keyOf[i] = k; channelOf[i] = c; velocityOf[i] = v; stateOf[i] = slot >= 0 ? waitLive_[slot] : 1; orderOf[i] = ++order_; timeOf[i] = now(); lift_[i] = off_[i] = 0;\n  if (stateOf[i] === 2) { ownPress_[i] = 0; ownSlide_[i] = waitSlide_[slot]; ownBend_[i] = waitBend_[slot]; }\n  else own_(i);\n  landed_[i] = slot >= 0 ? waitLanding_[slot] : landing_(c);\n  finger_(i);\n  outlet(0, \"target\", i + 1); outlet(0, p, v);\n  return i;\n}\n/** One voice alone: goes to another key that is down, without a new blow. */\nfunction slide_(j) {\n  var k = heldKey[j], other = pitchOf[0] !== k;\n  keyOf[0] = pitchOf[0] = k; channelOf[0] = heldChannel[j]; stateOf[0] = 1; own_(0); landed_[0] = landing_(channelOf[0]); finger_(0);\n  if (other) { caughtOf[0] = 0; outlet(0, \"target\", 1); outlet(0, \"param\", \"pitch\", k); }\n}\n/** The finger is off: a pedal may still hold the note. */\nfunction leave_(i, x) { off_[i] = x; if (pedal || caughtOf[i]) { stateOf[i] = 2; finger_(i); } else end_(i); }\nfunction end_(i) {\n  if (lifts_) { lift_[i] = off_[i]; finger_(i); }\n  stateOf[i] = 0; caughtOf[i] = 0; orderOf[i] = ++order_;\n  outlet(0, \"target\", i + 1); outlet(0, pitchOf[i], 0);\n}\n/** The voice for a new note: where the same finger, a pedal or nobody holds this pitch; else the one let go longest ago; else the quietest that only the\n    pedal holds; else the quietest. The lowest note goes last, because a bass that drops out is heard first. */\nfunction pick_(c, k, p) {\n  var i, s, best = -1, rank, least = 9, loudness, quiet = 0, lowHeld = 128, lowAll = 128;\n  if (mode_) return 0;\n  for (i = 0; i < VOICES; i++) {\n    s = stateOf[i];\n    if (pitchOf[i] === p) {\n      if (s === 1 && keyOf[i] === k && channelOf[i] === c) return i;\n      if (s !== 1 && (best < 0 || s > stateOf[best] || (s === stateOf[best] && orderOf[i] < orderOf[best]))) best = i;\n    }\n    if (s) { if (pitchOf[i] < lowAll) lowAll = pitchOf[i]; if (s === 1 && pitchOf[i] < lowHeld) lowHeld = pitchOf[i]; }\n  }\n  if (best >= 0) return best;\n  for (i = 0; i < VOICES; i++) {\n    s = stateOf[i]; rank = s === 0 ? 0 : pitchOf[i] === lowHeld || pitchOf[i] === lowAll ? 3 : s === 2 ? 1 : 2;\n    if (rank > least) continue;\n    loudness = s === 0 ? 0 : typeof loud === \"function\" ? loud(i) : loudness_(i);\n    if (rank < least || loudness < quiet || (loudness === quiet && orderOf[i] < orderOf[best])) { best = i; least = rank; quiet = loudness; }\n  }\n  return best;\n}\n/** dB, from the blow and from how long a held note rings, Play(ring=seconds to 60 dB down). */\nfunction loudness_(i) { return 17.37 * Math.log(velocityOf[i] / 127) - (PLAY.ring ? 0.06 * (now() - timeOf[i]) / PLAY.ring : 0); }\n\nfunction hold_(c, k, v) {\n  unhold_(c, k);\n  if (held === HELD_) unhold_(heldChannel[0], heldKey[0]);\n  heldKey[held] = k; heldChannel[held] = c; heldVelocity[held++] = v;\n}\nfunction unhold_(c, k) {\n  var i, n = 0;\n  for (i = 0; i < held; i++) if (heldKey[i] !== k || heldChannel[i] !== c) { heldKey[n] = heldKey[i]; heldChannel[n] = heldChannel[i]; heldVelocity[n++] = heldVelocity[i]; }\n  held = n;\n}\n/** Which of the keys that are down sounds when there is one voice: the last (0), the lowest (1) or the highest (2). */\nfunction chosen_() {\n  var i, best = held - 1;\n  if (P.priority) for (i = held - 2; i >= 0; i--) if (P.priority === 1 ? heldKey[i] < heldKey[best] : heldKey[i] > heldKey[best]) best = i;\n  return best;\n}\n\n// ---- pedals and the end of everything\nfunction sustain(on) {\n  var i; pedal = on; if (on) return;\n  for (i = 0; i < WAIT_; i++) if (waitLive_[i] === 2) waitLive_[i] = 0;\n  release_();\n}\n/** Holds the notes that are down when it is pressed, and no later ones. */\nfunction sostenuto(on) {\n  if (on === middle_) return;\n  middle_ = on; for (var i = 0; i < VOICES; i++) caughtOf[i] = on && stateOf[i] === 1 ? 1 : 0;\n  if (!on) release_();\n}\nfunction release_() { for (var i = 0; i < VOICES; i++) if (stateOf[i] === 2 && !pedal && !caughtOf[i]) end_(i); after_(); }\nfunction silence_(c) {\n  var i;\n  for (i = held - 1; i >= 0; i--) if (heldChannel[i] === c) letGo(c, heldKey[i], 0);\n  for (i = 0; i < VOICES; i++) if (stateOf[i] && channelOf[i] === c) end_(i);\n  for (i = 0; i < WAIT_; i++) if (waitChannel_[i] === c) waitLive_[i] = 0;\n  after_();\n}\n/** Lets go of everything and forgets every finger and pedal. */\nfunction panic() { pedal = middle_ = false; finish_(); rest_(); after_(); }\nfunction finish_() { var i; held = 0; fill_(waitLive_, 0); for (i = 0; i < VOICES; i++) if (stateOf[i]) end_(i); }\nfunction rest_() { wheel = 0; fill_(chPress_, 0); fill_(chSlide_, 0); fill_(chBend_, 0); fill_(keyPress_, 0); for (var i = 0; i < VOICES; i++) if (stateOf[i] === 1) own_(i); }\n// 0 when the device is switched off or about to be deleted, 1 when it is on again. Releases do not reach a device that is off.\nfunction power(on) { on = !!on; if (on === awake) return; awake = on; status_ = 0; first_ = -1; panic(); }\n\n// ---- fingers\n/** Reads what the finger of a note does from its channel. A note on the channel that speaks for all has no channel of its own. */\nfunction own_(i) { var c = channelOf[i], alone = master_[c] !== c; ownPress_[i] = alone ? chPress_[c] : 0; ownSlide_[i] = alone ? chSlide_[c] : 0; ownBend_[i] = alone ? chBend_[c] * range_[c] : 0; }\nfunction landing_(c) { return PLAY.landing ? Math.max(chSlide_[c], chSlide_[master_[c]]) : 0; }\n/** A finger moved: k is its key, or -1 for all notes of the channel. The channel that speaks for all also reaches notes that only a pedal holds. */\nfunction touch_(c, k) {\n  for (var i = 0, all = master_[c] === c; i < VOICES; i++) {\n    if (!stateOf[i]) continue;\n    if (k >= 0) { if (stateOf[i] !== 1 || keyOf[i] !== k || channelOf[i] !== c) continue; }\n    else if (all) { if (master_[channelOf[i]] !== c) continue; }\n    else if (stateOf[i] === 1 && channelOf[i] === c) own_(i); else continue;\n    finger_(i);\n  }\n  after_();\n}\nfunction all_() { for (var i = 0; i < VOICES; i++) if (stateOf[i]) finger_(i); after_(); }\nfunction after_() { whole_goals_(); if (typeof moved === \"function\") moved(); }\n/** Works out what one voice must hear now, and tells it what has changed. */\nfunction finger_(i) {\n  var c = channelOf[i], m = master_[c], g, s, x, bend = 0;\n  aimed_ = -1;\n  now_[PRESS] = pressOf[i] = stateOf[i] === 1 ? Math.max(keyPress_[c * 128 + keyOf[i]], ownPress_[i], chPress_[m]) : 0;\n  now_[SLIDE] = slideOf[i] = Math.max(ownSlide_[i], chSlide_[m]) - landed_[i];\n  now_[SIDE] = ownBend_[i]; now_[STRIP] = chBend_[m]; now_[WHEEL] = wheel; now_[LIFT] = lift_[i];\n  for (g = 0; g < GOALS_.length; g++) sum_[g] = 0;\n  for (s = 0; s < 6; s++) {\n    g = goal_[s];\n    if (g > PITCH) sum_[g - 2] += shaped_(s);\n    else if (g === PITCH) bend += s === SIDE ? now_[SIDE] * gain_[SIDE] : s === STRIP ? now_[STRIP] * range_[m] * gain_[STRIP] : 12 * shaped_(s);\n  }\n  tell_(0, i, bend);\n  for (g = 0; g < GOALS_.length; g++) { x = Math.max(-1, Math.min(1, sum_[g])); if (PLAY.all[g]) told_[g + 1][i] = x; else tell_(g + 1, i, x); }\n  for (s = 0; s < PLAY.raw.length; s++) tell_(GOALS_.length + 1 + s, i, now_[PLAY.sources[s]]);\n}\n/** One source, from -1 to 1, after its curve and amount. */\nfunction shaped_(s) {\n  var x = now_[s];\n  if (s === SIDE) x = Math.max(-1, Math.min(1, x / WIDE));\n  if (bent_[s] !== 1) x = x < 0 ? -Math.pow(-x, bent_[s]) : Math.pow(x, bent_[s]);\n  return x * gain_[s];\n}\nfunction tell_(n, i, value) {\n  if (told_[n][i] === value) return;\n  told_[n][i] = value;\n  if (aimed_ !== i) { aimed_ = i; outlet(0, \"target\", i + 1); }\n  outlet(0, \"param\", SIGNAL_[n], value);\n}\n/** Goals that all notes share, such as one tremolo for the whole instrument: the strongest finger decides. */\nfunction whole_goals_() {\n  var g, i, x, s;\n  for (g = 0; g < GOALS_.length; g++) {\n    if (!PLAY.all[g]) continue;\n    now_[STRIP] = chBend_[0] || (high_ ? chBend_[15] : 0); now_[WHEEL] = wheel; x = 0;    // these two work without a note as well\n    for (s = STRIP; s <= WHEEL; s++) if (goal_[s] === g + 2) x += shaped_(s);\n    x = Math.max(-1, Math.min(1, x));\n    for (i = 0; i < VOICES; i++) if (stateOf[i] === 1 && Math.abs(told_[g + 1][i]) > Math.abs(x)) x = told_[g + 1][i];\n    if (x !== whole_[g]) { whole_[g] = x; if (BUS[GOALS_[g]]) outlet(1, GOALS_[g], x); if (SHARED[GOALS_[g]]) outlet(4, GOALS_[g], x); }\n  }\n}\n/** Reads where each source goes. What has no control of its own stays as device.py says. */\nfunction route_() {\n  for (var s = 0; s < 6; s++) {\n    goal_[s] = PLAY.menu[s] ? P[SOURCE_[s] + \"_to\"] : PLAY.to[s];\n    gain_[s] = (PLAY.menu[s] ? P[SOURCE_[s] + \"_amt\"] : PLAY.amount[s]) / 100;\n    bent_[s] = Math.pow(4, (PLAY.bends[s] ? P[SOURCE_[s] + \"_curve\"] : PLAY.curve[s]) / 100);\n  }\n  lifts_ = goal_[LIFT] !== OFF || PLAY.sources.indexOf(LIFT) >= 0;\n}\n\n// ---- one key, many notes\n/** Fills group_ with the notes of a key, lowest first, and says how many. */\nfunction chord_(k) {\n  var last = !PLAY.stores || P.chord === CHORDS_.length, shape = last ? kept_ : CHORDS_[P.chord], many = last ? keeps_ : shape.length, n = 0, i, j, p;\n  for (i = 0; i < many; i++) {\n    p = k + shape[i] + (i && P.spread ? 12 * (i % 2 + (P.spread === 2 ? 1 : 0)) : 0);\n    if (p > 127 || within_(p, n)) continue;\n    for (j = n++; j > 0 && group_[j - 1] > p; j--) group_[j] = group_[j - 1];\n    group_[j] = p;\n  }\n  return n;\n}\nfunction within_(p, n) { for (var i = 0; i < n; i++) if (group_[i] === p) return true; return false; }\n/** Remembers the last two or more keys that were down together, as steps above the lowest. \"Last Held\" plays them. */\nfunction remember_() {\n  var i, j, x, low = 128;\n  if (!PLAY.stores || held < 2 || P.chord === CHORDS_.length) return;\n  for (i = 0; i < held; i++) if (heldKey[i] < low) low = heldKey[i];\n  plays_ = 0;\n  for (i = 0; i < held && plays_ < 16; i++) {\n    x = heldKey[i] - low;\n    for (j = 0; j < plays_ && played_[j] !== x; j++);\n    if (j < plays_) continue;\n    for (j = plays_++; j > 0 && played_[j - 1] > x; j--) played_[j] = played_[j - 1];\n    played_[j] = x;\n  }\n}\nfunction capture_() { if (!plays_) return; for (var i = 0; i < plays_; i++) kept_[i] = played_[i]; keeps_ = plays_; notifyclients(); }\nfunction wait_(c, k, p, v, ms) {\n  for (var i = 0; i < WAIT_; i++) if (!waitLive_[i]) {\n    waitLive_[i] = 1; waitMark_[i] = waits_ * WAIT_ + i; waitKey_[i] = k; waitChannel_[i] = c; waitPitch_[i] = p; waitVelocity_[i] = v;\n    waitLanding_[i] = landing_(c);\n    waits_ = (waits_ + 1) % 1000000; outlet(5, waitMark_[i], ms); return true;\n  }\n  return false;\n}\n/** A strummed note comes back from the pipe. */\nfunction due(mark) {\n  var i = mark % WAIT_;\n  if (!waitLive_[i] || waitMark_[i] !== mark) return;\n  sound_(waitChannel_[i], waitKey_[i], waitPitch_[i], waitVelocity_[i], i);\n  waitLive_[i] = 0;\n  after_();\n}\n/** Once the finger lifts its channel may be reused. Freeze just its part, so the strip and wheel keep working. */\nfunction drop_(c, k, live) {\n  for (var i = 0; i < WAIT_; i++) if (waitLive_[i] && waitKey_[i] === k && waitChannel_[i] === c) {\n    if (live === 2 && waitLive_[i] === 1) {\n      waitSlide_[i] = master_[c] === c ? 0 : chSlide_[c];\n      waitBend_[i] = master_[c] === c ? 0 : chBend_[c] * range_[c];\n    }\n    waitLive_[i] = live;\n  }\n}\n// Live keeps the captured chord in the Set.\nfunction getvalueof() { return kept_.slice(0, keeps_); }\nfunction setvalueof() {\n  var a = arrayfromargs(arguments), i;\n  if (a.length === 1 && typeof a[0] === \"object\") a = a[0];\n  if (!(a.length > 0 && a.length <= 16) || a[0] !== 0) return;\n  for (i = 0; i < a.length; i++) if (!(a[i] >= 0 && a[i] < 128)) return;\n  for (i = 0; i < a.length; i++) kept_[i] = a[i]; keeps_ = a.length;\n}\n\n// ---- controls and presets\nvar chosen = {};\nfor (i_ in PRESETS) chosen[i_] = 0;\nfunction param(id, value) {\n  var was = P[id]; P[id] = value;\n  if (id in PRESETS) recall_(id, value); else send(id, value);\n  if (id === \"chord\" && PLAY.stores && ready && value === CHORDS_.length && was !== value) capture_();\n}\n/** The script alone speaks to poly~, because poly~ is told first which voice is meant, and two senders would get mixed up. */\nfunction send(id, value) {\n  if (VOICE[id]) { outlet(0, \"target\", 0); outlet(0, \"param\", id, value); }\n  if (BUS[id]) outlet(1, id, value);\n  if (SHARED[id]) outlet(4, id, value);\n  if (PLAY.route[id]) { route_(); all_(); }\n  if (id === \"mode\" && value !== mode_) { finish_(); mode_ = value; after_(); }\n  if (typeof changed === \"function\") changed(id, value);\n}\nfunction show(name, a, b, c, d) { outlet(3, \"show\", name, a, b, c, d); }              // four numbers for the display\n/** Turning one of the preset menus sets every other control of the sound. Live also sends the menus when a Set opens; those must leave the sound as\n    it was saved, so nothing happens before the device is ready, and nothing if the menu stands where it stood. */\nfunction recall_(menu, value) {\n  var was = chosen[menu], id, i, sound;\n  chosen[menu] = value;\n  if (!ready || value === was || !value) return;\n  sound = PRESETS[menu][value - 1];\n  for (id in PRESETS) if (id !== menu && chosen[id]) { chosen[id] = P[id] = 0; outlet(2, id, 0); outlet(3, \"param\", id, 0); }\n  for (i = 0; i < SOUND.length; i++) { id = SOUND[i]; P[id] = sound[i]; outlet(2, id, sound[i]); outlet(3, \"param\", id, sound[i]); send(id, sound[i]); }\n}\n// live.thisdevice: the controls have sent their stored values. Send them once more, in case the sound was not there yet.\nfunction bang() { var id; for (id in P) if (!(id in PRESETS)) send(id, P[id]); ready = true; }\n// What the display shows of notes and fingers, when the shared LFO begins again, and which note is the quietest. Voices, fingers, chords, pedals and\n// presets are in builder/voices.js.\nvar NOTE_ = [], TONE_ = [], knocks = list_(VOICES, 0);\nfor (i_ = 0; i_ < VOICES; i_++) { NOTE_.push(\"v\" + i_); TONE_.push(\"c\" + i_); }\nvar bendOf = told_[0], brightOf = told_[1], swellOf = told_[2], shakeOf = told_[3], peakOf = told_[4], phrase = 0, painted = -1e9;     // as voices.js last told each voice\nvar others = [\"swell\", \"apart\", \"thin\", \"bite\", \"ring\"]; for (i_ = 0; i_ < others.length; i_++) others[i_] = told_[GOALS_.indexOf(others[i_]) + 1];\nvar later = new Task(catchUp, this), late = false;               // shows where fingers have come to rest\nvar seenKey = reals_(VOICES), seenBend = reals_(VOICES), seenPress = reals_(VOICES), seenSlide = reals_(VOICES), seenBright = reals_(VOICES), seenPeak = reals_(VOICES), seenShake = reals_(VOICES), seenRest = reals_(VOICES);\nfunction catchUp() { late = false; moved(); }\nfunction notifydeleted() { later.cancel(); }\nfunction struck() { if (held === 1) { phrase = phrase % 1000000 + 1; outlet(4, \"again\", phrase); } moved(); }\n/** Key up tells the voice velocity 0. When it comes in the same instant as the blow, the voice would never hear how hard that was. So it is told once more. */\nfunction knock() {\n  for (var i = 0; i < VOICES; i++) if (stateOf[i] === 1 && knocks[i] !== velocityOf[i]) { knocks[i] = velocityOf[i]; outlet(0, \"target\", i + 1); outlet(0, \"param\", \"knock\", knocks[i]); }\n}\n/** Notes that begin or end are shown at once, moving fingers at most 30 times a second. key: pitch + 1, behind the point the velocity / 128, below 0 if\n    only a pedal holds the note, 0 let go. Then Bright, Reson, Shake, and the strongest of the other goals. */\nfunction moved() {\n  var t = now(), soon = t - painted >= 33, i, g, key, move, tone, most;\n  knock();\n  if (soon) painted = t;\n  for (i = 0; i < VOICES; i++) {\n    key = stateOf[i] ? (pitchOf[i] + 1 + velocityOf[i] / 128) * (stateOf[i] === 1 ? 1 : -1) : 0;\n    move = key !== 0 && (bendOf[i] !== seenBend[i] || pressOf[i] !== seenPress[i] || slideOf[i] !== seenSlide[i]);\n    for (most = g = 0; g < others.length; g++) most = Math.max(most, Math.abs(others[g][i]));\n    tone = key !== 0 && (brightOf[i] !== seenBright[i] || peakOf[i] !== seenPeak[i] || shakeOf[i] !== seenShake[i] || most !== seenRest[i]);\n    if (key === seenKey[i] && !soon) {\n      if ((move || tone) && !late) { late = true; later.schedule(34); }\n      continue;\n    }\n    if (move || key !== seenKey[i])\n      show(NOTE_[i], seenKey[i] = key, seenBend[i] = bendOf[i], seenPress[i] = pressOf[i], seenSlide[i] = slideOf[i]);\n    if (tone) show(TONE_[i], seenBright[i] = brightOf[i], seenPeak[i] = peakOf[i], seenShake[i] = shakeOf[i], seenRest[i] = most);\n  }\n}\n/** How loud a held note still is, in dB: it falls by 60 dB in the time of Decay, down to Sustain. What Rest Level and the finger make of it counts too. */\nfunction loud(voice) {\n  var fall = 60 * Math.max(0, now() - timeOf[voice] - P.attack) / P.decay, floor = P.sustain > 0 ? -8.686 * Math.log(P.sustain / 100) : 80;\n  return 0.01 * P.touch * 17.37 * Math.log(velocityOf[voice] / 127) - Math.min(fall, floor) + 8.686 * Math.log(Math.max(0.01, Math.min(2, P.rest / 100 + swellOf[voice])));\n}\n",
					"filename": "none",
					"fontface": 0,
					"fontname": "<Monospaced>",
					"fontsize": 11,
					"saved_object_attributes": {
						"parameter_enable": 1
					},
					"varname": "script",
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_invisible": 1,
							"parameter_longname": "Last Held Chord",
							"parameter_shortname": "Last Held Chord",
							"parameter_type": 3
						}
					}
				}
			},
			{
				"box": {
					"id": "obj-7",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						"int"
					],
					"patching_rect": [
						20,
						400,
						54,
						22
					],
					"text": "midiin"
				}
			},
			{
				"box": {
					"id": "obj-8",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"int",
						"int"
					],
					"patching_rect": [
						240,
						460,
						47,
						22
					],
					"text": "t i i"
				}
			},
			{
				"box": {
					"id": "obj-9",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						340,
						430,
						40,
						22
					],
					"text": "0"
				}
			},
			{
				"box": {
					"id": "obj-10",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						300,
						490,
						103,
						22
					],
					"text": "prepend power"
				}
			},
			{
				"box": {
					"id": "obj-11",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						"bang"
					],
					"patching_rect": [
						340,
						400,
						68,
						22
					],
					"text": "freebang"
				}
			},
			{
				"box": {
					"id": "obj-12",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						"signal"
					],
					"patching_rect": [
						420,
						640,
						215,
						22
					],
					"text": "gen~ @title synth_lite-shared",
					"patcher": {
						"fileversion": 1,
						"appversion": {
							"major": 9,
							"minor": 1,
							"revision": 5,
							"architecture": "x64",
							"modernui": 1
						},
						"classnamespace": "dsp.gen",
						"rect": [
							80,
							100,
							820,
							640
						],
						"boxes": [
							{
								"box": {
									"id": "in-1",
									"numinlets": 0,
									"numoutlets": 1,
									"outlettype": [
										""
									],
									"patching_rect": [
										20,
										20,
										34,
										22
									],
									"maxclass": "newobj",
									"text": "in 1"
								}
							},
							{
								"box": {
									"id": "code",
									"numinlets": 1,
									"numoutlets": 1,
									"outlettype": [
										""
									],
									"patching_rect": [
										20,
										60,
										760,
										480
									],
									"maxclass": "codebox",
									"code": "// Openata Synth Lite, Common Tone. MIT OR Apache-2.0. Source: Technical/m4l/devices/synth_lite/shared.genexpr\n// The LFO that all notes share, before the voices: they hear it as in1, from -1 to 1, with its depth. It runs on while voices sleep.\nParam wobble(0, min=-100, max=100);\nParam wobble_shape(0, min=0, max=3);\nParam wobble_sync(0, min=0, max=6);\nParam wobble_rate(4, min=0.05, max=20);\nParam tempo(120, min=20, max=999);\nParam deep(0, min=-1, max=1);\n// Counts the first keys after a rest, sent by logic.js: the wave begins again, so that it fits what is played.\nParam again(0, min=0, max=1000000000);\nHistory turn(0), held(0), x1(0);\nhit = change(again) != 0;\nbeats = wobble_sync < 4 ? (wobble_sync == 1 ? 0.25 : wobble_sync == 2 ? 0.5 : 1) : wobble_sync == 4 ? 2 : wobble_sync == 5 ? 3 : 4;\nx = hit ? 0 : turn + (wobble_sync == 0 ? wobble_rate : beats * tempo * 0.016666666667) / samplerate;\nturn = fract(x);\ndice = noise();\nheld = x >= 1 || hit ? dice : held;\n// Sine from two parabolas, falling ramp, square, a new random level each time.\ny = 2 * turn - 1;\ny = wobble_shape == 0 ? 4 * y * (abs(y) - 1) : wobble_shape == 1 ? -y : wobble_shape == 2 ? (turn < 0.5 ? 1 : -1) : held;\n// Rounded over 4 ms, so that no edge of it clicks.\nx1 = x1 + 250 / samplerate * (y * clamp(0.01 * wobble + deep, -1, 1) - x1);\nout1 = x1;\n",
									"fontface": 0,
									"fontname": "<Monospaced>",
									"fontsize": 12
								}
							},
							{
								"box": {
									"id": "out-1",
									"numinlets": 1,
									"numoutlets": 0,
									"patching_rect": [
										20,
										560,
										38,
										22
									],
									"maxclass": "newobj",
									"text": "out 1"
								}
							}
						],
						"lines": [
							{
								"patchline": {
									"source": [
										"in-1",
										0
									],
									"destination": [
										"code",
										0
									]
								}
							},
							{
								"patchline": {
									"source": [
										"code",
										0
									],
									"destination": [
										"out-1",
										0
									]
								}
							}
						]
					},
					"varname": "shared"
				}
			},
			{
				"box": {
					"id": "obj-13",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 2,
					"outlettype": [
						"signal",
						"signal"
					],
					"patching_rect": [
						20,
						690,
						320,
						22
					],
					"text": "poly~ ct-synth_lite-voice-e42fe40e.maxpat 24"
				}
			},
			{
				"box": {
					"id": "obj-14",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 4,
					"outlettype": [
						"signal",
						"signal",
						"signal",
						"signal"
					],
					"patching_rect": [
						20,
						740,
						194,
						22
					],
					"text": "gen~ @title synth_lite-bus",
					"patcher": {
						"fileversion": 1,
						"appversion": {
							"major": 9,
							"minor": 1,
							"revision": 5,
							"architecture": "x64",
							"modernui": 1
						},
						"classnamespace": "dsp.gen",
						"rect": [
							80,
							100,
							820,
							640
						],
						"boxes": [
							{
								"box": {
									"id": "in-1",
									"numinlets": 0,
									"numoutlets": 1,
									"outlettype": [
										""
									],
									"patching_rect": [
										20,
										20,
										34,
										22
									],
									"maxclass": "newobj",
									"text": "in 1"
								}
							},
							{
								"box": {
									"id": "in-2",
									"numinlets": 0,
									"numoutlets": 1,
									"outlettype": [
										""
									],
									"patching_rect": [
										140,
										20,
										34,
										22
									],
									"maxclass": "newobj",
									"text": "in 2"
								}
							},
							{
								"box": {
									"id": "code",
									"numinlets": 2,
									"numoutlets": 4,
									"outlettype": [
										"",
										"",
										"",
										""
									],
									"patching_rect": [
										20,
										60,
										760,
										480
									],
									"maxclass": "codebox",
									"code": "// Openata Synth Lite, Common Tone. MIT OR Apache-2.0. Source: Technical/m4l/devices/synth_lite/bus.genexpr\n// Behind all notes, once: chorus, echo, a small room, output level and a limiter. in1 and in2 are the sum of the notes, left and right.\n// After three seconds of silence almost all of it stops.\n// Chorus: two moving copies, one runs ahead while the other falls behind. Echo: two lines that feed each other, so what is left comes back right.\n// Room: two allpasses into four delay lines that feed each other through a Householder matrix (Jot, 1991), about 1.4 s to 60 dB down.\n// Limiter: turns everything down while the peak is too high; what is too quick for it is rounded off.\n// Straight up to 0.7, then bent so that it never passes 0.98.\nceiling(x) {\n\ta = abs(x);\n\tover = a - 0.7;\n\treturn a < 0.7 ? x : sign(x) * (0.7 + 0.28 * over / (over + 0.28));\n}\nParam chorus(20, min=0, max=100);\nParam echo(0, min=0, max=100);\nParam echo_time(3, min=0, max=11);\nParam room(15, min=0, max=100);\nParam level(-2, min=-24, max=12);\nParam tempo(120, min=20, max=999);\nDelay ahead(samplerate * 0.03);\nDelay behind(samplerate * 0.03);\nDelay first(samplerate * 2);\nDelay other(samplerate * 2);\nDelay ap1(samplerate * 0.02);\nDelay ap2(samplerate * 0.02);\nDelay l1(samplerate * 0.08);\nDelay l2(samplerate * 0.08);\nDelay l3(samplerate * 0.08);\nDelay l4(samplerate * 0.08);\nHistory quiet(1000000000), count(0), fresh(1), slow(0);\nHistory ta(400), dta(0), tb(400), dtb(0), te(9600), dte(0);\nHistory wet(0), dwet(0), back(0), dback(0), hall(0), dhall(0), vol(1), dvol(0), feed(0), turned(0);\nHistory dcl(0), dcr(0), xl(0), xr(0), h1(0), h2(0), b1(0), b2(0), f1(0), f2(0), f3(0), f4(0);\nHistory tall(0), shown(0), kdc(0.999), kup(0.02), kfall(0.9999), kecho(0.3), kbass(0.02), kroom(0.4);\n\nl = fixnan(in1);\nr = fixnan(in2);\n// The echo has pauses of up to two seconds.\nquiet = abs(l) + abs(r) + abs(h1) + abs(h2) > 0.000002 ? 0 : quiet + 1;\nawake = quiet < 3 * samplerate;\nif (awake) {\n\tcount = count - 1;\n\tif (count <= 0) {\n\t\tblock = 32;\n\t\tcount = block;\n\t\t// Every control glides: 15 ms, in straight lines between control steps.\n\t\tease = fresh ? 1 : 1 - exp(-block / (0.015 * samplerate));\n\t\tper = ease / block;\n\t\tdwet = (chorus * 0.007 - wet) * per;\n\t\tdback = (echo * 0.01 - back) * per;\n\t\tdhall = (room * 0.01 - hall) * per;\n\t\tdvol = (dbtoa(level) - vol) * per;\n\t\t// Two slow waves, 0.55 and 0.85 Hz. The first moves the sides against each other, the second moves both, so it never sounds like a siren.\n\t\tslow = fract(slow + 0.05 * block / samplerate);\n\t\tx = sin(twopi * 11 * slow);\n\t\ty = sin(twopi * 17 * slow);\n\t\tdta = (mstosamps(7.5 + 1.7 * x + 0.8 * y) - ta) / block;\n\t\tdtb = (mstosamps(7.5 - 1.7 * x + 0.8 * y) - tb) / block;\n\t\t// Note values: 1/16, 1/8T, 1/8, 1/8 dotted, 1/4, 1/4 dotted. What is longer than the memory is halved, if need be twice.\n\t\tx = echo_time < 3 ? (echo_time == 0 ? 0.25 : echo_time == 1 ? 0.333333333333 : 0.5) : echo_time == 3 ? 0.75 : echo_time == 4 ? 1 : 1.5;\n\t\tx = echo_time < 6 ? x * 60 / tempo : echo_time == 6 ? 0.125 : echo_time == 7 ? 0.25 : echo_time == 8 ? 0.375 : echo_time == 9 ? 0.5 : echo_time == 10 ? 0.75 : 1;\n\t\tx = x > 1.9 ? (x > 3.8 ? 0.25 : 0.5) * x : x;\n\t\tdte = (min(x, 1.9) * samplerate - te) * (fresh ? 1 : 1 - exp(-block / (0.05 * samplerate))) / block;\n\t\tfeed = 0.2 + 0.0055 * echo;\n\t\tkdc = 1 - twopi * 6 / samplerate;\n\t\tkup = 1 - exp(-1 / (0.0012 * samplerate));\n\t\tkfall = exp(-1 / (0.12 * samplerate));\n\t\tkecho = 1 - exp(-twopi * 3800 / samplerate);\n\t\tkbass = 1 - exp(-twopi * 180 / samplerate);\n\t\tkroom = 1 - exp(-twopi * 4200 / samplerate);\n\t\tshown = shown * exp(-block / (0.12 * samplerate));\n\t\tif (fresh) {\n\t\t\tfresh = 0;\n\t\t\tta = ta + dta * block;\n\t\t\ttb = tb + dtb * block;\n\t\t\tte = te + dte * block;\n\t\t\tdta = 0;\n\t\t\tdtb = 0;\n\t\t\tdte = 0;\n\t\t}\n\t}\n\twet = wet + dwet;\n\tback = back + dback;\n\thall = hall + dhall;\n\tvol = vol + dvol;\n\tta = ta + dta;\n\ttb = tb + dtb;\n\tte = te + dte;\n\tdcl = l - xl + kdc * dcl;\n\txl = l;\n\tl = dcl;\n\tdcr = r - xr + kdc * dcr;\n\txr = r;\n\tr = dcr;\n}\nahead.write(l);\nbehind.write(r);\ncl = ahead.read(ta, interp=\"linear\");\ncr = behind.read(tb, interp=\"linear\");\nea = first.read(te, interp=\"linear\");\neb = other.read(te, interp=\"linear\");\na = ap1.read(floor(0.0051 * samplerate), interp=\"none\");\nb = ap2.read(floor(0.0127 * samplerate), interp=\"none\");\ng1 = l1.read(floor(0.0373 * samplerate), interp=\"none\");\ng2 = l2.read(floor(0.0439 * samplerate), interp=\"none\");\ng3 = l3.read(floor(0.0533 * samplerate), interp=\"none\");\ng4 = l4.read(floor(0.0617 * samplerate), interp=\"none\");\nm = 0;\nn = 0;\nw1 = 0;\nw2 = 0;\nw3 = 0;\nw4 = 0;\nv1 = 0;\nv2 = 0;\nif (awake) {\n\tx = 1 - 0.43 * wet;\n\tl = l * x + cl * wet;\n\tr = r * x + cr * wet;\n\t// Echo: every round loses treble and bass.\n\th1 = h1 + kecho * (ea - h1);\n\th2 = h2 + kecho * (eb - h2);\n\tb1 = b1 + kbass * (h1 - b1);\n\tb2 = b2 + kbass * (h2 - b2);\n\tx = h1 - b1;\n\ty = h2 - b2;\n\tv1 = l * back + feed * y;\n\tv2 = r * back + feed * x;\n\tl = l + x;\n\tr = r + y;\n\tm = 0.5 * (l + r) + 0.6 * a;\n\tx = a - 0.6 * m;\n\tn = x + 0.6 * b;\n\tx = b - 0.6 * n;\n\tf1 = f1 + kroom * (g1 - f1);\n\tf2 = f2 + kroom * (g2 - f2);\n\tf3 = f3 + kroom * (g3 - f3);\n\tf4 = f4 + kroom * (g4 - f4);\n\ty = 0.5 * (f1 + f2 + f3 + f4);\n\tw1 = 0.832 * (f1 - y) + x;\n\tw2 = 0.805 * (f2 - y) + x;\n\tw3 = 0.769 * (f3 - y) - x;\n\tw4 = 0.738 * (f4 - y) + x;\n\tx = (1 - 0.25 * hall) * vol;\n\ty = 0.6 * hall * vol;\n\tl = l * x + (f1 + f3) * y;\n\tr = r * x + (f2 - f4) * y;\n\t// Limiter. It starts at 0.7.\n\tx = max(abs(l), abs(r));\n\ttall = x > tall ? tall + (x - tall) * kup : tall * kfall;\n\tx = tall > 0.7 ? 0.7 / tall : 1;\n\tl = ceiling(l * x);\n\tr = ceiling(r * x);\n\tturned = 1 - x;\n\tshown = max(shown, abs(l));\n} else {\n\tcount = 0;\n\tfresh = 1;\n\tshown = 0;\n\tturned = 0;\n\ttall = 0;\n\th1 = 0;\n\th2 = 0;\n\tf1 = 0;\n\tf2 = 0;\n\tf3 = 0;\n\tf4 = 0;\n\tl = 0;\n\tr = 0;\n}\nfirst.write(v1);\nother.write(v2);\nap1.write(m);\nap2.write(n);\nl1.write(w1);\nl2.write(w2);\nl3.write(w3);\nl4.write(w4);\nout1 = l;\nout2 = r;\n// For the display, looked at 30 times a second: how loud, and how far the limiter turns down.\nout3 = shown;\nout4 = turned;\n",
									"fontface": 0,
									"fontname": "<Monospaced>",
									"fontsize": 12
								}
							},
							{
								"box": {
									"id": "out-1",
									"numinlets": 1,
									"numoutlets": 0,
									"patching_rect": [
										20,
										560,
										38,
										22
									],
									"maxclass": "newobj",
									"text": "out 1"
								}
							},
							{
								"box": {
									"id": "out-2",
									"numinlets": 1,
									"numoutlets": 0,
									"patching_rect": [
										140,
										560,
										38,
										22
									],
									"maxclass": "newobj",
									"text": "out 2"
								}
							},
							{
								"box": {
									"id": "out-3",
									"numinlets": 1,
									"numoutlets": 0,
									"patching_rect": [
										260,
										560,
										38,
										22
									],
									"maxclass": "newobj",
									"text": "out 3"
								}
							},
							{
								"box": {
									"id": "out-4",
									"numinlets": 1,
									"numoutlets": 0,
									"patching_rect": [
										380,
										560,
										38,
										22
									],
									"maxclass": "newobj",
									"text": "out 4"
								}
							}
						],
						"lines": [
							{
								"patchline": {
									"source": [
										"in-1",
										0
									],
									"destination": [
										"code",
										0
									]
								}
							},
							{
								"patchline": {
									"source": [
										"in-2",
										0
									],
									"destination": [
										"code",
										1
									]
								}
							},
							{
								"patchline": {
									"source": [
										"code",
										0
									],
									"destination": [
										"out-1",
										0
									]
								}
							},
							{
								"patchline": {
									"source": [
										"code",
										1
									],
									"destination": [
										"out-2",
										0
									]
								}
							},
							{
								"patchline": {
									"source": [
										"code",
										2
									],
									"destination": [
										"out-3",
										0
									]
								}
							},
							{
								"patchline": {
									"source": [
										"code",
										3
									],
									"destination": [
										"out-4",
										0
									]
								}
							}
						]
					},
					"varname": "bus"
				}
			},
			{
				"box": {
					"id": "obj-15",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 2,
					"outlettype": [
						"signal",
						"signal"
					],
					"patching_rect": [
						20,
						790,
						68,
						22
					],
					"text": "plugout~"
				}
			},
			{
				"box": {
					"id": "obj-16",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						240,
						640,
						75,
						22
					],
					"text": "pipe 0 0."
				}
			},
			{
				"box": {
					"id": "obj-17",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						240,
						670,
						89,
						22
					],
					"text": "prepend due"
				}
			},
			{
				"box": {
					"id": "obj-18",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						420,
						190,
						145,
						22
					],
					"text": "prepend param tempo"
				}
			},
			{
				"box": {
					"id": "obj-19",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						420,
						40,
						103,
						22
					],
					"text": "path live_set"
				}
			},
			{
				"box": {
					"id": "obj-20",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						""
					],
					"patching_rect": [
						420,
						70,
						75,
						22
					],
					"text": "live.path"
				}
			},
			{
				"box": {
					"id": "obj-21",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						""
					],
					"patching_rect": [
						420,
						100,
						47,
						22
					],
					"text": "t b l"
				}
			},
			{
				"box": {
					"id": "obj-22",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						420,
						130,
						110,
						22
					],
					"text": "property tempo"
				}
			},
			{
				"box": {
					"id": "obj-23",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						420,
						160,
						103,
						22
					],
					"text": "live.observer",
					"saved_object_attributes": {
						"_persistence": 0
					}
				}
			},
			{
				"box": {
					"id": "obj-24",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						"float"
					],
					"patching_rect": [
						700,
						650,
						96,
						22
					],
					"text": "snapshot~ 33"
				}
			},
			{
				"box": {
					"id": "obj-25",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						820,
						650,
						145,
						22
					],
					"text": "prepend meter level"
				}
			},
			{
				"box": {
					"id": "obj-26",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						"float"
					],
					"patching_rect": [
						700,
						680,
						96,
						22
					],
					"text": "snapshot~ 33"
				}
			},
			{
				"box": {
					"id": "obj-27",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						820,
						680,
						145,
						22
					],
					"text": "prepend meter limit"
				}
			},
			{
				"box": {
					"id": "obj-28",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.87451,
						0.894118,
						0.886275,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						0,
						0,
						1742,
						169
					],
					"proportion": 0.5,
					"rounded": 0
				}
			},
			{
				"box": {
					"id": "obj-29",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						262,
						6,
						204,
						157
					],
					"proportion": 0.5,
					"rounded": 6
				}
			},
			{
				"box": {
					"id": "obj-30",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						472,
						6,
						104,
						157
					],
					"proportion": 0.5,
					"rounded": 6
				}
			},
			{
				"box": {
					"id": "obj-31",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						582,
						6,
						204,
						157
					],
					"proportion": 0.5,
					"rounded": 6
				}
			},
			{
				"box": {
					"id": "obj-32",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						792,
						6,
						204,
						157
					],
					"proportion": 0.5,
					"rounded": 6
				}
			},
			{
				"box": {
					"id": "obj-33",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						1002,
						6,
						154,
						157
					],
					"proportion": 0.5,
					"rounded": 6
				}
			},
			{
				"box": {
					"id": "obj-34",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						1162,
						6,
						154,
						157
					],
					"proportion": 0.5,
					"rounded": 6
				}
			},
			{
				"box": {
					"id": "obj-35",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						1322,
						6,
						254,
						157
					],
					"proportion": 0.5,
					"rounded": 6
				}
			},
			{
				"box": {
					"id": "obj-36",
					"maxclass": "panel",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						40,
						80,
						60
					],
					"angle": 270.0,
					"background": 1,
					"bgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"ignoreclick": 1,
					"mode": 0,
					"presentation": 1,
					"presentation_rect": [
						1582,
						6,
						154,
						157
					],
					"proportion": 0.5,
					"rounded": 6
				}
			},
			{
				"box": {
					"id": "obj-37",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Presets",
					"fontname": "Ableton Sans Medium",
					"fontsize": 11,
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"textjustification": 0,
					"fontface": 1,
					"presentation": 1,
					"presentation_rect": [
						267,
						8,
						196,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-38",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Basses",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						265,
						127,
						98,
						14
					],
					"varname": "label_basses"
				}
			},
			{
				"box": {
					"id": "obj-39",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Plucks",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						365,
						127,
						98,
						14
					],
					"varname": "label_plucks"
				}
			},
			{
				"box": {
					"id": "obj-40",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Pads",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						265,
						31,
						98,
						14
					],
					"varname": "label_pads"
				}
			},
			{
				"box": {
					"id": "obj-41",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Keys",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						365,
						31,
						98,
						14
					],
					"varname": "label_keys"
				}
			},
			{
				"box": {
					"id": "obj-42",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Brass & Strings",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						265,
						84,
						98,
						14
					],
					"varname": "label_brass"
				}
			},
			{
				"box": {
					"id": "obj-43",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Leads",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						365,
						84,
						98,
						14
					],
					"varname": "label_leads"
				}
			},
			{
				"box": {
					"id": "obj-44",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Filter",
					"fontname": "Ableton Sans Medium",
					"fontsize": 11,
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"textjustification": 0,
					"fontface": 1,
					"presentation": 1,
					"presentation_rect": [
						477,
						8,
						96,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-45",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Filter",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						475,
						127,
						48,
						14
					],
					"varname": "label_slope"
				}
			},
			{
				"box": {
					"id": "obj-46",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Key Foll",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						525,
						127,
						48,
						14
					],
					"varname": "label_key_follow"
				}
			},
			{
				"box": {
					"id": "obj-47",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Envelopes",
					"fontname": "Ableton Sans Medium",
					"fontsize": 11,
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"textjustification": 0,
					"fontface": 1,
					"presentation": 1,
					"presentation_rect": [
						587,
						8,
						196,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-48",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Waves",
					"fontname": "Ableton Sans Medium",
					"fontsize": 11,
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"textjustification": 0,
					"fontface": 1,
					"presentation": 1,
					"presentation_rect": [
						797,
						8,
						196,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-49",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Wave 1",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						795,
						127,
						98,
						14
					],
					"varname": "label_wave_1"
				}
			},
			{
				"box": {
					"id": "obj-50",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Wave 2",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						895,
						127,
						98,
						14
					],
					"varname": "label_wave_2"
				}
			},
			{
				"box": {
					"id": "obj-51",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "LFOs",
					"fontname": "Ableton Sans Medium",
					"fontsize": 11,
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"textjustification": 0,
					"fontface": 1,
					"presentation": 1,
					"presentation_rect": [
						1007,
						8,
						146,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-52",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Wob To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						1005,
						127,
						48,
						14
					],
					"varname": "label_wobble_to"
				}
			},
			{
				"box": {
					"id": "obj-53",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Shape",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						1055,
						127,
						48,
						14
					],
					"varname": "label_wobble_shape"
				}
			},
			{
				"box": {
					"id": "obj-54",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Sync",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						1105,
						127,
						48,
						14
					],
					"varname": "label_wobble_sync"
				}
			},
			{
				"box": {
					"id": "obj-55",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Space",
					"fontname": "Ableton Sans Medium",
					"fontsize": 11,
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"textjustification": 0,
					"fontface": 1,
					"presentation": 1,
					"presentation_rect": [
						1167,
						8,
						146,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-56",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Echo Time",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						1165,
						127,
						98,
						14
					],
					"varname": "label_echo_time"
				}
			},
			{
				"box": {
					"id": "obj-57",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Fingers",
					"fontname": "Ableton Sans Medium",
					"fontsize": 11,
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"textjustification": 0,
					"fontface": 1,
					"presentation": 1,
					"presentation_rect": [
						1327,
						8,
						246,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-58",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Press To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						1325,
						127,
						48,
						14
					],
					"varname": "label_press_to"
				}
			},
			{
				"box": {
					"id": "obj-59",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Slide To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						1375,
						127,
						48,
						14
					],
					"varname": "label_slide_to"
				}
			},
			{
				"box": {
					"id": "obj-60",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Side To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						1425,
						127,
						48,
						14
					],
					"varname": "label_side_to"
				}
			},
			{
				"box": {
					"id": "obj-61",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Strip To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						1475,
						127,
						48,
						14
					],
					"varname": "label_strip_to"
				}
			},
			{
				"box": {
					"id": "obj-62",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Wheel To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						1525,
						127,
						48,
						14
					],
					"varname": "label_wheel_to"
				}
			},
			{
				"box": {
					"id": "obj-63",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Keys",
					"fontname": "Ableton Sans Medium",
					"fontsize": 11,
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"textjustification": 0,
					"fontface": 1,
					"presentation": 1,
					"presentation_rect": [
						1587,
						8,
						146,
						16
					]
				}
			},
			{
				"box": {
					"id": "obj-64",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Chord",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						1585,
						127,
						98,
						14
					],
					"varname": "label_chord"
				}
			},
			{
				"box": {
					"id": "obj-65",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Spread",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						1685,
						127,
						48,
						14
					],
					"varname": "label_spread"
				}
			},
			{
				"box": {
					"id": "obj-66",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Voices",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						1585,
						84,
						48,
						14
					],
					"varname": "label_mode"
				}
			},
			{
				"box": {
					"id": "obj-67",
					"maxclass": "live.comment",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						1400,
						140,
						80,
						18
					],
					"text": "Priority",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10,
					"textcolor": [
						0.290196,
						0.341176,
						0.32549,
						1.0
					],
					"textjustification": 0,
					"fontface": 0,
					"presentation": 1,
					"presentation_rect": [
						1635,
						84,
						48,
						14
					],
					"varname": "label_priority"
				}
			},
			{
				"box": {
					"id": "obj-68",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						20,
						200,
						96,
						16
					],
					"varname": "pads",
					"parameter_enable": 1,
					"annotation": "Presets for long chords. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Harbour Fog, Paper Lanterns, Long Exhale, Fifths Over Water, Rises Under the Hand, Tide in the Room, Gate in the Dark, Two Thousand Stars. Default -.",
					"annotation_name": "Pads",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						266,
						46,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Pads",
							"parameter_enum": [
								"-",
								"Harbour Fog",
								"Paper Lanterns",
								"Long Exhale",
								"Fifths Over Water",
								"Rises Under the Hand",
								"Tide in the Room",
								"Gate in the Dark",
								"Two Thousand Stars"
							],
							"parameter_info": "Presets for long chords. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Harbour Fog, Paper Lanterns, Long Exhale, Fifths Over Water, Rises Under the Hand, Tide in the Room, Gate in the Dark, Two Thousand Stars. Default -.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Pads",
							"parameter_mmax": 8,
							"parameter_modmode": 0,
							"parameter_shortname": "Pads",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-69",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						265,
						138,
						22
					],
					"text": "prepend param pads"
				}
			},
			{
				"box": {
					"id": "obj-70",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						150,
						200,
						96,
						16
					],
					"varname": "keys",
					"parameter_enable": 1,
					"annotation": "Presets for chords and parts that are played like a piano or an organ. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Late Electric Keys, Basement Organ, Wiry Funk Pulse, House Chord, Soft Square Piano, Small Church, Warped Tape Keys, Clean Glass Keys. Default -.",
					"annotation_name": "Keys",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						366,
						46,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Keys",
							"parameter_enum": [
								"-",
								"Late Electric Keys",
								"Basement Organ",
								"Wiry Funk Pulse",
								"House Chord",
								"Soft Square Piano",
								"Small Church",
								"Warped Tape Keys",
								"Clean Glass Keys"
							],
							"parameter_info": "Presets for chords and parts that are played like a piano or an organ. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Late Electric Keys, Basement Organ, Wiry Funk Pulse, House Chord, Soft Square Piano, Small Church, Warped Tape Keys, Clean Glass Keys. Default -.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Keys",
							"parameter_mmax": 8,
							"parameter_modmode": 0,
							"parameter_shortname": "Keys",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-71",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						265,
						138,
						22
					],
					"text": "prepend param keys"
				}
			},
			{
				"box": {
					"id": "obj-72",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						280,
						200,
						96,
						16
					],
					"varname": "brass",
					"parameter_enable": 1,
					"annotation": "Presets for brass and string sections. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Evening Brass, Short Horn Stab, Far Off Horns, Bright Fanfare, Wide Open Strings, Ensemble Machine, Low Bows, Bows on Ice. Default -.",
					"annotation_name": "Brass & Strings",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						266,
						99,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Brass & Strings",
							"parameter_enum": [
								"-",
								"Evening Brass",
								"Short Horn Stab",
								"Far Off Horns",
								"Bright Fanfare",
								"Wide Open Strings",
								"Ensemble Machine",
								"Low Bows",
								"Bows on Ice"
							],
							"parameter_info": "Presets for brass and string sections. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Evening Brass, Short Horn Stab, Far Off Horns, Bright Fanfare, Wide Open Strings, Ensemble Machine, Low Bows, Bows on Ice. Default -.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Brass & Strings",
							"parameter_mmax": 8,
							"parameter_modmode": 0,
							"parameter_shortname": "Brass & Strings",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-73",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						265,
						145,
						22
					],
					"text": "prepend param brass"
				}
			},
			{
				"box": {
					"id": "obj-74",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						410,
						200,
						96,
						16
					],
					"varname": "leads",
					"parameter_enable": 1,
					"annotation": "Presets for melodies, most with one voice that slides between keys. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Plain Saw Lead, Hollow Solo, Singing Filter, Growling Solo, Nasal Reed, Soft Wooden Flute, Fifth Column, Chords That Bend. Default -.",
					"annotation_name": "Leads",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						366,
						99,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Leads",
							"parameter_enum": [
								"-",
								"Plain Saw Lead",
								"Hollow Solo",
								"Singing Filter",
								"Growling Solo",
								"Nasal Reed",
								"Soft Wooden Flute",
								"Fifth Column",
								"Chords That Bend"
							],
							"parameter_info": "Presets for melodies, most with one voice that slides between keys. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Plain Saw Lead, Hollow Solo, Singing Filter, Growling Solo, Nasal Reed, Soft Wooden Flute, Fifth Column, Chords That Bend. Default -.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Leads",
							"parameter_mmax": 8,
							"parameter_modmode": 0,
							"parameter_shortname": "Leads",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-75",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						265,
						145,
						22
					],
					"text": "prepend param leads"
				}
			},
			{
				"box": {
					"id": "obj-76",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						540,
						200,
						96,
						16
					],
					"varname": "basses",
					"parameter_enable": 1,
					"annotation": "Presets for bass lines with one voice. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Round Bottom, Sub with a Knuckle, Rubber Band, Acid Grin, Two Saws in a Tunnel, Wobble Under Thumb, Short Funk Pulse, Slow Heavy Water. Default -.",
					"annotation_name": "Basses",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						266,
						142,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Basses",
							"parameter_enum": [
								"-",
								"Round Bottom",
								"Sub with a Knuckle",
								"Rubber Band",
								"Acid Grin",
								"Two Saws in a Tunnel",
								"Wobble Under Thumb",
								"Short Funk Pulse",
								"Slow Heavy Water"
							],
							"parameter_info": "Presets for bass lines with one voice. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Round Bottom, Sub with a Knuckle, Rubber Band, Acid Grin, Two Saws in a Tunnel, Wobble Under Thumb, Short Funk Pulse, Slow Heavy Water. Default -.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Basses",
							"parameter_mmax": 8,
							"parameter_modmode": 0,
							"parameter_shortname": "Basses",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-77",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						265,
						152,
						22
					],
					"text": "prepend param basses"
				}
			},
			{
				"box": {
					"id": "obj-78",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						670,
						200,
						96,
						16
					],
					"varname": "plucks",
					"parameter_enable": 1,
					"annotation": "Presets for short notes, riffs and arpeggios. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Glass Drops, Muted Strings, Echo Garden, Small Harp, Big Room Pluck, Wooden Knock, Rain on Tin, Held or Plucked. Default -.",
					"annotation_name": "Plucks",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						366,
						142,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Plucks",
							"parameter_enum": [
								"-",
								"Glass Drops",
								"Muted Strings",
								"Echo Garden",
								"Small Harp",
								"Big Room Pluck",
								"Wooden Knock",
								"Rain on Tin",
								"Held or Plucked"
							],
							"parameter_info": "Presets for short notes, riffs and arpeggios. Choosing one sets every other control of the sound; you can change them afterwards. The line at the top leaves the sound alone. Choices: -, Glass Drops, Muted Strings, Echo Garden, Small Harp, Big Room Pluck, Wooden Knock, Rain on Tin, Held or Plucked. Default -.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Plucks",
							"parameter_mmax": 8,
							"parameter_modmode": 0,
							"parameter_shortname": "Plucks",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-79",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						265,
						152,
						22
					],
					"text": "prepend param plucks"
				}
			},
			{
				"box": {
					"id": "obj-80",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						800,
						200,
						46,
						48
					],
					"varname": "cutoff",
					"parameter_enable": 1,
					"annotation": "Where the filter starts to dull the sound. Low is dark and round, high is open and bright. Range 30 to 18000 Hz, default 700 Hz.",
					"annotation_name": "Cutoff",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						476,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Cutoff",
							"parameter_exponent": 3.0,
							"parameter_info": "Where the filter starts to dull the sound. Low is dark and round, high is open and bright. Range 30 to 18000 Hz, default 700 Hz.",
							"parameter_initial": [
								700
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Cutoff Hz",
							"parameter_mmax": 18000.0,
							"parameter_mmin": 30.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Cutoff",
							"parameter_type": 0,
							"parameter_unitstyle": 3
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-81",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						800,
						265,
						152,
						22
					],
					"text": "prepend param cutoff"
				}
			},
			{
				"box": {
					"id": "obj-82",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						930,
						200,
						46,
						48
					],
					"varname": "resonance",
					"parameter_enable": 1,
					"annotation": "Emphasis at the cutoff. A little adds a vowel and bite. Above 92 the filter sings a note of its own. Range 0 to 100 %, default 16 %.",
					"annotation_name": "Resonance",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						526,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Resonance",
							"parameter_info": "Emphasis at the cutoff. A little adds a vowel and bite. Above 92 the filter sings a note of its own. Range 0 to 100 %, default 16 %.",
							"parameter_initial": [
								16
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Resonance %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Reson",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-83",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						930,
						265,
						173,
						22
					],
					"text": "prepend param resonance"
				}
			},
			{
				"box": {
					"id": "obj-84",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						1060,
						200,
						46,
						48
					],
					"varname": "filter_env",
					"parameter_enable": 1,
					"annotation": "How far each note opens the filter, up to seven octaves, before it settles: the bark of brass, the snap of a bass. Below 0 it closes it. Range -100 to 100 %, default 40 %.",
					"annotation_name": "Filter Env",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						476,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Filter Env",
							"parameter_info": "How far each note opens the filter, up to seven octaves, before it settles: the bark of brass, the snap of a bass. Below 0 it closes it. Range -100 to 100 %, default 40 %.",
							"parameter_initial": [
								40
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Filter Env %",
							"parameter_mmax": 100.0,
							"parameter_mmin": -100.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Filt Env",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-85",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1060,
						265,
						180,
						22
					],
					"text": "prepend param filter_env"
				}
			},
			{
				"box": {
					"id": "obj-86",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						20,
						290,
						46,
						48
					],
					"varname": "attack",
					"parameter_enable": 1,
					"annotation": "How long a note takes to reach full level. Below 5 it punches, above 300 it swells. Range 0.3 to 8000 ms, default 12 ms.",
					"annotation_name": "Attack",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						586,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Attack",
							"parameter_exponent": 4.0,
							"parameter_info": "How long a note takes to reach full level. Below 5 it punches, above 300 it swells. Range 0.3 to 8000 ms, default 12 ms.",
							"parameter_initial": [
								12
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Attack ms",
							"parameter_mmax": 8000.0,
							"parameter_mmin": 0.3,
							"parameter_modmode": 3,
							"parameter_shortname": "Attack",
							"parameter_type": 0,
							"parameter_unitstyle": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-87",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						355,
						152,
						22
					],
					"text": "prepend param attack"
				}
			},
			{
				"box": {
					"id": "obj-88",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						150,
						290,
						46,
						48
					],
					"varname": "release",
					"parameter_enable": 1,
					"annotation": "How long a note rings after the key is let go, for level and filter together, to 60 dB down. Range 5 to 12000 ms, default 600 ms.",
					"annotation_name": "Release",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						636,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Release",
							"parameter_exponent": 4.0,
							"parameter_info": "How long a note rings after the key is let go, for level and filter together, to 60 dB down. Range 5 to 12000 ms, default 600 ms.",
							"parameter_initial": [
								600
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Release ms",
							"parameter_mmax": 12000.0,
							"parameter_mmin": 5.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Release",
							"parameter_type": 0,
							"parameter_unitstyle": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-89",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						355,
						159,
						22
					],
					"text": "prepend param release"
				}
			},
			{
				"box": {
					"id": "obj-90",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						280,
						290,
						46,
						48
					],
					"varname": "detune",
					"parameter_enable": 1,
					"annotation": "Distance between the two oscillators. A few cents shimmer, 10 to 20 are wide, 50 is sour. Needs Osc Balance away from its ends. Range 0 to 100 ct, default 10 ct.",
					"annotation_name": "Detune",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						796,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Detune",
							"parameter_exponent": 2.0,
							"parameter_info": "Distance between the two oscillators. A few cents shimmer, 10 to 20 are wide, 50 is sour. Needs Osc Balance away from its ends. Range 0 to 100 ct, default 10 ct.",
							"parameter_initial": [
								10
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Detune ct",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Detune",
							"parameter_type": 0,
							"parameter_units": "ct",
							"parameter_unitstyle": 9
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-91",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						355,
						152,
						22
					],
					"text": "prepend param detune"
				}
			},
			{
				"box": {
					"id": "obj-92",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						410,
						290,
						46,
						48
					],
					"varname": "drive",
					"parameter_enable": 1,
					"annotation": "How hard the oscillators hit the filter. Thickens, then growls, and tames the resonance. The level stays about the same. Range 0 to 24 dB, default 6 dB.",
					"annotation_name": "Drive",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						526,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Drive",
							"parameter_info": "How hard the oscillators hit the filter. Thickens, then growls, and tames the resonance. The level stays about the same. Range 0 to 24 dB, default 6 dB.",
							"parameter_initial": [
								6
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Drive dB",
							"parameter_mmax": 24.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Drive",
							"parameter_type": 0,
							"parameter_unitstyle": 4
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-93",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						355,
						145,
						22
					],
					"text": "prepend param drive"
				}
			},
			{
				"box": {
					"id": "obj-94",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						540,
						290,
						46,
						48
					],
					"varname": "width",
					"parameter_enable": 1,
					"annotation": "Spreads the notes of a chord between the speakers. Low notes stay in the middle, and so does a single voice in Mono and Legato. Range 0 to 100 %, default 70 %.",
					"annotation_name": "Width",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1166,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Width",
							"parameter_info": "Spreads the notes of a chord between the speakers. Low notes stay in the middle, and so does a single voice in Mono and Legato. Range 0 to 100 %, default 70 %.",
							"parameter_initial": [
								70
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Width %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Width",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-95",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						355,
						145,
						22
					],
					"text": "prepend param width"
				}
			},
			{
				"box": {
					"id": "obj-96",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						670,
						290,
						96,
						16
					],
					"varname": "wave_1",
					"parameter_enable": 1,
					"annotation": "Waveform of the first oscillator. Saw is full, Pulse is hollow, Both together are the thickest, Triangle is soft. Choices: Saw, Pulse, Both, Triangle. Default Saw.",
					"annotation_name": "Wave 1",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						796,
						142,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Wave 1",
							"parameter_enum": [
								"Saw",
								"Pulse",
								"Both",
								"Triangle"
							],
							"parameter_info": "Waveform of the first oscillator. Saw is full, Pulse is hollow, Both together are the thickest, Triangle is soft. Choices: Saw, Pulse, Both, Triangle. Default Saw.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Wave 1",
							"parameter_mmax": 3,
							"parameter_modmode": 0,
							"parameter_shortname": "Wave 1",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-97",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						355,
						152,
						22
					],
					"text": "prepend param wave_1"
				}
			},
			{
				"box": {
					"id": "obj-98",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						800,
						290,
						96,
						16
					],
					"varname": "wave_2",
					"parameter_enable": 1,
					"annotation": "Waveform of the second oscillator. You hear it when Osc Balance is above 0. Choices: Saw, Pulse, Both, Triangle. Default Both.",
					"annotation_name": "Wave 2",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						896,
						142,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Wave 2",
							"parameter_enum": [
								"Saw",
								"Pulse",
								"Both",
								"Triangle"
							],
							"parameter_info": "Waveform of the second oscillator. You hear it when Osc Balance is above 0. Choices: Saw, Pulse, Both, Triangle. Default Both.",
							"parameter_initial": [
								2
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Wave 2",
							"parameter_mmax": 3,
							"parameter_modmode": 0,
							"parameter_shortname": "Wave 2",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-99",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						800,
						355,
						152,
						22
					],
					"text": "prepend param wave_2"
				}
			},
			{
				"box": {
					"id": "obj-100",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						930,
						290,
						46,
						48
					],
					"varname": "balance",
					"parameter_enable": 1,
					"annotation": "Balance between the oscillators: at 0 only the first sounds, at 100 only the second. Range 0 to 100 %, default 50 %.",
					"annotation_name": "Osc Balance",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						846,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Osc Balance",
							"parameter_info": "Balance between the oscillators: at 0 only the first sounds, at 100 only the second. Range 0 to 100 %, default 50 %.",
							"parameter_initial": [
								50
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Osc Balance %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Balance",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-101",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						930,
						355,
						159,
						22
					],
					"text": "prepend param balance"
				}
			},
			{
				"box": {
					"id": "obj-102",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						1060,
						290,
						46,
						48
					],
					"varname": "pitch_2",
					"parameter_enable": 1,
					"annotation": "Interval of the second oscillator above the first. 7 is a fifth, 12 an octave. Range -24 to 36 st, default 0 st.",
					"annotation_name": "Pitch 2",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						896,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Pitch 2",
							"parameter_info": "Interval of the second oscillator above the first. 7 is a fifth, 12 an octave. Range -24 to 36 st, default 0 st.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Pitch 2 st",
							"parameter_mmax": 36.0,
							"parameter_mmin": -24.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Pitch 2",
							"parameter_type": 1,
							"parameter_unitstyle": 7
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-103",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1060,
						355,
						159,
						22
					],
					"text": "prepend param pitch_2"
				}
			},
			{
				"box": {
					"id": "obj-104",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						20,
						380,
						46,
						48
					],
					"varname": "pulse_width",
					"parameter_enable": 1,
					"annotation": "Share of each cycle that the pulse is high. 50 is hollow like a clarinet, the ends are thin and nasal. Only for waves with a pulse. Range 5 to 95 %, default 50 %.",
					"annotation_name": "Pulse Width",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						796,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Pulse Width",
							"parameter_info": "Share of each cycle that the pulse is high. 50 is hollow like a clarinet, the ends are thin and nasal. Only for waves with a pulse. Range 5 to 95 %, default 50 %.",
							"parameter_initial": [
								50
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Pulse Width %",
							"parameter_mmax": 95.0,
							"parameter_mmin": 5.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Pulse W",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-105",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						445,
						187,
						22
					],
					"text": "prepend param pulse_width"
				}
			},
			{
				"box": {
					"id": "obj-106",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						150,
						380,
						46,
						48
					],
					"varname": "pulse_motion",
					"parameter_enable": 1,
					"annotation": "Lets the pulse width sway slowly, in every note at its own pace, so that one note moves like an ensemble. Only for waves with a pulse. Range 0 to 100 %, default 35 %.",
					"annotation_name": "Pulse Motion",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						846,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Pulse Motion",
							"parameter_info": "Lets the pulse width sway slowly, in every note at its own pace, so that one note moves like an ensemble. Only for waves with a pulse. Range 0 to 100 %, default 35 %.",
							"parameter_initial": [
								35
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Pulse Motion %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Pulse Mot",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-107",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						445,
						194,
						22
					],
					"text": "prepend param pulse_motion"
				}
			},
			{
				"box": {
					"id": "obj-108",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						280,
						380,
						46,
						48
					],
					"varname": "sub_osc",
					"parameter_enable": 1,
					"annotation": "Square wave an octave below the first oscillator. Weight for basses and single lines. Range 0 to 100 %, default 0 %.",
					"annotation_name": "Sub",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						946,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Sub",
							"parameter_info": "Square wave an octave below the first oscillator. Weight for basses and single lines. Range 0 to 100 %, default 0 %.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Sub %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Sub",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-109",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						445,
						159,
						22
					],
					"text": "prepend param sub_osc"
				}
			},
			{
				"box": {
					"id": "obj-110",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						410,
						380,
						46,
						48
					],
					"varname": "hiss",
					"parameter_enable": 1,
					"annotation": "Hiss before the filter: breath for pads, wind and surf with high resonance. Range 0 to 100 %, default 0 %.",
					"annotation_name": "Noise",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						896,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Noise",
							"parameter_info": "Hiss before the filter: breath for pads, wind and surf with high resonance. Range 0 to 100 %, default 0 %.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Noise %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Noise",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-111",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						445,
						138,
						22
					],
					"text": "prepend param hiss"
				}
			},
			{
				"box": {
					"id": "obj-112",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						540,
						380,
						46,
						16
					],
					"varname": "slope",
					"parameter_enable": 1,
					"annotation": "24 dB is dark, thick and round. 12 dB is brassy and open and lets more top through. Choices: 24 dB, 12 dB. Default 24 dB.",
					"annotation_name": "Filter",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						476,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Filter",
							"parameter_enum": [
								"24 dB",
								"12 dB"
							],
							"parameter_info": "24 dB is dark, thick and round. 12 dB is brassy and open and lets more top through. Choices: 24 dB, 12 dB. Default 24 dB.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Filter",
							"parameter_mmax": 1,
							"parameter_modmode": 0,
							"parameter_shortname": "Filter",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-113",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						445,
						145,
						22
					],
					"text": "prepend param slope"
				}
			},
			{
				"box": {
					"id": "obj-114",
					"maxclass": "live.numbox",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						670,
						380,
						46,
						16
					],
					"varname": "key_follow",
					"parameter_enable": 1,
					"annotation": "How much the filter opens for higher notes. At 100 a singing filter plays in tune. Range 0 to 100 %, default 45 %.",
					"annotation_name": "Key Follow",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						526,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Key Follow",
							"parameter_info": "How much the filter opens for higher notes. At 100 a singing filter plays in tune. Range 0 to 100 %, default 45 %.",
							"parameter_initial": [
								45
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Key Follow %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Key Foll",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"appearance": 2,
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"activeslidercolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-115",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						445,
						180,
						22
					],
					"text": "prepend param key_follow"
				}
			},
			{
				"box": {
					"id": "obj-116",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						800,
						380,
						46,
						48
					],
					"varname": "filter_attack",
					"parameter_enable": 1,
					"annotation": "Time the filter takes to open. 30 to 80 gives brass its bloom. Range 0.3 to 6000 ms, default 8 ms.",
					"annotation_name": "Filter Attack",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						586,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Filter Attack",
							"parameter_exponent": 4.0,
							"parameter_info": "Time the filter takes to open. 30 to 80 gives brass its bloom. Range 0.3 to 6000 ms, default 8 ms.",
							"parameter_initial": [
								8
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Filter Attack ms",
							"parameter_mmax": 6000.0,
							"parameter_mmin": 0.3,
							"parameter_modmode": 3,
							"parameter_shortname": "Filt Att",
							"parameter_type": 0,
							"parameter_unitstyle": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-117",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						800,
						445,
						201,
						22
					],
					"text": "prepend param filter_attack"
				}
			},
			{
				"box": {
					"id": "obj-118",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						930,
						380,
						46,
						48
					],
					"varname": "filter_decay",
					"parameter_enable": 1,
					"annotation": "Time the filter takes to fall to Filter Sustain, to 60 dB down. Short is a pluck, long is a sigh. Range 10 to 12000 ms, default 1500 ms.",
					"annotation_name": "Filter Decay",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						636,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Filter Decay",
							"parameter_exponent": 4.0,
							"parameter_info": "Time the filter takes to fall to Filter Sustain, to 60 dB down. Short is a pluck, long is a sigh. Range 10 to 12000 ms, default 1500 ms.",
							"parameter_initial": [
								1500
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Filter Decay ms",
							"parameter_mmax": 12000.0,
							"parameter_mmin": 10.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Filt Dec",
							"parameter_type": 0,
							"parameter_unitstyle": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-119",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						930,
						445,
						194,
						22
					],
					"text": "prepend param filter_decay"
				}
			},
			{
				"box": {
					"id": "obj-120",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						1060,
						380,
						46,
						48
					],
					"varname": "filter_sustain",
					"parameter_enable": 1,
					"annotation": "How open the filter stays while the key is held. Range 0 to 100 %, default 30 %.",
					"annotation_name": "Filter Sustain",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						686,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Filter Sustain",
							"parameter_info": "How open the filter stays while the key is held. Range 0 to 100 %, default 30 %.",
							"parameter_initial": [
								30
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Filter Sustain %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Filt Sus",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-121",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1060,
						445,
						208,
						22
					],
					"text": "prepend param filter_sustain"
				}
			},
			{
				"box": {
					"id": "obj-122",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						20,
						470,
						46,
						48
					],
					"varname": "decay",
					"parameter_enable": 1,
					"annotation": "Time the level takes to fall to Sustain after the attack, to 60 dB down. Range 10 to 12000 ms, default 2500 ms.",
					"annotation_name": "Decay",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						686,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Decay",
							"parameter_exponent": 4.0,
							"parameter_info": "Time the level takes to fall to Sustain after the attack, to 60 dB down. Range 10 to 12000 ms, default 2500 ms.",
							"parameter_initial": [
								2500
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Decay ms",
							"parameter_mmax": 12000.0,
							"parameter_mmin": 10.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Decay",
							"parameter_type": 0,
							"parameter_unitstyle": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-123",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						535,
						145,
						22
					],
					"text": "prepend param decay"
				}
			},
			{
				"box": {
					"id": "obj-124",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						150,
						470,
						46,
						48
					],
					"varname": "sustain",
					"parameter_enable": 1,
					"annotation": "Level while the key is held. At 0 every note is a pluck. Range 0 to 100 %, default 75 %.",
					"annotation_name": "Sustain",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						736,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Sustain",
							"parameter_info": "Level while the key is held. At 0 every note is a pluck. Range 0 to 100 %, default 75 %.",
							"parameter_initial": [
								75
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Sustain %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Sustain",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-125",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						535,
						159,
						22
					],
					"text": "prepend param sustain"
				}
			},
			{
				"box": {
					"id": "obj-126",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						280,
						470,
						46,
						48
					],
					"varname": "touch",
					"parameter_enable": 1,
					"annotation": "How much softer playing lowers the level and the opening of the filter. At 0 every note is alike and full. Range 0 to 100 %, default 55 %.",
					"annotation_name": "Velocity",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						736,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Velocity",
							"parameter_info": "How much softer playing lowers the level and the opening of the filter. At 0 every note is alike and full. Range 0 to 100 %, default 55 %.",
							"parameter_initial": [
								55
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Velocity %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Velocity",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-127",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						535,
						145,
						22
					],
					"text": "prepend param touch"
				}
			},
			{
				"box": {
					"id": "obj-128",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						410,
						470,
						46,
						48
					],
					"varname": "vibrato",
					"parameter_enable": 1,
					"annotation": "Depth of each note's own vibrato, which fades in within half a second. A finger set to Shake adds up to 60 cents, and the filter trembles along. Range 0 to 100 ct, default 0 ct.",
					"annotation_name": "Vibrato",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1006,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Vibrato",
							"parameter_exponent": 2.0,
							"parameter_info": "Depth of each note's own vibrato, which fades in within half a second. A finger set to Shake adds up to 60 cents, and the filter trembles along. Range 0 to 100 ct, default 0 ct.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Vibrato ct",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Vibrato",
							"parameter_type": 0,
							"parameter_units": "ct",
							"parameter_unitstyle": 9
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-129",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						535,
						159,
						22
					],
					"text": "prepend param vibrato"
				}
			},
			{
				"box": {
					"id": "obj-130",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						540,
						470,
						46,
						48
					],
					"varname": "vibrato_rate",
					"parameter_enable": 1,
					"annotation": "Speed of each note's own LFO, for Vibrato, Filter LFO and Shake. Range 0.05 to 12 Hz, default 5.2 Hz.",
					"annotation_name": "Vibrato Rate",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1056,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Vibrato Rate",
							"parameter_exponent": 2.0,
							"parameter_info": "Speed of each note's own LFO, for Vibrato, Filter LFO and Shake. Range 0.05 to 12 Hz, default 5.2 Hz.",
							"parameter_initial": [
								5.2
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Vibrato Rate Hz",
							"parameter_mmax": 12.0,
							"parameter_mmin": 0.05,
							"parameter_modmode": 3,
							"parameter_shortname": "Vib Rate",
							"parameter_type": 0,
							"parameter_unitstyle": 3
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-131",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						535,
						194,
						22
					],
					"text": "prepend param vibrato_rate"
				}
			},
			{
				"box": {
					"id": "obj-132",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						670,
						470,
						46,
						48
					],
					"varname": "lfo_filter",
					"parameter_enable": 1,
					"annotation": "The LFO of each note also moves its filter, by up to an octave and a half up and down. Range 0 to 100 %, default 0 %.",
					"annotation_name": "Filter LFO",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1106,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Filter LFO",
							"parameter_info": "The LFO of each note also moves its filter, by up to an octave and a half up and down. Range 0 to 100 %, default 0 %.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Filter LFO %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Filt LFO",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-133",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						535,
						180,
						22
					],
					"text": "prepend param lfo_filter"
				}
			},
			{
				"box": {
					"id": "obj-134",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						800,
						470,
						46,
						48
					],
					"varname": "wobble",
					"parameter_enable": 1,
					"annotation": "Depth of the LFO that all notes share. It moves what Wobble To says. Below 0 it starts the other way. Range -100 to 100 %, default 0 %.",
					"annotation_name": "Wobble",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1006,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Wobble",
							"parameter_info": "Depth of the LFO that all notes share. It moves what Wobble To says. Below 0 it starts the other way. Range -100 to 100 %, default 0 %.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Wobble %",
							"parameter_mmax": 100.0,
							"parameter_mmin": -100.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Wobble",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-135",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						800,
						535,
						152,
						22
					],
					"text": "prepend param wobble"
				}
			},
			{
				"box": {
					"id": "obj-136",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						930,
						470,
						46,
						16
					],
					"varname": "wobble_to",
					"parameter_enable": 1,
					"annotation": "What Wobble moves: the filter by up to three octaves, the level down to silence, or the pitch by up to an octave. Choices: Filter, Level, Pitch. Default Filter.",
					"annotation_name": "Wobble To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1006,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Wobble To",
							"parameter_enum": [
								"Filter",
								"Level",
								"Pitch"
							],
							"parameter_info": "What Wobble moves: the filter by up to three octaves, the level down to silence, or the pitch by up to an octave. Choices: Filter, Level, Pitch. Default Filter.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Wobble To",
							"parameter_mmax": 2,
							"parameter_modmode": 0,
							"parameter_shortname": "Wob To",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-137",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						930,
						535,
						173,
						22
					],
					"text": "prepend param wobble_to"
				}
			},
			{
				"box": {
					"id": "obj-138",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						1060,
						470,
						46,
						16
					],
					"varname": "wobble_shape",
					"parameter_enable": 1,
					"annotation": "Wave of the shared LFO: Sine, falling Saw, Square, or a new Random level at every turn. Choices: Sine, Saw, Square, Random. Default Sine.",
					"annotation_name": "Wobble Shape",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1056,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Wobble Shape",
							"parameter_enum": [
								"Sine",
								"Saw",
								"Square",
								"Random"
							],
							"parameter_info": "Wave of the shared LFO: Sine, falling Saw, Square, or a new Random level at every turn. Choices: Sine, Saw, Square, Random. Default Sine.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Wobble Shape",
							"parameter_mmax": 3,
							"parameter_modmode": 0,
							"parameter_shortname": "Shape",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-139",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1060,
						535,
						194,
						22
					],
					"text": "prepend param wobble_shape"
				}
			},
			{
				"box": {
					"id": "obj-140",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						20,
						560,
						46,
						16
					],
					"varname": "wobble_sync",
					"parameter_enable": 1,
					"annotation": "Speed of Wobble as a note value at the tempo of the Set. Free uses Wobble Rate. It begins again with the first key after a rest. Choices: Free, 1/1, 1/2, 1/4, 1/8, 1/8 T, 1/16. Default Free.",
					"annotation_name": "Wobble Sync",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1106,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Wobble Sync",
							"parameter_enum": [
								"Free",
								"1/1",
								"1/2",
								"1/4",
								"1/8",
								"1/8 T",
								"1/16"
							],
							"parameter_info": "Speed of Wobble as a note value at the tempo of the Set. Free uses Wobble Rate. It begins again with the first key after a rest. Choices: Free, 1/1, 1/2, 1/4, 1/8, 1/8 T, 1/16. Default Free.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Wobble Sync",
							"parameter_mmax": 6,
							"parameter_modmode": 0,
							"parameter_shortname": "Sync",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-141",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						625,
						187,
						22
					],
					"text": "prepend param wobble_sync"
				}
			},
			{
				"box": {
					"id": "obj-142",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						150,
						560,
						46,
						48
					],
					"varname": "wobble_rate",
					"parameter_enable": 1,
					"annotation": "Speed of the shared LFO when Wobble Sync is Free. Range 0.05 to 20 Hz, default 4 Hz.",
					"annotation_name": "Wobble Rate",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1056,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Wobble Rate",
							"parameter_exponent": 3.0,
							"parameter_info": "Speed of the shared LFO when Wobble Sync is Free. Range 0.05 to 20 Hz, default 4 Hz.",
							"parameter_initial": [
								4
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Wobble Rate Hz",
							"parameter_mmax": 20.0,
							"parameter_mmin": 0.05,
							"parameter_modmode": 3,
							"parameter_shortname": "Wob Rate",
							"parameter_type": 0,
							"parameter_unitstyle": 3
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-143",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						625,
						187,
						22
					],
					"text": "prepend param wobble_rate"
				}
			},
			{
				"box": {
					"id": "obj-144",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						280,
						560,
						46,
						48
					],
					"varname": "glide",
					"parameter_enable": 1,
					"annotation": "Time to slide to a new note. In Legato only keys that overlap slide. In Poly every note slides from the one its voice played last. Range 0 to 3000 ms, default 0 ms.",
					"annotation_name": "Glide",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1636,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Glide",
							"parameter_exponent": 3.0,
							"parameter_info": "Time to slide to a new note. In Legato only keys that overlap slide. In Poly every note slides from the one its voice played last. Range 0 to 3000 ms, default 0 ms.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Glide ms",
							"parameter_mmax": 3000.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Glide",
							"parameter_type": 0,
							"parameter_unitstyle": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-145",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						625,
						145,
						22
					],
					"text": "prepend param glide"
				}
			},
			{
				"box": {
					"id": "obj-146",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						410,
						560,
						46,
						48
					],
					"varname": "tune",
					"parameter_enable": 1,
					"annotation": "Transposes the keyboard, also notes that sound. -12 is an octave lower. Range -24 to 24 st, default 0 st.",
					"annotation_name": "Tune",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1686,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Tune",
							"parameter_info": "Transposes the keyboard, also notes that sound. -12 is an octave lower. Range -24 to 24 st, default 0 st.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Tune st",
							"parameter_mmax": 24.0,
							"parameter_mmin": -24.0,
							"parameter_modmode": 4,
							"parameter_shortname": "Tune",
							"parameter_type": 1,
							"parameter_unitstyle": 7
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-147",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						625,
						138,
						22
					],
					"text": "prepend param tune"
				}
			},
			{
				"box": {
					"id": "obj-148",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						540,
						560,
						46,
						48
					],
					"varname": "drift",
					"parameter_enable": 1,
					"annotation": "How much notes differ in tuning, brightness and timing. 0 is a computer, 25 a well-kept instrument, 100 one that needs service. Range 0 to 100 %, default 25 %.",
					"annotation_name": "Drift",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						946,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Drift",
							"parameter_info": "How much notes differ in tuning, brightness and timing. 0 is a computer, 25 a well-kept instrument, 100 one that needs service. Range 0 to 100 %, default 25 %.",
							"parameter_initial": [
								25
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Drift %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Drift",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-149",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						625,
						145,
						22
					],
					"text": "prepend param drift"
				}
			},
			{
				"box": {
					"id": "obj-150",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						670,
						560,
						46,
						48
					],
					"varname": "chorus",
					"parameter_enable": 1,
					"annotation": "Two slowly moving copies, left and right. Makes strings and pads wide. Range 0 to 100 %, default 20 %.",
					"annotation_name": "Chorus",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1216,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Chorus",
							"parameter_info": "Two slowly moving copies, left and right. Makes strings and pads wide. Range 0 to 100 %, default 20 %.",
							"parameter_initial": [
								20
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Chorus %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Chorus",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-151",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						625,
						152,
						22
					],
					"text": "prepend param chorus"
				}
			},
			{
				"box": {
					"id": "obj-152",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						800,
						560,
						46,
						48
					],
					"varname": "echo",
					"parameter_enable": 1,
					"annotation": "Level of the echoes, and how long they go on. They change sides. Range 0 to 100 %, default 0 %.",
					"annotation_name": "Echo",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1166,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Echo",
							"parameter_info": "Level of the echoes, and how long they go on. They change sides. Range 0 to 100 %, default 0 %.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Echo %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Echo",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-153",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						800,
						625,
						138,
						22
					],
					"text": "prepend param echo"
				}
			},
			{
				"box": {
					"id": "obj-154",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						930,
						560,
						96,
						16
					],
					"varname": "echo_time",
					"parameter_enable": 1,
					"annotation": "Note lengths use the Set tempo. Choose milliseconds for a fixed time. What would be longer than 1.9 seconds is halved. Choices: 1/16, 1/8 triplet, 1/8, 1/8 dotted, 1/4, 1/4 dotted, 125 ms, 250 ms, 375 ms, 500 ms, 750 ms, 1000 ms. Default 1/8 dotted.",
					"annotation_name": "Echo Time",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1166,
						142,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Echo Time",
							"parameter_enum": [
								"1/16",
								"1/8 triplet",
								"1/8",
								"1/8 dotted",
								"1/4",
								"1/4 dotted",
								"125 ms",
								"250 ms",
								"375 ms",
								"500 ms",
								"750 ms",
								"1000 ms"
							],
							"parameter_info": "Note lengths use the Set tempo. Choose milliseconds for a fixed time. What would be longer than 1.9 seconds is halved. Choices: 1/16, 1/8 triplet, 1/8, 1/8 dotted, 1/4, 1/4 dotted, 125 ms, 250 ms, 375 ms, 500 ms, 750 ms, 1000 ms. Default 1/8 dotted.",
							"parameter_initial": [
								3
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Echo Time",
							"parameter_mmax": 11,
							"parameter_modmode": 0,
							"parameter_shortname": "Echo Time",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-155",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						930,
						625,
						173,
						22
					],
					"text": "prepend param echo_time"
				}
			},
			{
				"box": {
					"id": "obj-156",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						1060,
						560,
						46,
						48
					],
					"varname": "room",
					"parameter_enable": 1,
					"annotation": "Amount of a small room around the sound. Range 0 to 100 %, default 15 %.",
					"annotation_name": "Room",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1266,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Room",
							"parameter_info": "Amount of a small room around the sound. Range 0 to 100 %, default 15 %.",
							"parameter_initial": [
								15
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Room %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Room",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-157",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1060,
						625,
						138,
						22
					],
					"text": "prepend param room"
				}
			},
			{
				"box": {
					"id": "obj-158",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						20,
						650,
						46,
						48
					],
					"varname": "level",
					"parameter_enable": 1,
					"annotation": "Output level, after everything else. A limiter behind it keeps every sound below full scale. Range -24 to 12 dB, default -2 dB.",
					"annotation_name": "Output",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1216,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Output",
							"parameter_info": "Output level, after everything else. A limiter behind it keeps every sound below full scale. Range -24 to 12 dB, default -2 dB.",
							"parameter_initial": [
								-2
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Output dB",
							"parameter_mmax": 12.0,
							"parameter_mmin": -24.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Output",
							"parameter_type": 0,
							"parameter_unitstyle": 4
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-159",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						715,
						145,
						22
					],
					"text": "prepend param level"
				}
			},
			{
				"box": {
					"id": "obj-160",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						150,
						650,
						46,
						48
					],
					"varname": "rest",
					"parameter_enable": 1,
					"annotation": "Level of a key that is held but not pressed. Turn it down and lead Press to Level, and pressure brings each note in like a bow. Range 0 to 100 %, default 100 %.",
					"annotation_name": "Rest Level",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1426,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Rest Level",
							"parameter_info": "Level of a key that is held but not pressed. Turn it down and lead Press to Level, and pressure brings each note in like a bow. Range 0 to 100 %, default 100 %.",
							"parameter_initial": [
								100
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Rest Level %",
							"parameter_mmax": 100.0,
							"parameter_mmin": 0.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Rest",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-161",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						715,
						138,
						22
					],
					"text": "prepend param rest"
				}
			},
			{
				"box": {
					"id": "obj-162",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						280,
						650,
						46,
						16
					],
					"varname": "press_to",
					"parameter_enable": 1,
					"annotation": "What this changes: pressing a held pad or key. Pitch moves it by up to an octave. Bright opens the filter by up to four octaves, Reson adds Resonance, or takes it away and closes the filter a little, Ring makes a note fade up to six times as slowly or as fast, Level fades or doubles it. Each note follows its own finger. Wobble moves all notes. Choices: Off, Pitch, Bright, Level, Shake, Reson, Detune, Pulse, Drive, Wobble, Ring. Default Bright.",
					"annotation_name": "Press To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1326,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Press To",
							"parameter_enum": [
								"Off",
								"Pitch",
								"Bright",
								"Level",
								"Shake",
								"Reson",
								"Detune",
								"Pulse",
								"Drive",
								"Wobble",
								"Ring"
							],
							"parameter_info": "What this changes: pressing a held pad or key. Pitch moves it by up to an octave. Bright opens the filter by up to four octaves, Reson adds Resonance, or takes it away and closes the filter a little, Ring makes a note fade up to six times as slowly or as fast, Level fades or doubles it. Each note follows its own finger. Wobble moves all notes. Choices: Off, Pitch, Bright, Level, Shake, Reson, Detune, Pulse, Drive, Wobble, Ring. Default Bright.",
							"parameter_initial": [
								2
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Press To",
							"parameter_mmax": 10,
							"parameter_modmode": 0,
							"parameter_shortname": "Press To",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-163",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						715,
						166,
						22
					],
					"text": "prepend param press_to"
				}
			},
			{
				"box": {
					"id": "obj-164",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						410,
						650,
						46,
						48
					],
					"varname": "press_amt",
					"parameter_enable": 1,
					"annotation": "Pressing a held pad or key counts this much. Below 0 it works the other way round. Range -100 to 100 %, default 45 %.",
					"annotation_name": "Press Depth",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1326,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Press Depth",
							"parameter_info": "Pressing a held pad or key counts this much. Below 0 it works the other way round. Range -100 to 100 %, default 45 %.",
							"parameter_initial": [
								45
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Press Depth %",
							"parameter_mmax": 100.0,
							"parameter_mmin": -100.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Press",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-165",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						715,
						173,
						22
					],
					"text": "prepend param press_amt"
				}
			},
			{
				"box": {
					"id": "obj-166",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						540,
						650,
						46,
						48
					],
					"varname": "press_curve",
					"parameter_enable": 1,
					"annotation": "Above 0 the first part of the way does little and the end does a lot. Below 0 a light touch is enough. Range -100 to 100 %, default 0 %.",
					"annotation_name": "Press Curve",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1326,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Press Curve",
							"parameter_info": "Above 0 the first part of the way does little and the end does a lot. Below 0 a light touch is enough. Range -100 to 100 %, default 0 %.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Press Curve %",
							"parameter_mmax": 100.0,
							"parameter_mmin": -100.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Press Crv",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-167",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						715,
						187,
						22
					],
					"text": "prepend param press_curve"
				}
			},
			{
				"box": {
					"id": "obj-168",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						670,
						650,
						46,
						16
					],
					"varname": "slide_to",
					"parameter_enable": 1,
					"annotation": "What this changes: moving a finger up the pad. Pitch moves it by up to an octave. Bright opens the filter by up to four octaves, Reson adds Resonance, or takes it away and closes the filter a little, Ring makes a note fade up to six times as slowly or as fast, Level fades or doubles it. Each note follows its own finger. Wobble moves all notes. Slide counts from where the finger landed. Choices: Off, Pitch, Bright, Level, Shake, Reson, Detune, Pulse, Drive, Wobble, Ring. Default Reson.",
					"annotation_name": "Slide To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1376,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Slide To",
							"parameter_enum": [
								"Off",
								"Pitch",
								"Bright",
								"Level",
								"Shake",
								"Reson",
								"Detune",
								"Pulse",
								"Drive",
								"Wobble",
								"Ring"
							],
							"parameter_info": "What this changes: moving a finger up the pad. Pitch moves it by up to an octave. Bright opens the filter by up to four octaves, Reson adds Resonance, or takes it away and closes the filter a little, Ring makes a note fade up to six times as slowly or as fast, Level fades or doubles it. Each note follows its own finger. Wobble moves all notes. Slide counts from where the finger landed. Choices: Off, Pitch, Bright, Level, Shake, Reson, Detune, Pulse, Drive, Wobble, Ring. Default Reson.",
							"parameter_initial": [
								5
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Slide To",
							"parameter_mmax": 10,
							"parameter_modmode": 0,
							"parameter_shortname": "Slide To",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-169",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						715,
						166,
						22
					],
					"text": "prepend param slide_to"
				}
			},
			{
				"box": {
					"id": "obj-170",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						800,
						650,
						46,
						48
					],
					"varname": "slide_amt",
					"parameter_enable": 1,
					"annotation": "Moving a finger up the pad counts this much. Below 0 it works the other way round. Range -100 to 100 %, default 80 %.",
					"annotation_name": "Slide Depth",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1376,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Slide Depth",
							"parameter_info": "Moving a finger up the pad counts this much. Below 0 it works the other way round. Range -100 to 100 %, default 80 %.",
							"parameter_initial": [
								80
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Slide Depth %",
							"parameter_mmax": 100.0,
							"parameter_mmin": -100.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Slide",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-171",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						800,
						715,
						173,
						22
					],
					"text": "prepend param slide_amt"
				}
			},
			{
				"box": {
					"id": "obj-172",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						930,
						650,
						46,
						48
					],
					"varname": "slide_curve",
					"parameter_enable": 1,
					"annotation": "Above 0 the first part of the way does little and the end does a lot. Below 0 a light touch is enough. Range -100 to 100 %, default 0 %.",
					"annotation_name": "Slide Curve",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1376,
						77,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Slide Curve",
							"parameter_info": "Above 0 the first part of the way does little and the end does a lot. Below 0 a light touch is enough. Range -100 to 100 %, default 0 %.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Slide Curve %",
							"parameter_mmax": 100.0,
							"parameter_mmin": -100.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Slide Crv",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-173",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						930,
						715,
						187,
						22
					],
					"text": "prepend param slide_curve"
				}
			},
			{
				"box": {
					"id": "obj-174",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						1060,
						650,
						46,
						16
					],
					"varname": "side_to",
					"parameter_enable": 1,
					"annotation": "What this changes: moving a finger left or right on the pad. Pitch bends the note as far as the pad or wheel says. Bright opens the filter by up to four octaves, Reson adds Resonance, or takes it away and closes the filter a little, Ring makes a note fade up to six times as slowly or as fast, Level fades or doubles it. Each note follows its own finger. Wobble moves all notes. Choices: Off, Pitch, Bright, Level, Shake, Reson, Detune, Pulse, Drive, Wobble, Ring. Default Pitch.",
					"annotation_name": "Side To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1426,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Side To",
							"parameter_enum": [
								"Off",
								"Pitch",
								"Bright",
								"Level",
								"Shake",
								"Reson",
								"Detune",
								"Pulse",
								"Drive",
								"Wobble",
								"Ring"
							],
							"parameter_info": "What this changes: moving a finger left or right on the pad. Pitch bends the note as far as the pad or wheel says. Bright opens the filter by up to four octaves, Reson adds Resonance, or takes it away and closes the filter a little, Ring makes a note fade up to six times as slowly or as fast, Level fades or doubles it. Each note follows its own finger. Wobble moves all notes. Choices: Off, Pitch, Bright, Level, Shake, Reson, Detune, Pulse, Drive, Wobble, Ring. Default Pitch.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Side To",
							"parameter_mmax": 10,
							"parameter_modmode": 0,
							"parameter_shortname": "Side To",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-175",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1060,
						715,
						159,
						22
					],
					"text": "prepend param side_to"
				}
			},
			{
				"box": {
					"id": "obj-176",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						20,
						740,
						46,
						48
					],
					"varname": "side_amt",
					"parameter_enable": 1,
					"annotation": "Moving a finger left or right on the pad counts this much. Below 0 it works the other way round. Range -100 to 100 %, default 100 %.",
					"annotation_name": "Side Depth",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1426,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Side Depth",
							"parameter_info": "Moving a finger left or right on the pad counts this much. Below 0 it works the other way round. Range -100 to 100 %, default 100 %.",
							"parameter_initial": [
								100
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Side Depth %",
							"parameter_mmax": 100.0,
							"parameter_mmin": -100.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Side",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-177",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						805,
						166,
						22
					],
					"text": "prepend param side_amt"
				}
			},
			{
				"box": {
					"id": "obj-178",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						150,
						740,
						46,
						16
					],
					"varname": "strip_to",
					"parameter_enable": 1,
					"annotation": "What this changes: the touch strip or pitch wheel. Pitch bends the note as far as the pad or wheel says. Bright opens the filter by up to four octaves, Reson adds Resonance, or takes it away and closes the filter a little, Ring makes a note fade up to six times as slowly or as fast, Level fades or doubles it. Each note follows its own finger. Wobble moves all notes. Choices: Off, Pitch, Bright, Level, Shake, Reson, Detune, Pulse, Drive, Wobble, Ring. Default Pitch.",
					"annotation_name": "Strip To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1476,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Strip To",
							"parameter_enum": [
								"Off",
								"Pitch",
								"Bright",
								"Level",
								"Shake",
								"Reson",
								"Detune",
								"Pulse",
								"Drive",
								"Wobble",
								"Ring"
							],
							"parameter_info": "What this changes: the touch strip or pitch wheel. Pitch bends the note as far as the pad or wheel says. Bright opens the filter by up to four octaves, Reson adds Resonance, or takes it away and closes the filter a little, Ring makes a note fade up to six times as slowly or as fast, Level fades or doubles it. Each note follows its own finger. Wobble moves all notes. Choices: Off, Pitch, Bright, Level, Shake, Reson, Detune, Pulse, Drive, Wobble, Ring. Default Pitch.",
							"parameter_initial": [
								1
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Strip To",
							"parameter_mmax": 10,
							"parameter_modmode": 0,
							"parameter_shortname": "Strip To",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-179",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						805,
						166,
						22
					],
					"text": "prepend param strip_to"
				}
			},
			{
				"box": {
					"id": "obj-180",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						280,
						740,
						46,
						48
					],
					"varname": "strip_amt",
					"parameter_enable": 1,
					"annotation": "The touch strip or pitch wheel counts this much. Below 0 it works the other way round. Range -100 to 100 %, default 100 %.",
					"annotation_name": "Strip Depth",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1476,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Strip Depth",
							"parameter_info": "The touch strip or pitch wheel counts this much. Below 0 it works the other way round. Range -100 to 100 %, default 100 %.",
							"parameter_initial": [
								100
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Strip Depth %",
							"parameter_mmax": 100.0,
							"parameter_mmin": -100.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Strip",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-181",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						280,
						805,
						173,
						22
					],
					"text": "prepend param strip_amt"
				}
			},
			{
				"box": {
					"id": "obj-182",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						410,
						740,
						46,
						16
					],
					"varname": "wheel_to",
					"parameter_enable": 1,
					"annotation": "What this changes: the mod wheel. Pitch moves it by up to an octave. Bright opens the filter by up to four octaves, Reson adds Resonance, or takes it away and closes the filter a little, Ring makes a note fade up to six times as slowly or as fast, Level fades or doubles it. Each note follows its own finger. Wobble moves all notes. Choices: Off, Pitch, Bright, Level, Shake, Reson, Detune, Pulse, Drive, Wobble, Ring. Default Shake.",
					"annotation_name": "Wheel To",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1526,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Wheel To",
							"parameter_enum": [
								"Off",
								"Pitch",
								"Bright",
								"Level",
								"Shake",
								"Reson",
								"Detune",
								"Pulse",
								"Drive",
								"Wobble",
								"Ring"
							],
							"parameter_info": "What this changes: the mod wheel. Pitch moves it by up to an octave. Bright opens the filter by up to four octaves, Reson adds Resonance, or takes it away and closes the filter a little, Ring makes a note fade up to six times as slowly or as fast, Level fades or doubles it. Each note follows its own finger. Wobble moves all notes. Choices: Off, Pitch, Bright, Level, Shake, Reson, Detune, Pulse, Drive, Wobble, Ring. Default Shake.",
							"parameter_initial": [
								4
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Wheel To",
							"parameter_mmax": 10,
							"parameter_modmode": 0,
							"parameter_shortname": "Wheel To",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-183",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						410,
						805,
						166,
						22
					],
					"text": "prepend param wheel_to"
				}
			},
			{
				"box": {
					"id": "obj-184",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						540,
						740,
						46,
						48
					],
					"varname": "wheel_amt",
					"parameter_enable": 1,
					"annotation": "The mod wheel counts this much. Below 0 it works the other way round. Range -100 to 100 %, default 80 %.",
					"annotation_name": "Wheel Depth",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1526,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Wheel Depth",
							"parameter_info": "The mod wheel counts this much. Below 0 it works the other way round. Range -100 to 100 %, default 80 %.",
							"parameter_initial": [
								80
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Wheel Depth %",
							"parameter_mmax": 100.0,
							"parameter_mmin": -100.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Wheel",
							"parameter_type": 0,
							"parameter_unitstyle": 5
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-185",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						540,
						805,
						173,
						22
					],
					"text": "prepend param wheel_amt"
				}
			},
			{
				"box": {
					"id": "obj-186",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						670,
						740,
						96,
						16
					],
					"varname": "chord",
					"parameter_enable": 1,
					"annotation": "Adds notes to every key. They follow the finger on that key. Last Held plays the keys you last held together, from the key you press now. Choices: Off, Octave, Fifth, Power, Major, Minor, Sus 2, Sus 4, Dim, Aug, Major 6, Minor 6, Major 7, Minor 7, Seventh, Major 9, Minor 9, Ninth, Last Held. Default Off.",
					"annotation_name": "Chord",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1586,
						142,
						96,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Chord",
							"parameter_enum": [
								"Off",
								"Octave",
								"Fifth",
								"Power",
								"Major",
								"Minor",
								"Sus 2",
								"Sus 4",
								"Dim",
								"Aug",
								"Major 6",
								"Minor 6",
								"Major 7",
								"Minor 7",
								"Seventh",
								"Major 9",
								"Minor 9",
								"Ninth",
								"Last Held"
							],
							"parameter_info": "Adds notes to every key. They follow the finger on that key. Last Held plays the keys you last held together, from the key you press now. Choices: Off, Octave, Fifth, Power, Major, Minor, Sus 2, Sus 4, Dim, Aug, Major 6, Minor 6, Major 7, Minor 7, Seventh, Major 9, Minor 9, Ninth, Last Held. Default Off.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Chord",
							"parameter_mmax": 18,
							"parameter_modmode": 0,
							"parameter_shortname": "Chord",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-187",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						670,
						805,
						145,
						22
					],
					"text": "prepend param chord"
				}
			},
			{
				"box": {
					"id": "obj-188",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						800,
						740,
						46,
						16
					],
					"varname": "spread",
					"parameter_enable": 1,
					"annotation": "Close keeps the added notes together, Open lifts every second one by an octave, Wide spreads them over three octaves. Choices: Close, Open, Wide. Default Close.",
					"annotation_name": "Spread",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1686,
						142,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Spread",
							"parameter_enum": [
								"Close",
								"Open",
								"Wide"
							],
							"parameter_info": "Close keeps the added notes together, Open lifts every second one by an octave, Wide spreads them over three octaves. Choices: Close, Open, Wide. Default Close.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Spread",
							"parameter_mmax": 2,
							"parameter_modmode": 0,
							"parameter_shortname": "Spread",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-189",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						800,
						805,
						152,
						22
					],
					"text": "prepend param spread"
				}
			},
			{
				"box": {
					"id": "obj-190",
					"maxclass": "live.dial",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"",
						"float"
					],
					"patching_rect": [
						930,
						740,
						46,
						48
					],
					"varname": "strum",
					"parameter_enable": 1,
					"annotation": "Time from one note of the chord to the next, from below. Below 0 it begins at the top. Let go early and the rest is not played. Range -200 to 200 ms, default 0 ms.",
					"annotation_name": "Strum",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1586,
						24,
						46,
						48
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Strum",
							"parameter_info": "Time from one note of the chord to the next, from below. Below 0 it begins at the top. Let go early and the rest is not played. Range -200 to 200 ms, default 0 ms.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Strum ms",
							"parameter_mmax": 200.0,
							"parameter_mmin": -200.0,
							"parameter_modmode": 3,
							"parameter_shortname": "Strum",
							"parameter_type": 0,
							"parameter_unitstyle": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activedialcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activefgdialcolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"activeneedlecolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-191",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						930,
						805,
						145,
						22
					],
					"text": "prepend param strum"
				}
			},
			{
				"box": {
					"id": "obj-192",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						1060,
						740,
						46,
						16
					],
					"varname": "mode",
					"parameter_enable": 1,
					"annotation": "Poly plays all keys. Mono plays one key at a time, and each new key strikes again. Legato strikes only when no other key is down, else it moves the pitch. Choices: Poly, Mono, Legato. Default Poly.",
					"annotation_name": "Voices",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1586,
						99,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Voices",
							"parameter_enum": [
								"Poly",
								"Mono",
								"Legato"
							],
							"parameter_info": "Poly plays all keys. Mono plays one key at a time, and each new key strikes again. Legato strikes only when no other key is down, else it moves the pitch. Choices: Poly, Mono, Legato. Default Poly.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Voices",
							"parameter_mmax": 2,
							"parameter_modmode": 0,
							"parameter_shortname": "Voices",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-193",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1060,
						805,
						138,
						22
					],
					"text": "prepend param mode"
				}
			},
			{
				"box": {
					"id": "obj-194",
					"maxclass": "live.menu",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"",
						"",
						"float"
					],
					"patching_rect": [
						20,
						830,
						46,
						16
					],
					"varname": "priority",
					"parameter_enable": 1,
					"annotation": "Which key sounds in Mono and Legato when several are down: the last, the lowest or the highest. Choices: Last, Low, High. Default Last.",
					"annotation_name": "Priority",
					"fontname": "Ableton Sans Medium",
					"fontsize": 10.0,
					"presentation": 1,
					"presentation_rect": [
						1636,
						99,
						46,
						16
					],
					"saved_attribute_attributes": {
						"valueof": {
							"parameter_annotation_name": "Priority",
							"parameter_enum": [
								"Last",
								"Low",
								"High"
							],
							"parameter_info": "Which key sounds in Mono and Legato when several are down: the last, the lowest or the highest. Choices: Last, Low, High. Default Last.",
							"parameter_initial": [
								0
							],
							"parameter_initial_enable": 1,
							"parameter_linknames": 0,
							"parameter_longname": "Priority",
							"parameter_mmax": 2,
							"parameter_modmode": 0,
							"parameter_shortname": "Priority",
							"parameter_type": 2
						}
					},
					"textcolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"bordercolor": [
						0.698039,
						0.737255,
						0.721569,
						1.0
					],
					"focusbordercolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					],
					"activebgcolor": [
						0.956863,
						0.968627,
						0.960784,
						1.0
					],
					"hltcolor": [
						0.835294,
						0.968627,
						0.556863,
						1.0
					],
					"tricolor": [
						0.070588,
						0.109804,
						0.101961,
						1.0
					]
				}
			},
			{
				"box": {
					"id": "obj-195",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						895,
						166,
						22
					],
					"text": "prepend param priority"
				}
			},
			{
				"box": {
					"id": "obj-196",
					"maxclass": "newobj",
					"numinlets": 62,
					"numoutlets": 62,
					"outlettype": [
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						"",
						""
					],
					"patching_rect": [
						1000,
						800,
						600,
						22
					],
					"text": "route pads keys brass leads basses plucks cutoff resonance filter_env attack release detune drive width wave_1 wave_2 balance pitch_2 pulse_width pulse_motion sub_osc hiss slope key_follow filter_attack filter_decay filter_sustain decay sustain touch vibrato vibrato_rate lfo_filter wobble wobble_to wobble_shape wobble_sync wobble_rate glide tune drift chorus echo echo_time room level rest press_to press_amt press_curve slide_to slide_amt slide_curve side_to side_amt strip_to strip_amt wheel_to wheel_amt mode priority"
				}
			},
			{
				"box": {
					"id": "obj-197",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1000,
						830,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-198",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1090,
						830,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-199",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1180,
						830,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-200",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1270,
						830,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-201",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1360,
						830,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-202",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1450,
						830,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-203",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1540,
						830,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-204",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1630,
						830,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-205",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1720,
						830,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-206",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1000,
						856,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-207",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1090,
						856,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-208",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1180,
						856,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-209",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1270,
						856,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-210",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1360,
						856,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-211",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1450,
						856,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-212",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1540,
						856,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-213",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1630,
						856,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-214",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1720,
						856,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-215",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1000,
						882,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-216",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1090,
						882,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-217",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1180,
						882,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-218",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1270,
						882,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-219",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1360,
						882,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-220",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1450,
						882,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-221",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1540,
						882,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-222",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1630,
						882,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-223",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1720,
						882,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-224",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1000,
						908,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-225",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1090,
						908,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-226",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1180,
						908,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-227",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1270,
						908,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-228",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1360,
						908,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-229",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1450,
						908,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-230",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1540,
						908,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-231",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1630,
						908,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-232",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1720,
						908,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-233",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1000,
						934,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-234",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1090,
						934,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-235",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1180,
						934,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-236",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1270,
						934,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-237",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1360,
						934,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-238",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1450,
						934,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-239",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1540,
						934,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-240",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1630,
						934,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-241",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1720,
						934,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-242",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1000,
						960,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-243",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1090,
						960,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-244",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1180,
						960,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-245",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1270,
						960,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-246",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1360,
						960,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-247",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1450,
						960,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-248",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1540,
						960,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-249",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1630,
						960,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-250",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1720,
						960,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-251",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1000,
						986,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-252",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1090,
						986,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-253",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1180,
						986,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-254",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1270,
						986,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-255",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1360,
						986,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-256",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1450,
						986,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-257",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1540,
						986,
						89,
						22
					],
					"text": "prepend set"
				}
			},
			{
				"box": {
					"id": "obj-258",
					"maxclass": "newobj",
					"numinlets": 7,
					"numoutlets": 7,
					"outlettype": [
						"",
						"",
						"",
						"",
						"",
						"",
						""
					],
					"patching_rect": [
						1640,
						60,
						278,
						22
					],
					"text": "route ground card line text muted glow"
				}
			},
			{
				"box": {
					"id": "obj-259",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						100,
						173,
						22
					],
					"text": "bgfillcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-260",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						130,
						173,
						22
					],
					"text": "bgfillcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-261",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						160,
						159,
						22
					],
					"text": "textcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-262",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						190,
						159,
						22
					],
					"text": "textcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-263",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						220,
						173,
						22
					],
					"text": "bordercolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-264",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						250,
						208,
						22
					],
					"text": "focusbordercolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-265",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						280,
						187,
						22
					],
					"text": "activebgcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-266",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						310,
						152,
						22
					],
					"text": "hltcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-267",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						340,
						152,
						22
					],
					"text": "tricolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-268",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						370,
						201,
						22
					],
					"text": "activedialcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-269",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						400,
						215,
						22
					],
					"text": "activefgdialcolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-270",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						430,
						215,
						22
					],
					"text": "activeneedlecolor $1 $2 $3 $4"
				}
			},
			{
				"box": {
					"id": "obj-271",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						1640,
						460,
						215,
						22
					],
					"text": "activeslidercolor $1 $2 $3 $4"
				}
			}
		],
		"lines": [
			{
				"patchline": {
					"source": [
						"obj-7",
						0
					],
					"destination": [
						"obj-5",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-5",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-2",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-2",
						1
					],
					"destination": [
						"obj-8",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-11",
						0
					],
					"destination": [
						"obj-9",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-9",
						0
					],
					"destination": [
						"obj-8",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-8",
						0
					],
					"destination": [
						"obj-10",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-10",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-6",
						0
					],
					"destination": [
						"obj-13",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-12",
						0
					],
					"destination": [
						"obj-13",
						1
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-6",
						4
					],
					"destination": [
						"obj-12",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-6",
						1
					],
					"destination": [
						"obj-14",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-13",
						0
					],
					"destination": [
						"obj-14",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-14",
						0
					],
					"destination": [
						"obj-15",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-13",
						1
					],
					"destination": [
						"obj-14",
						1
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-14",
						1
					],
					"destination": [
						"obj-15",
						1
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-6",
						3
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-6",
						5
					],
					"destination": [
						"obj-16",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-16",
						0
					],
					"destination": [
						"obj-17",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-17",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-18",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-2",
						0
					],
					"destination": [
						"obj-19",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-19",
						0
					],
					"destination": [
						"obj-20",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-20",
						0
					],
					"destination": [
						"obj-21",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-21",
						0
					],
					"destination": [
						"obj-22",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-22",
						0
					],
					"destination": [
						"obj-23",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-23",
						0
					],
					"destination": [
						"obj-18",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-21",
						1
					],
					"destination": [
						"obj-23",
						1
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-14",
						2
					],
					"destination": [
						"obj-24",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-24",
						0
					],
					"destination": [
						"obj-25",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-25",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-14",
						3
					],
					"destination": [
						"obj-26",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-26",
						0
					],
					"destination": [
						"obj-27",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-27",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-68",
						0
					],
					"destination": [
						"obj-69",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-69",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-69",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-70",
						0
					],
					"destination": [
						"obj-71",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-71",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-71",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-72",
						0
					],
					"destination": [
						"obj-73",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-73",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-73",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-74",
						0
					],
					"destination": [
						"obj-75",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-75",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-75",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-76",
						0
					],
					"destination": [
						"obj-77",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-77",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-77",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-78",
						0
					],
					"destination": [
						"obj-79",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-79",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-79",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-80",
						0
					],
					"destination": [
						"obj-81",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-81",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-81",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-82",
						0
					],
					"destination": [
						"obj-83",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-83",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-83",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-84",
						0
					],
					"destination": [
						"obj-85",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-85",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-85",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-86",
						0
					],
					"destination": [
						"obj-87",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-87",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-87",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-88",
						0
					],
					"destination": [
						"obj-89",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-89",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-89",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-90",
						0
					],
					"destination": [
						"obj-91",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-91",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-91",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-92",
						0
					],
					"destination": [
						"obj-93",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-93",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-93",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-94",
						0
					],
					"destination": [
						"obj-95",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-95",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-95",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-96",
						0
					],
					"destination": [
						"obj-97",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-97",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-97",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-98",
						0
					],
					"destination": [
						"obj-99",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-99",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-99",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-100",
						0
					],
					"destination": [
						"obj-101",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-101",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-101",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-102",
						0
					],
					"destination": [
						"obj-103",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-103",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-103",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-104",
						0
					],
					"destination": [
						"obj-105",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-105",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-105",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-106",
						0
					],
					"destination": [
						"obj-107",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-107",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-107",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-108",
						0
					],
					"destination": [
						"obj-109",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-109",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-109",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-110",
						0
					],
					"destination": [
						"obj-111",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-111",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-112",
						0
					],
					"destination": [
						"obj-113",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-113",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-113",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-114",
						0
					],
					"destination": [
						"obj-115",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-115",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-115",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-116",
						0
					],
					"destination": [
						"obj-117",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-117",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-117",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-118",
						0
					],
					"destination": [
						"obj-119",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-119",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-119",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-120",
						0
					],
					"destination": [
						"obj-121",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-121",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-121",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-122",
						0
					],
					"destination": [
						"obj-123",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-123",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-123",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-124",
						0
					],
					"destination": [
						"obj-125",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-125",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-125",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-126",
						0
					],
					"destination": [
						"obj-127",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-127",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-127",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-128",
						0
					],
					"destination": [
						"obj-129",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-129",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-129",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-130",
						0
					],
					"destination": [
						"obj-131",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-131",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-131",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-132",
						0
					],
					"destination": [
						"obj-133",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-133",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-133",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-134",
						0
					],
					"destination": [
						"obj-135",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-135",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-135",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-136",
						0
					],
					"destination": [
						"obj-137",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-137",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-137",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-138",
						0
					],
					"destination": [
						"obj-139",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-139",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-139",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-140",
						0
					],
					"destination": [
						"obj-141",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-141",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-141",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-142",
						0
					],
					"destination": [
						"obj-143",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-143",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-143",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-144",
						0
					],
					"destination": [
						"obj-145",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-145",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-145",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-146",
						0
					],
					"destination": [
						"obj-147",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-147",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-148",
						0
					],
					"destination": [
						"obj-149",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-149",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-149",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-150",
						0
					],
					"destination": [
						"obj-151",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-151",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-152",
						0
					],
					"destination": [
						"obj-153",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-153",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-154",
						0
					],
					"destination": [
						"obj-155",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-155",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-155",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-156",
						0
					],
					"destination": [
						"obj-157",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-157",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-157",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-158",
						0
					],
					"destination": [
						"obj-159",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-159",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-159",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-160",
						0
					],
					"destination": [
						"obj-161",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-161",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-161",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-162",
						0
					],
					"destination": [
						"obj-163",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-163",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-163",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-164",
						0
					],
					"destination": [
						"obj-165",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-165",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-165",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-166",
						0
					],
					"destination": [
						"obj-167",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-167",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-167",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-168",
						0
					],
					"destination": [
						"obj-169",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-169",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-169",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-170",
						0
					],
					"destination": [
						"obj-171",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-171",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-171",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-172",
						0
					],
					"destination": [
						"obj-173",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-173",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-173",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-174",
						0
					],
					"destination": [
						"obj-175",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-175",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-175",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-176",
						0
					],
					"destination": [
						"obj-177",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-177",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-177",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-178",
						0
					],
					"destination": [
						"obj-179",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-179",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-179",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-180",
						0
					],
					"destination": [
						"obj-181",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-181",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-181",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-182",
						0
					],
					"destination": [
						"obj-183",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-183",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-183",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-184",
						0
					],
					"destination": [
						"obj-185",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-185",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-185",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-186",
						0
					],
					"destination": [
						"obj-187",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-187",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-187",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-188",
						0
					],
					"destination": [
						"obj-189",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-189",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-189",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-190",
						0
					],
					"destination": [
						"obj-191",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-191",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-191",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-192",
						0
					],
					"destination": [
						"obj-193",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-193",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-193",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-194",
						0
					],
					"destination": [
						"obj-195",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-195",
						0
					],
					"destination": [
						"obj-6",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-195",
						0
					],
					"destination": [
						"obj-4",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-6",
						2
					],
					"destination": [
						"obj-196",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						0
					],
					"destination": [
						"obj-197",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-197",
						0
					],
					"destination": [
						"obj-68",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						1
					],
					"destination": [
						"obj-198",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-198",
						0
					],
					"destination": [
						"obj-70",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						2
					],
					"destination": [
						"obj-199",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-199",
						0
					],
					"destination": [
						"obj-72",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						3
					],
					"destination": [
						"obj-200",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-200",
						0
					],
					"destination": [
						"obj-74",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						4
					],
					"destination": [
						"obj-201",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-201",
						0
					],
					"destination": [
						"obj-76",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						5
					],
					"destination": [
						"obj-202",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-202",
						0
					],
					"destination": [
						"obj-78",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						6
					],
					"destination": [
						"obj-203",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-203",
						0
					],
					"destination": [
						"obj-80",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						7
					],
					"destination": [
						"obj-204",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-204",
						0
					],
					"destination": [
						"obj-82",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						8
					],
					"destination": [
						"obj-205",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-205",
						0
					],
					"destination": [
						"obj-84",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						9
					],
					"destination": [
						"obj-206",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-206",
						0
					],
					"destination": [
						"obj-86",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						10
					],
					"destination": [
						"obj-207",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-207",
						0
					],
					"destination": [
						"obj-88",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						11
					],
					"destination": [
						"obj-208",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-208",
						0
					],
					"destination": [
						"obj-90",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						12
					],
					"destination": [
						"obj-209",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-209",
						0
					],
					"destination": [
						"obj-92",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						13
					],
					"destination": [
						"obj-210",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-210",
						0
					],
					"destination": [
						"obj-94",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						14
					],
					"destination": [
						"obj-211",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-211",
						0
					],
					"destination": [
						"obj-96",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						15
					],
					"destination": [
						"obj-212",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-212",
						0
					],
					"destination": [
						"obj-98",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						16
					],
					"destination": [
						"obj-213",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-213",
						0
					],
					"destination": [
						"obj-100",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						17
					],
					"destination": [
						"obj-214",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-214",
						0
					],
					"destination": [
						"obj-102",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						18
					],
					"destination": [
						"obj-215",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-215",
						0
					],
					"destination": [
						"obj-104",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						19
					],
					"destination": [
						"obj-216",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-216",
						0
					],
					"destination": [
						"obj-106",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						20
					],
					"destination": [
						"obj-217",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-217",
						0
					],
					"destination": [
						"obj-108",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						21
					],
					"destination": [
						"obj-218",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-218",
						0
					],
					"destination": [
						"obj-110",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						22
					],
					"destination": [
						"obj-219",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-219",
						0
					],
					"destination": [
						"obj-112",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						23
					],
					"destination": [
						"obj-220",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-220",
						0
					],
					"destination": [
						"obj-114",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						24
					],
					"destination": [
						"obj-221",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-221",
						0
					],
					"destination": [
						"obj-116",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						25
					],
					"destination": [
						"obj-222",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-222",
						0
					],
					"destination": [
						"obj-118",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						26
					],
					"destination": [
						"obj-223",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-223",
						0
					],
					"destination": [
						"obj-120",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						27
					],
					"destination": [
						"obj-224",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-224",
						0
					],
					"destination": [
						"obj-122",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						28
					],
					"destination": [
						"obj-225",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-225",
						0
					],
					"destination": [
						"obj-124",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						29
					],
					"destination": [
						"obj-226",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-226",
						0
					],
					"destination": [
						"obj-126",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						30
					],
					"destination": [
						"obj-227",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-227",
						0
					],
					"destination": [
						"obj-128",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						31
					],
					"destination": [
						"obj-228",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-228",
						0
					],
					"destination": [
						"obj-130",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						32
					],
					"destination": [
						"obj-229",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-229",
						0
					],
					"destination": [
						"obj-132",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						33
					],
					"destination": [
						"obj-230",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-230",
						0
					],
					"destination": [
						"obj-134",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						34
					],
					"destination": [
						"obj-231",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-231",
						0
					],
					"destination": [
						"obj-136",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						35
					],
					"destination": [
						"obj-232",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-232",
						0
					],
					"destination": [
						"obj-138",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						36
					],
					"destination": [
						"obj-233",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-233",
						0
					],
					"destination": [
						"obj-140",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						37
					],
					"destination": [
						"obj-234",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-234",
						0
					],
					"destination": [
						"obj-142",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						38
					],
					"destination": [
						"obj-235",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-235",
						0
					],
					"destination": [
						"obj-144",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						39
					],
					"destination": [
						"obj-236",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-236",
						0
					],
					"destination": [
						"obj-146",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						40
					],
					"destination": [
						"obj-237",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-237",
						0
					],
					"destination": [
						"obj-148",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						41
					],
					"destination": [
						"obj-238",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-238",
						0
					],
					"destination": [
						"obj-150",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						42
					],
					"destination": [
						"obj-239",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-239",
						0
					],
					"destination": [
						"obj-152",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						43
					],
					"destination": [
						"obj-240",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-240",
						0
					],
					"destination": [
						"obj-154",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						44
					],
					"destination": [
						"obj-241",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-241",
						0
					],
					"destination": [
						"obj-156",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						45
					],
					"destination": [
						"obj-242",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-242",
						0
					],
					"destination": [
						"obj-158",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						46
					],
					"destination": [
						"obj-243",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-243",
						0
					],
					"destination": [
						"obj-160",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						47
					],
					"destination": [
						"obj-244",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-244",
						0
					],
					"destination": [
						"obj-162",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						48
					],
					"destination": [
						"obj-245",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-245",
						0
					],
					"destination": [
						"obj-164",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						49
					],
					"destination": [
						"obj-246",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-246",
						0
					],
					"destination": [
						"obj-166",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						50
					],
					"destination": [
						"obj-247",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-247",
						0
					],
					"destination": [
						"obj-168",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						51
					],
					"destination": [
						"obj-248",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-248",
						0
					],
					"destination": [
						"obj-170",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						52
					],
					"destination": [
						"obj-249",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-249",
						0
					],
					"destination": [
						"obj-172",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						53
					],
					"destination": [
						"obj-250",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-250",
						0
					],
					"destination": [
						"obj-174",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						54
					],
					"destination": [
						"obj-251",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-251",
						0
					],
					"destination": [
						"obj-176",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						55
					],
					"destination": [
						"obj-252",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-252",
						0
					],
					"destination": [
						"obj-178",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						56
					],
					"destination": [
						"obj-253",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-253",
						0
					],
					"destination": [
						"obj-180",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						57
					],
					"destination": [
						"obj-254",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-254",
						0
					],
					"destination": [
						"obj-182",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						58
					],
					"destination": [
						"obj-255",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-255",
						0
					],
					"destination": [
						"obj-184",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						59
					],
					"destination": [
						"obj-256",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-256",
						0
					],
					"destination": [
						"obj-192",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-196",
						60
					],
					"destination": [
						"obj-257",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-257",
						0
					],
					"destination": [
						"obj-194",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-4",
						0
					],
					"destination": [
						"obj-258",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-258",
						0
					],
					"destination": [
						"obj-259",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-259",
						0
					],
					"destination": [
						"obj-28",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-258",
						1
					],
					"destination": [
						"obj-260",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-260",
						0
					],
					"destination": [
						"obj-29",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-260",
						0
					],
					"destination": [
						"obj-30",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-260",
						0
					],
					"destination": [
						"obj-31",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-260",
						0
					],
					"destination": [
						"obj-32",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-260",
						0
					],
					"destination": [
						"obj-33",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-260",
						0
					],
					"destination": [
						"obj-34",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-260",
						0
					],
					"destination": [
						"obj-35",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-260",
						0
					],
					"destination": [
						"obj-36",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-258",
						3
					],
					"destination": [
						"obj-261",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-37",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-258",
						4
					],
					"destination": [
						"obj-262",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-38",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-39",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-40",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-41",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-42",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-43",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-44",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-45",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-46",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-47",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-48",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-49",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-50",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-51",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-52",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-53",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-54",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-55",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-56",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-57",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-58",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-59",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-60",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-61",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-62",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-63",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-64",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-65",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-66",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-262",
						0
					],
					"destination": [
						"obj-67",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-68",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-258",
						2
					],
					"destination": [
						"obj-263",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-68",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-258",
						3
					],
					"destination": [
						"obj-264",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-68",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-258",
						1
					],
					"destination": [
						"obj-265",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-68",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-258",
						5
					],
					"destination": [
						"obj-266",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-68",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-258",
						3
					],
					"destination": [
						"obj-267",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-68",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-70",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-70",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-70",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-70",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-70",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-70",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-72",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-72",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-72",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-72",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-72",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-72",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-74",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-74",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-74",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-74",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-74",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-74",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-76",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-76",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-76",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-76",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-76",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-76",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-78",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-78",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-78",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-78",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-78",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-78",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-80",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-80",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-80",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-258",
						3
					],
					"destination": [
						"obj-268",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-80",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-258",
						2
					],
					"destination": [
						"obj-269",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-80",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-258",
						3
					],
					"destination": [
						"obj-270",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-80",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-82",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-82",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-82",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-82",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-82",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-82",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-84",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-84",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-84",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-84",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-84",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-84",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-86",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-86",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-86",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-86",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-86",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-86",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-88",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-88",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-88",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-88",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-88",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-88",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-90",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-90",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-90",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-90",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-90",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-90",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-92",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-92",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-92",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-92",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-92",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-92",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-94",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-94",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-94",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-94",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-94",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-94",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-96",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-96",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-96",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-96",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-96",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-96",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-98",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-98",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-98",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-98",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-98",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-98",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-100",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-100",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-100",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-100",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-100",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-100",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-102",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-102",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-102",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-102",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-102",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-102",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-104",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-104",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-104",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-104",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-104",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-104",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-106",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-106",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-106",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-106",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-106",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-106",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-108",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-108",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-108",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-108",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-108",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-108",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-110",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-110",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-110",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-110",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-110",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-110",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-112",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-112",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-112",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-112",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-112",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-112",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-114",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-114",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-114",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-114",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-258",
						5
					],
					"destination": [
						"obj-271",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-271",
						0
					],
					"destination": [
						"obj-114",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-116",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-116",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-116",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-116",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-116",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-116",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-118",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-118",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-118",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-118",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-118",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-118",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-120",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-120",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-120",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-120",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-120",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-120",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-122",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-122",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-122",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-122",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-122",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-122",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-124",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-124",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-124",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-124",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-124",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-124",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-126",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-126",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-126",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-126",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-126",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-126",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-128",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-128",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-128",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-128",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-128",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-128",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-130",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-130",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-130",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-130",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-130",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-130",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-132",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-132",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-132",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-132",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-132",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-132",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-134",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-134",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-134",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-134",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-134",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-134",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-136",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-136",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-136",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-136",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-136",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-136",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-138",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-138",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-138",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-138",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-138",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-138",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-140",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-140",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-140",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-140",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-140",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-140",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-142",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-142",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-142",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-142",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-142",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-142",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-144",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-144",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-144",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-144",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-144",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-144",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-146",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-146",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-146",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-146",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-146",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-146",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-148",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-148",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-148",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-148",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-148",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-148",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-150",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-150",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-150",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-150",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-150",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-150",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-152",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-152",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-152",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-152",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-152",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-152",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-154",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-154",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-154",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-154",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-154",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-154",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-156",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-156",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-156",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-156",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-156",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-156",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-158",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-158",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-158",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-158",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-158",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-158",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-160",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-160",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-160",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-160",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-160",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-160",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-162",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-162",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-162",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-162",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-162",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-162",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-164",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-164",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-164",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-164",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-164",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-164",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-166",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-166",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-166",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-166",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-166",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-166",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-168",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-168",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-168",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-168",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-168",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-168",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-170",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-170",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-170",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-170",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-170",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-170",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-172",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-172",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-172",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-172",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-172",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-172",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-174",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-174",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-174",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-174",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-174",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-174",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-176",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-176",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-176",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-176",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-176",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-176",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-178",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-178",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-178",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-178",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-178",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-178",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-180",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-180",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-180",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-180",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-180",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-180",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-182",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-182",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-182",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-182",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-182",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-182",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-184",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-184",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-184",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-184",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-184",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-184",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-186",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-186",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-186",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-186",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-186",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-186",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-188",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-188",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-188",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-188",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-188",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-188",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-190",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-190",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-190",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-268",
						0
					],
					"destination": [
						"obj-190",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-269",
						0
					],
					"destination": [
						"obj-190",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-270",
						0
					],
					"destination": [
						"obj-190",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-192",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-192",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-192",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-192",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-192",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-192",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-261",
						0
					],
					"destination": [
						"obj-194",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-263",
						0
					],
					"destination": [
						"obj-194",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-264",
						0
					],
					"destination": [
						"obj-194",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-265",
						0
					],
					"destination": [
						"obj-194",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-266",
						0
					],
					"destination": [
						"obj-194",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-267",
						0
					],
					"destination": [
						"obj-194",
						0
					]
				}
			}
		],
		"parameters": {
			"obj-68": [
				"Pads",
				"Pads",
				0
			],
			"obj-70": [
				"Keys",
				"Keys",
				0
			],
			"obj-72": [
				"Brass & Strings",
				"Brass & Strings",
				0
			],
			"obj-74": [
				"Leads",
				"Leads",
				0
			],
			"obj-76": [
				"Basses",
				"Basses",
				0
			],
			"obj-78": [
				"Plucks",
				"Plucks",
				0
			],
			"obj-80": [
				"Cutoff Hz",
				"Cutoff",
				0
			],
			"obj-82": [
				"Resonance %",
				"Reson",
				0
			],
			"obj-84": [
				"Filter Env %",
				"Filt Env",
				0
			],
			"obj-86": [
				"Attack ms",
				"Attack",
				0
			],
			"obj-88": [
				"Release ms",
				"Release",
				0
			],
			"obj-90": [
				"Detune ct",
				"Detune",
				0
			],
			"obj-92": [
				"Drive dB",
				"Drive",
				0
			],
			"obj-94": [
				"Width %",
				"Width",
				0
			],
			"obj-96": [
				"Wave 1",
				"Wave 1",
				0
			],
			"obj-98": [
				"Wave 2",
				"Wave 2",
				0
			],
			"obj-100": [
				"Osc Balance %",
				"Balance",
				0
			],
			"obj-102": [
				"Pitch 2 st",
				"Pitch 2",
				0
			],
			"obj-104": [
				"Pulse Width %",
				"Pulse W",
				0
			],
			"obj-106": [
				"Pulse Motion %",
				"Pulse Mot",
				0
			],
			"obj-108": [
				"Sub %",
				"Sub",
				0
			],
			"obj-110": [
				"Noise %",
				"Noise",
				0
			],
			"obj-112": [
				"Filter",
				"Filter",
				0
			],
			"obj-114": [
				"Key Follow %",
				"Key Foll",
				0
			],
			"obj-116": [
				"Filter Attack ms",
				"Filt Att",
				0
			],
			"obj-118": [
				"Filter Decay ms",
				"Filt Dec",
				0
			],
			"obj-120": [
				"Filter Sustain %",
				"Filt Sus",
				0
			],
			"obj-122": [
				"Decay ms",
				"Decay",
				0
			],
			"obj-124": [
				"Sustain %",
				"Sustain",
				0
			],
			"obj-126": [
				"Velocity %",
				"Velocity",
				0
			],
			"obj-128": [
				"Vibrato ct",
				"Vibrato",
				0
			],
			"obj-130": [
				"Vibrato Rate Hz",
				"Vib Rate",
				0
			],
			"obj-132": [
				"Filter LFO %",
				"Filt LFO",
				0
			],
			"obj-134": [
				"Wobble %",
				"Wobble",
				0
			],
			"obj-136": [
				"Wobble To",
				"Wob To",
				0
			],
			"obj-138": [
				"Wobble Shape",
				"Shape",
				0
			],
			"obj-140": [
				"Wobble Sync",
				"Sync",
				0
			],
			"obj-142": [
				"Wobble Rate Hz",
				"Wob Rate",
				0
			],
			"obj-144": [
				"Glide ms",
				"Glide",
				0
			],
			"obj-146": [
				"Tune st",
				"Tune",
				0
			],
			"obj-148": [
				"Drift %",
				"Drift",
				0
			],
			"obj-150": [
				"Chorus %",
				"Chorus",
				0
			],
			"obj-152": [
				"Echo %",
				"Echo",
				0
			],
			"obj-154": [
				"Echo Time",
				"Echo Time",
				0
			],
			"obj-156": [
				"Room %",
				"Room",
				0
			],
			"obj-158": [
				"Output dB",
				"Output",
				0
			],
			"obj-160": [
				"Rest Level %",
				"Rest",
				0
			],
			"obj-162": [
				"Press To",
				"Press To",
				0
			],
			"obj-164": [
				"Press Depth %",
				"Press",
				0
			],
			"obj-166": [
				"Press Curve %",
				"Press Crv",
				0
			],
			"obj-168": [
				"Slide To",
				"Slide To",
				0
			],
			"obj-170": [
				"Slide Depth %",
				"Slide",
				0
			],
			"obj-172": [
				"Slide Curve %",
				"Slide Crv",
				0
			],
			"obj-174": [
				"Side To",
				"Side To",
				0
			],
			"obj-176": [
				"Side Depth %",
				"Side",
				0
			],
			"obj-178": [
				"Strip To",
				"Strip To",
				0
			],
			"obj-180": [
				"Strip Depth %",
				"Strip",
				0
			],
			"obj-182": [
				"Wheel To",
				"Wheel To",
				0
			],
			"obj-184": [
				"Wheel Depth %",
				"Wheel",
				0
			],
			"obj-186": [
				"Chord",
				"Chord",
				0
			],
			"obj-188": [
				"Spread",
				"Spread",
				0
			],
			"obj-190": [
				"Strum ms",
				"Strum",
				0
			],
			"obj-192": [
				"Voices",
				"Voices",
				0
			],
			"obj-194": [
				"Priority",
				"Priority",
				0
			],
			"parameterbanks": {
				"0": {
					"index": 0,
					"name": "Main",
					"parameters": [
						"Wave 1",
						"Cutoff Hz",
						"Resonance %",
						"Filter Env %",
						"Attack ms",
						"Release ms",
						"Detune ct",
						"Width %"
					],
					"buttons": [
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-"
					]
				},
				"1": {
					"index": 1,
					"name": "Presets",
					"parameters": [
						"Pads",
						"Keys",
						"Brass & Strings",
						"Leads",
						"Basses",
						"Plucks",
						"Output dB",
						"Drift %"
					],
					"buttons": [
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-"
					]
				},
				"2": {
					"index": 2,
					"name": "Fingers",
					"parameters": [
						"Press To",
						"Press Depth %",
						"Press Curve %",
						"Slide To",
						"Slide Depth %",
						"Slide Curve %",
						"Side To",
						"Side Depth %"
					],
					"buttons": [
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-"
					]
				},
				"3": {
					"index": 3,
					"name": "Chords",
					"parameters": [
						"Chord",
						"Spread",
						"Strum ms",
						"Voices",
						"Priority",
						"Glide ms",
						"Tune st",
						"Velocity %"
					],
					"buttons": [
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-"
					]
				},
				"4": {
					"index": 4,
					"name": "Waves",
					"parameters": [
						"Wave 2",
						"Osc Balance %",
						"Pitch 2 st",
						"Pulse Width %",
						"Pulse Motion %",
						"Sub %",
						"Noise %",
						"Drive dB"
					],
					"buttons": [
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-"
					]
				},
				"5": {
					"index": 5,
					"name": "Envelopes",
					"parameters": [
						"Decay ms",
						"Sustain %",
						"Filter Attack ms",
						"Filter Decay ms",
						"Filter Sustain %",
						"Key Follow %",
						"Filter",
						"Rest Level %"
					],
					"buttons": [
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-"
					]
				},
				"6": {
					"index": 6,
					"name": "LFOs",
					"parameters": [
						"Vibrato ct",
						"Vibrato Rate Hz",
						"Filter LFO %",
						"Wobble %",
						"Wobble Rate Hz",
						"Wobble Sync",
						"Wobble To",
						"Wobble Shape"
					],
					"buttons": [
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-"
					]
				},
				"7": {
					"index": 7,
					"name": "FX, Wheels",
					"parameters": [
						"Chorus %",
						"Echo %",
						"Echo Time",
						"Room %",
						"Wheel To",
						"Wheel Depth %",
						"Strip To",
						"Strip Depth %"
					],
					"buttons": [
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-",
						"-"
					]
				}
			},
			"inherited_shortname": 1
		},
		"dependency_cache": [],
		"latency": 0,
		"is_mpe": 1,
		"external_mpe_tuning_enabled": 0,
		"minimum_live_version": "12.2",
		"minimum_max_version": "9",
		"platform_compatibility": 0,
		"project": {
			"version": 1,
			"creationdate": 3590052493,
			"modificationdate": 3590052493,
			"viewrect": [
				0,
				0,
				300,
				500
			],
			"autoorganize": 1,
			"hideprojectwindow": 1,
			"showdependencies": 1,
			"autolocalize": 0,
			"contents": {
				"patchers": {}
			},
			"layout": {},
			"searchpath": {},
			"detailsvisible": 0,
			"amxdtype": 1768515945,
			"readonly": 0,
			"devpathtype": 0,
			"devpath": ".",
			"sortmode": 0,
			"viewmode": 0,
			"includepackages": 0
		},
		"autosave": 0
	}
}
