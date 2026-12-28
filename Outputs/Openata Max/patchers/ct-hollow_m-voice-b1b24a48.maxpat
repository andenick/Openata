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
			80,
			80,
			700,
			500
		],
		"boxes": [
			{
				"box": {
					"id": "obj-1",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 2,
					"outlettype": [
						"",
						""
					],
					"patching_rect": [
						20,
						40,
						89,
						22
					],
					"text": "route param"
				}
			},
			{
				"box": {
					"id": "obj-2",
					"maxclass": "newobj",
					"numinlets": 0,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						10,
						40,
						22
					],
					"text": "in 1"
				}
			},
			{
				"box": {
					"id": "obj-3",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						""
					],
					"patching_rect": [
						20,
						270,
						47,
						22
					],
					"text": "t b l"
				}
			},
			{
				"box": {
					"id": "obj-4",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"int",
						"int"
					],
					"patching_rect": [
						20,
						60,
						82,
						22
					],
					"text": "unpack 0 0"
				}
			},
			{
				"box": {
					"id": "obj-5",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"signal",
						"signal",
						"signal"
					],
					"patching_rect": [
						20,
						300,
						152,
						22
					],
					"text": "gen~ @title hollow_m",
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
									"numoutlets": 3,
									"outlettype": [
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
									"code": "// Openata Drone Synth Lite, Common Tone. MIT OR Apache-2.0. Source: Technical/m4l/devices/hollow_m/voice.genexpr\n// One key of the drone: six sines in a ring, each bending the phase of the next, feed a chamber of four echoes, which bends all their phases in turn.\n// Every key has a ring, a chamber and a finger of its own. out1 is the middle, out2 the sides, out3 how loud it still is. bus.genexpr does the rest.\n// Sources: J. M. Chowning, \"The Synthesis of Complex Audio Spectra by Means of Frequency Modulation\", JAES 21(7), 1973;\n// N. Tomisawa, US patent 4,249,447, 1981 (expired): averaging two samples keeps a phase feedback loop from buzzing at half the\n// sampling rate; J.-M. Jot and A. Chaigne, \"Digital Delay Networks for Designing Artificial Reverberators\", AES 90, 1991 (the loss\n// of each echo line follows from its length); S. K. Park and K. W. Miller, \"Random number generators: good ones are hard to\n// find\", CACM 31(10), 1988. The layout of the network is our own.\n\n// The cosine of x turns, from a polynomial of our own that is right to 2e-15 and costs a third of cos().\nturned(x) {\n\tu = 0.25 - abs(x - floor(x + 0.5));\n\tw = u * u;\n\tv = w * w;\n\tlow = 6.283185307179585 - 41.341702240398284 * w + v * (81.60524927557977 - 76.70585968962867 * w);\n\treturn u * (low + v * v * (42.05868995395094 - 15.09450614073429 * w + v * (3.817365633469135 - 0.6925067010720717 * w)));\n}\nParam stack(2, min=0, max=7);\nParam cross(50, min=0, max=100);\nParam again(30, min=0, max=100);\nParam drift(45, min=0, max=100);\nParam tone(1900, min=80, max=14000);\nParam space(45, min=0, max=100);\nParam detune(5, min=0, max=50);\nParam hold(0, min=0, max=1);\nParam attack(0.25, min=0.005, max=20);\nParam release(3, min=0.02, max=30);\nParam glide(0.4, min=0, max=10);\nParam pace(7, min=0.5, max=30);\nParam touch(40, min=0, max=100);\nParam rest(100, min=0, max=100);\nParam seed(1, min=1, max=100);\nParam pitch(60, min=0, max=127);\nParam velocity(0, min=0, max=127);\nParam strike(0, min=0, max=1000000000);\nParam bend(0, min=-96, max=96);\nParam snarl(0, min=-1, max=1);\nParam bright(0, min=-1, max=1);\nParam feed(0, min=-1, max=1);\nParam swell(0, min=-1, max=1);\nParam roam(0, min=-1, max=1);\nParam loose(0, min=-1, max=1);\n// Sent by logic.js. stay: with Hold on, a voice sounds on after its key is up, until this goes to 0. place: which of the paths of Drift it takes.\n// knock: how hard the last blow was. Key up sets velocity to 0, and when both come in one instant this is all that is left of the blow.\nParam knock(0, min=0, max=127);\nParam stay(1, min=0, max=1);\nParam place(0, min=0, max=64);\n// log2 of the six voices over the key, for each of the eight stacks. How far Detune takes each voice, and how fast each one drifts.\nData ratio(48);\nData lean(6);\nData haste(6);\n// Of each voice at the end of the running control step: octave, where that goes, and its random path: how far on, from, to, number. Then the results.\nData octave(6);\nData aim(6);\nData along(6);\nData from(6);\nData into(6);\nData number(6);\nData path(6);\nData tune(6);\nData soft(6);\nDelay air1(samplerate * 0.12);\nDelay air2(samplerate * 0.12);\nDelay air3(samplerate * 0.12);\nDelay air4(samplerate * 0.12);\nHistory ready(0), env(0), open(0), least(0), heard(0), ringer(0), echoing(0), loud(0), rising(0), falling(0), keep(0), dark(0);\nHistory count(0), born(0), bent(0), far(0), pull(0), dull(0), room(0);\nHistory p1(0), p2(0), p3(0), p4(0), p5(0), p6(0), l1(0), l2(0), l3(0), l4(0), l5(0), l6(0);\nHistory f1(0), df1(0), f2(0), df2(0), f3(0), df3(0), f4(0), df4(0), f5(0), df5(0), f6(0), df6(0);\nHistory b1(0), db1(0), b2(0), db2(0), b3(0), db3(0), b4(0), db4(0), b5(0), db5(0), b6(0), db6(0);\nHistory v1(0), dv1(0), v2(0), dv2(0), v3(0), dv3(0), v4(0), dv4(0), v5(0), dv5(0), v6(0), dv6(0);\nHistory cr(0), dcr(0), ch(0), dch(0), g(0.1), dg(0), amp(1), damp(0), dry(1), ddry(0), wetter(0), dwetter(0);\nHistory g1(0), dg1(0), g2(0), dg2(0), g3(0), dg3(0), g4(0), dg4(0), w1(0), w2(0), w3(0), w4(0), t1(0), t2(0), t3(0), t4(0);\nHistory mx(0), my(0), sx(0), sy(0), ex(0), ey(0), ox(0), oy(0), ma(0), mb(0), sa(0), sb(0);\n\nif (ready == 0) {\n\tfor (i = 0; i < 6; i += 1) {\n\t\tpoke(ratio, 0, i);\n\t\tpoke(ratio, i == 0 ? 0 : i == 1 ? 1 : i == 2 ? 0 : i == 3 ? 2 : i == 4 ? -1 : 1, 6 + i);\n\t\t// Bass and fifth, then what makes the chord, then two high voices.\n\t\tthird = i == 0 ? 0.5 : i == 1 ? 1 : i == 2 ? 1.5 : i == 3 ? 0 : i == 4 ? 2 : 3;\n\t\tpoke(ratio, log2(third > 0 ? third : 4), 12 + i);\n\t\tpoke(ratio, log2(third > 0 ? third : 1.2), 18 + i);\n\t\tpoke(ratio, log2(third > 0 ? third : 1.25), 24 + i);\n\t\tpoke(ratio, log2(third > 0 ? third : 1.125), 30 + i);\n\t\tpoke(ratio, log2(i == 4 ? 2.5 : third > 0 ? third : 1.75), 36 + i);\n\t\tpoke(ratio, log2(i == 0 ? 1 : i == 1 ? 2 : i == 2 ? 3 : i == 3 ? 5 : i == 4 ? 7 : 9), 42 + i);\n\t\tpoke(lean, i == 0 ? 0 : i == 1 ? 0.55 : i == 2 ? -0.7 : i == 3 ? 1 : i == 4 ? -0.45 : -1, i);\n\t\tpoke(haste, i == 0 ? 0.71 : i == 1 ? 1.13 : i == 2 ? 0.89 : i == 3 ? 1.37 : i == 4 ? 1 : 1.49, i);\n\t\tpoke(number, 1, i);\n\t}\n\tdark = 1 - exp(-twopi * 5200 / samplerate);\n\tkeep = 1 - twopi * 5 / samplerate;\n}\nready = 1;\nstruck = change(strike) != 0;\nfresh = struck && env < 0.0001;\n// However short the key, the note lasts 20 ms.\nleast = struck ? 0.02 * samplerate : max(least - 1, 0);\nopen = struck ? 1 : velocity == 0 && least == 0 && !(hold && stay) ? 0 : open;\nheard = struck ? 1 - touch * 0.01 * (1 - (velocity > 0 ? velocity : knock) / 127) : heard;\n\n// What the knobs, the drift and the finger ask for is worked out every 32 samples and goes there in straight lines. A new key cuts the step short.\nif (struck || count <= 0) {\n\tpart = !fresh && count > 0;\n\tnow = born == 0 || fresh;\n\tblock = now ? 1 : part ? count : 32;\n\tdt = 1000 / samplerate;\n\trising = 1 - exp(-2.302585 / (attack * samplerate));\n\tfalling = exp(-6.907755 / (release * samplerate));\n\tease = now ? 1 : 1 - exp(-block * dt / 12);\n\tper = ease / block;\n\tslower = now ? 1 : 1 - exp(-block * dt / 50);\n\n\t// Where the voices go. A drone that starts from silence starts in tune.\n\tbent = now ? bend : bent + (bend - bent) * (1 - exp(-block * dt / 5));\n\tbase = (pitch - 69 + bent) / 12;\n\tleft = fresh || glide == 0 ? 0 : exp(-3 * block / (glide * samplerate));\n\tback = part && glide > 0 ? exp(min(3 * count / (glide * samplerate), 40)) : 1;\n\tfar = far + (clamp(drift * 0.01 + roam, 0, 1) - far) * slower;\n\tpull = pull + (clamp(detune + 50 * loose, -50, 50) / 1200 - pull) * slower;\n\twobble = far * 0.0125;\n\tstart = 1 + seed * 7919 + place * 611953;\n\tfor (i = 0; i < 6; i += 1) {\n\t\t// A smooth random path from -1 to 1, on for as many samples as the step has. It turns at the same sample as if it were worked out for each.\n\t\tstride = peek(haste, i) / (pace * samplerate);\n\t\ton = peek(along, i) + (part ? 0 : block * stride);\n\t\tif (fresh) {\n\t\t\tfirst = start + i * 104729;\n\t\t\tnext = (first * 16807) % 2147483647;\n\t\t\tpoke(from, first / 1073741823.5 - 1, i);\n\t\t\tpoke(into, next / 1073741823.5 - 1, i);\n\t\t\tpoke(number, next, i);\n\t\t\ton = 0;\n\t\t} else {\n\t\t\tif (on >= 1) {\n\t\t\t\tnext = (peek(number, i) * 16807) % 2147483647;\n\t\t\t\tpoke(from, peek(into, i), i);\n\t\t\t\tpoke(into, next / 1073741823.5 - 1, i);\n\t\t\t\tpoke(number, next, i);\n\t\t\t\ton = floor((on - 1) / stride + 0.000001) * stride;\n\t\t\t}\n\t\t}\n\t\tpoke(along, on, i);\n\t\tr = peek(from, i) + (peek(into, i) - peek(from, i)) * on * on * (3 - 2 * on);\n\t\tpoke(path, r, i);\n\t\t// Glide, worked out for the end of the step.\n\t\tgoal = base + peek(ratio, stack * 6 + i);\n\t\to = peek(aim, i) + (peek(octave, i) - peek(aim, i)) * back;\n\t\to = goal + (o - goal) * left;\n\t\tpoke(aim, goal, i);\n\t\tpoke(octave, o, i);\n\t\thz = min(440 * exp2(o + pull * peek(lean, i) + wobble * r), 0.4 * samplerate);\n\t\tpoke(tune, hz / samplerate, i);\n\t\t// Bent less when it is high, or the sidebands would fold back.\n\t\tlow = min(2000 / hz, 1);\n\t\tpoke(soft, low * low, i);\n\t}\n\tgoal = peek(tune, 0);\n\tf1 = now ? goal : f1;\n\tdf1 = (goal - f1) / block;\n\tgoal = peek(soft, 0);\n\tb1 = now ? goal : b1;\n\tdb1 = (goal - b1) / block;\n\tgoal = peek(tune, 1);\n\tf2 = now ? goal : f2;\n\tdf2 = (goal - f2) / block;\n\tgoal = peek(soft, 1);\n\tb2 = now ? goal : b2;\n\tdb2 = (goal - b2) / block;\n\tgoal = peek(tune, 2);\n\tf3 = now ? goal : f3;\n\tdf3 = (goal - f3) / block;\n\tgoal = peek(soft, 2);\n\tb3 = now ? goal : b3;\n\tdb3 = (goal - b3) / block;\n\tgoal = peek(tune, 3);\n\tf4 = now ? goal : f4;\n\tdf4 = (goal - f4) / block;\n\tgoal = peek(soft, 3);\n\tb4 = now ? goal : b4;\n\tdb4 = (goal - b4) / block;\n\tgoal = peek(tune, 4);\n\tf5 = now ? goal : f5;\n\tdf5 = (goal - f5) / block;\n\tgoal = peek(soft, 4);\n\tb5 = now ? goal : b5;\n\tdb5 = (goal - b5) / block;\n\tgoal = peek(tune, 5);\n\tf6 = now ? goal : f6;\n\tdf6 = (goal - f6) / block;\n\tgoal = peek(soft, 5);\n\tb6 = now ? goal : b6;\n\tdb6 = (goal - b6) / block;\n\t// Each voice also breathes, on the path of another one. The two highest are softer.\n\tdip = 0.45 * far;\n\tgoal = (1 - dip * (1 + peek(path, 3)));\n\tv1 = now ? goal : v1;\n\tdv1 = (goal - v1) / block;\n\tgoal = (1 - dip * (1 + peek(path, 4)));\n\tv2 = now ? goal : v2;\n\tdv2 = (goal - v2) / block;\n\tgoal = 0.8 * (1 - dip * (1 + peek(path, 5)));\n\tv3 = now ? goal : v3;\n\tdv3 = (goal - v3) / block;\n\tgoal = 0.7 * (1 - dip * (1 + peek(path, 0)));\n\tv4 = now ? goal : v4;\n\tdv4 = (goal - v4) / block;\n\tgoal = 0.55 * (1 - dip * (1 + peek(path, 1)));\n\tv5 = now ? goal : v5;\n\tdv5 = (goal - v5) / block;\n\tgoal = 0.45 * (1 - dip * (1 + peek(path, 2)));\n\tv6 = now ? goal : v6;\n\tdv6 = (goal - v6) / block;\n\n\t// Cross follows a curve, so that the soft half of the dial is wide. It reaches 3 radians. Here all angles are in turns.\n\t// The finger goes the part it asks for of the way that is left: at 100 % to the end of the dial, at -100 % to 0. So it never stands at the end too soon.\n\tgoal = cross + (snarl > 0 ? 100 - cross : cross) * snarl;\n\t// A finger that adds Cross pushes the sound upwards, where a dark Tone would swallow it: the note would sink. So it opens the filter and lifts the level too.\n\tmore = max(goal - cross, 0) * 0.01;\n\tgoal = goal * sqrt(goal) * 0.003 / twopi;\n\tcr = now ? goal : cr;\n\tdcr = (goal - cr) * per;\n\tgoal = again + (feed > 0 ? 100 - again : again) * feed;\n\tlift = 1 + 0.5 * more + 0.3 * max(goal - again, 0) * 0.01;\n\tgoal = goal * goal * 0.0004 / twopi;\n\tch = now ? goal : ch;\n\tdch = (goal - ch) * per;\n\tdull = dull + (log2(tone) + 3 * bright + 5 * more - dull) * ease;\n\tgoal = tan(pi * clamp(exp2(dull + far * 0.6 * peek(path, 4)), 5, samplerate * 0.45) / samplerate);\n\tg = now ? goal : g;\n\tdg = (goal - g) / block;\n\tgoal = clamp(rest * 0.01 + swell, 0, 2) * lift;\n\tamp = now ? goal : amp;\n\tdamp = (goal - amp) * per;\n\n\t// The chamber loses what the length asks for. A long one gathers more; wetter holds its level.\n\troom = room + (space * 0.01 - room) * slower;\n\tseconds = 0.4 * exp2(6 * room);\n\tloss = -9.965784 / seconds;\n\tgoal = 1 - 0.25 * room;\n\tddry = (goal - dry) / block;\n\tgoal = room * 0.86 / pow(1 + 0.55 * seconds, 0.75);\n\tdwetter = (goal - wetter) / block;\n\tdg1 = (exp2(loss * 0.0411) - g1) / block;\n\tdg2 = (exp2(loss * 0.0533) - g2) / block;\n\tdg3 = (exp2(loss * 0.0677) - g3) / block;\n\tdg4 = (exp2(loss * 0.0893) - g4) / block;\n\tcount = block;\n\tborn = 1;\n}\ncount = count - 1;\nenv = open ? env + (heard * heard - env) * rising : env * falling;\ncr = cr + dcr;\nch = ch + dch;\ng = g + dg;\namp = amp + damp;\ndry = dry + ddry;\nwetter = wetter + dwetter;\ng1 = g1 + dg1;\ng2 = g2 + dg2;\ng3 = g3 + dg3;\ng4 = g4 + dg4;\n\n// The ring. Each voice hears the average of the last two samples of the one before it. Everything that is known before that one is done is added first,\n// because the six wait for each other and that waiting is most of the cost. A quarter of a turn makes a sine of the cosine.\nchamber = ch * echoing;\nf1 = f1 + df1;\nb1 = b1 + db1;\nv1 = v1 + dv1;\np1 = fract(p1 + f1);\nh = 0.5 * cr * b1;\ns1 = turned(p1 - 0.25 + chamber * b1 + h * (l6 + ringer));\nf2 = f2 + df2;\nb2 = b2 + db2;\nv2 = v2 + dv2;\np2 = fract(p2 + f2);\nh = 0.5 * cr * b2;\ns2 = turned((p2 - 0.25 - chamber * b2 + h * l1) + h * s1);\nf3 = f3 + df3;\nb3 = b3 + db3;\nv3 = v3 + dv3;\np3 = fract(p3 + f3);\nh = 0.5 * cr * b3;\ns3 = turned((p3 - 0.25 + chamber * b3 + h * l2) + h * s2);\nf4 = f4 + df4;\nb4 = b4 + db4;\nv4 = v4 + dv4;\np4 = fract(p4 + f4);\nh = 0.5 * cr * b4;\ns4 = turned((p4 - 0.25 - chamber * b4 + h * l3) + h * s3);\nf5 = f5 + df5;\nb5 = b5 + db5;\nv5 = v5 + dv5;\np5 = fract(p5 + f5);\nh = 0.5 * cr * b5;\ns5 = turned((p5 - 0.25 + chamber * b5 + h * l4) + h * s4);\nf6 = f6 + df6;\nb6 = b6 + db6;\nv6 = v6 + dv6;\np6 = fract(p6 + f6);\nh = 0.5 * cr * b6;\ns6 = turned((p6 - 0.25 - chamber * b6 + h * l5) + h * s5);\ny1 = s1 * v1;\ny2 = s2 * v2;\ny3 = s3 * v3;\ny4 = s4 * v4;\ny5 = s5 * v5;\ny6 = s6 * v6;\nringer = l6;\nl1 = s1;\nl2 = s2;\nl3 = s3;\nl4 = s4;\nl5 = s5;\nl6 = s6;\n\n// Out with everything below 5 Hz, then the low-pass of the second order (state variable, trapezoidal), then the envelope.\nx = y1 + y2 + y3 + y4 + y5 + y6;\nmy = x - mx + keep * my;\nmx = x;\nx = 0.5 * y2 - 0.6 * y3 + 0.7 * y4 - 0.8 * y5 + 0.9 * y6;\nsy = x - sx + keep * sy;\nsx = x;\nk = g + 1.25;\nd = 1 / (1 + g * k);\nplay = env * amp;\nhp = (my - k * ma - mb) * d;\nbp = g * hp + ma;\nlp = g * bp + mb;\nma = g * hp + bp;\nmb = g * bp + lp;\nmid = lp * play;\nhp = (sy - k * sa - sb) * d;\nbp = g * hp + sa;\nlp = g * bp + sb;\nsa = g * hp + bp;\nsb = g * bp + lp;\nside = lp * play;\n\n// The chamber: four lines that pass everything on to each other (a Householder mirror) and lose a little at the ends, more in the treble.\nsum = 0.5 * (w1 + w2 + w3 + w4);\nt1 = t1 + dark * (air1.read(0.0411 * samplerate, interp=\"none\") - t1);\nt2 = t2 + dark * (air2.read(0.0533 * samplerate, interp=\"none\") - t2);\nt3 = t3 + dark * (air3.read(0.0677 * samplerate, interp=\"none\") - t3);\nt4 = t4 + dark * (air4.read(0.0893 * samplerate, interp=\"none\") - t4);\nair1.write(mid + side + w1 - sum);\nair2.write(mid - side + w2 - sum);\nair3.write(-mid + side + w3 - sum);\nair4.write(-mid - side + w4 - sum);\nw1 = t1 * g1;\nw2 = t2 * g2;\nw3 = t3 * g3;\nw4 = t4 * g4;\nx = w1 - w3 + 0.7 * (w2 - w4);\ney = x - ex + keep * ey;\nex = x;\n// Nobody hears the way back when Feedback is at 0.\nechoing = 0;\nif (ch + abs(dch) > 0) {\n\techoing = tanh(ey * 0.6);\n}\nx = mid * dry + (w1 + w2 - w3 - w4) * 0.5 * wetter;\noy = x - ox + keep * oy;\nox = x;\ns = side + (w1 - w2 + w3 - w4) * 0.5 * wetter;\nout1 = oy;\nout2 = s;\nloud = max(max(abs(oy) + abs(s), open ? 0.001 : 0), loud * (1 - 8 / samplerate));\nout3 = loud;\n",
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
							}
						]
					},
					"varname": "dsp"
				}
			},
			{
				"box": {
					"id": "obj-6",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						150,
						180,
						124,
						22
					],
					"text": "prepend velocity"
				}
			},
			{
				"box": {
					"id": "obj-7",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						20,
						180,
						103,
						22
					],
					"text": "prepend pitch"
				}
			},
			{
				"box": {
					"id": "obj-8",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						""
					],
					"patching_rect": [
						300,
						100,
						47,
						22
					],
					"text": "sel 0"
				}
			},
			{
				"box": {
					"id": "obj-9",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"bang"
					],
					"patching_rect": [
						300,
						130,
						47,
						22
					],
					"text": "t b b"
				}
			},
			{
				"box": {
					"id": "obj-10",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 3,
					"outlettype": [
						"int",
						"int",
						"int"
					],
					"patching_rect": [
						420,
						560,
						75,
						22
					],
					"text": "thispoly~"
				}
			},
			{
				"box": {
					"id": "obj-11",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						500,
						160,
						75,
						22
					],
					"text": "mute 0, 1"
				}
			},
			{
				"box": {
					"id": "obj-12",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"bang"
					],
					"patching_rect": [
						420,
						390,
						47,
						22
					],
					"text": "t b b"
				}
			},
			{
				"box": {
					"id": "obj-13",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						"bang"
					],
					"patching_rect": [
						420,
						450,
						75,
						22
					],
					"text": "delay 100"
				}
			},
			{
				"box": {
					"id": "obj-14",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						560,
						420,
						40,
						22
					],
					"text": "stop"
				}
			},
			{
				"box": {
					"id": "obj-15",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"bang"
					],
					"patching_rect": [
						420,
						480,
						47,
						22
					],
					"text": "t b b"
				}
			},
			{
				"box": {
					"id": "obj-16",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						500,
						510,
						40,
						22
					],
					"text": "0"
				}
			},
			{
				"box": {
					"id": "obj-17",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						"bang"
					],
					"patching_rect": [
						420,
						510,
						75,
						22
					],
					"text": "delay 500"
				}
			},
			{
				"box": {
					"id": "obj-18",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						420,
						535,
						54,
						22
					],
					"text": "mute 1"
				}
			},
			{
				"box": {
					"id": "obj-19",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"bang"
					],
					"patching_rect": [
						420,
						130,
						47,
						22
					],
					"text": "t b b"
				}
			},
			{
				"box": {
					"id": "obj-20",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						"bang"
					],
					"patching_rect": [
						20,
						500,
						47,
						22
					],
					"text": "t b b"
				}
			},
			{
				"box": {
					"id": "obj-21",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						120,
						530,
						54,
						22
					],
					"text": "mute 0"
				}
			},
			{
				"box": {
					"id": "obj-22",
					"maxclass": "newobj",
					"numinlets": 5,
					"numoutlets": 4,
					"outlettype": [
						"int",
						"",
						"",
						"int"
					],
					"patching_rect": [
						300,
						160,
						145,
						22
					],
					"text": "counter 1 100000000"
				}
			},
			{
				"box": {
					"id": "obj-23",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						300,
						200,
						110,
						22
					],
					"text": "prepend strike"
				}
			},
			{
				"box": {
					"id": "obj-24",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						100,
						420,
						54,
						22
					],
					"text": "out~ 1"
				}
			},
			{
				"box": {
					"id": "obj-25",
					"maxclass": "newobj",
					"numinlets": 1,
					"numoutlets": 0,
					"patching_rect": [
						180,
						420,
						54,
						22
					],
					"text": "out~ 2"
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
						300,
						330,
						96,
						22
					],
					"text": "snapshot~ 20"
				}
			},
			{
				"box": {
					"id": "obj-27",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						"int"
					],
					"patching_rect": [
						300,
						360,
						75,
						22
					],
					"text": "> 0.00001"
				}
			},
			{
				"box": {
					"id": "obj-28",
					"maxclass": "newobj",
					"numinlets": 2,
					"numoutlets": 2,
					"outlettype": [
						"bang",
						""
					],
					"patching_rect": [
						300,
						390,
						47,
						22
					],
					"text": "sel 1"
				}
			},
			{
				"box": {
					"id": "obj-29",
					"maxclass": "message",
					"numinlets": 2,
					"numoutlets": 1,
					"outlettype": [
						""
					],
					"patching_rect": [
						340,
						420,
						40,
						22
					],
					"text": "1"
				}
			}
		],
		"lines": [
			{
				"patchline": {
					"source": [
						"obj-2",
						0
					],
					"destination": [
						"obj-1",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-1",
						1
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
						"obj-1",
						0
					],
					"destination": [
						"obj-3",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-3",
						1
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
						"obj-4",
						1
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
						"obj-5",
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
						"obj-7",
						0
					]
				}
			},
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
						"obj-4",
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
						"obj-8",
						1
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
						1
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
						1
					],
					"destination": [
						"obj-11",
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
						"obj-12",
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
						"obj-10",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-12",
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
						"obj-14",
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
						"obj-12",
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
						"obj-13",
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
						"obj-15",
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
						"obj-18",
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
						"obj-10",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-15",
						1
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
						"obj-10",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-3",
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
						"obj-17",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-20",
						1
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
						"obj-10",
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
						"obj-24",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-5",
						1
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
						"obj-5",
						2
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
						"obj-28",
						0
					]
				}
			},
			{
				"patchline": {
					"source": [
						"obj-28",
						0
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
						"obj-28",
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
						"obj-29",
						0
					],
					"destination": [
						"obj-10",
						0
					]
				}
			}
		]
	}
}