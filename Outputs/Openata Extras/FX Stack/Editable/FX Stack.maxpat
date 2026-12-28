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
      1137,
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
    "devicewidth": 1137,
    "integercoordinates": 1,
    "description": "Six stereo pedals in series. Move each letter with its controls and its echoes.",
    "digest": "Six stereo pedals in series. Move each letter with its controls and its echoes.",
    "tags": "Common Tone Motion",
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
          "text": "Openata FX Stack, Common Tone. Six stereo pedals in series. Move each letter with its controls and its echoes. MIT OR Apache-2.0."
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
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "signal"
          ],
          "patching_rect": [
            20,
            420,
            61,
            22
          ],
          "text": "plugin~"
        }
      },
      {
        "box": {
          "id": "obj-5",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "signal",
            "signal"
          ],
          "patching_rect": [
            20,
            640,
            68,
            22
          ],
          "text": "plugout~"
        }
      },
      {
        "box": {
          "id": "obj-6",
          "maxclass": "newobj",
          "numinlets": 3,
          "numoutlets": 8,
          "outlettype": [
            "signal",
            "signal",
            "signal",
            "signal",
            "signal",
            "signal",
            "signal",
            "signal"
          ],
          "patching_rect": [
            20,
            520,
            152,
            22
          ],
          "text": "gen~ @title fx_stack",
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
                  "id": "in-3",
                  "numinlets": 0,
                  "numoutlets": 1,
                  "outlettype": [
                    ""
                  ],
                  "patching_rect": [
                    260,
                    20,
                    34,
                    22
                  ],
                  "maxclass": "newobj",
                  "text": "in 3"
                }
              },
              {
                "box": {
                  "id": "code",
                  "numinlets": 3,
                  "numoutlets": 8,
                  "outlettype": [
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
                    20,
                    60,
                    760,
                    480
                  ],
                  "maxclass": "codebox",
                  "code": "// Openata FX Stack, Common Tone. MIT OR Apache-2.0. Source: Technical/m4l/devices/fx_stack/dsp.genexpr\n// Openata FX Stack. Stereo in/out, beat ramp at in3, post-Wet peaks A..F at out3..8.\n// Algorithms and slot identities follow Technical/stack/src/{lib,dsp}.rs.\n// One loop processes six serial stages. The sequence holds letter indices. All\n// other storage belongs to the letters, even when two effects are identical.\n\nletter(k, va, vb, vc, vd, ve, vf) {\n\treturn k < 1 ? va : k < 2 ? vb : k < 3 ? vc : k < 4 ? vd : k < 5 ? ve : vf;\n}\ndivision_beats(x, bar) {\n\tn = floor(x * 6 + 0.5);\n\treturn n < 1 ? 0.25 : n < 2 ? 0.5 : n < 3 ? 0.75 : n < 4 ? 1 : n < 5 ? 1.5 : n < 6 ? 2 : bar;\n}\n// The native controls have a 12 ms time constant. Snap close to the target\n// so exact zero, unity and division boundaries are still reachable.\nglide_to(old, target, coef) {\n\tv = mix(old, target, coef);\n\treturn abs(v - target) < 0.00002 ? target : v;\n}\n// Linear interpolation between two earlier samples. Each tap has its own\n// validity test so the first fractional read after clearing cannot leak.\ntap_pair(head, lag, valid, size) {\n\tn = max(1, floor(lag));\n\tf = lag - n;\n\ti = head - n;\n\ti = i < 0 ? i + size : i;\n\tj = i < 1 ? size - 1 : i - 1;\n\treturn i, j, (valid >= n) * (1 - f), (valid > n) * f;\n}\nroom_tap(head, n, size) {\n\tat = head - n;\n\treturn at < 0 ? at + size : at;\n}\nfinish(dry, wet, amount, gain) {\n\tv = mix(dry, wet, amount) * gain;\n\tknee = max(1, abs(dry * gain));\n\tif (abs(v) > knee) {\n\t\tv = sign(v) * (knee + 0.2 * tanh((abs(v) - knee) * 5));\n\t}\n\treturn v;\n}\n\nParam a_mix(0.3199999928474426, min=0.0, max=1.0);\nParam b_mix(0.5, min=0.0, max=1.0);\nParam c_mix(0.23000000417232513, min=0.0, max=1.0);\nParam d_mix(0.1899999976158142, min=0.0, max=1.0);\nParam e_mix(0.1599999964237213, min=0.0, max=1.0);\nParam f_mix(0.47999998927116394, min=0.0, max=1.0);\nParam stack_mix(1.0, min=0.0, max=1.0);\nParam output(0.0, min=-36, max=6);\nParam order(0, min=0, max=719);\nParam a_effect(0, min=0, max=8);\nParam a_on(1, min=0, max=1);\nParam a_x(0.2800000011920929, min=0.0, max=1.0);\nParam a_y(0.75, min=0.0, max=1.0);\nParam b_effect(7, min=0, max=8);\nParam b_on(1, min=0, max=1);\nParam b_x(0.44999998807907104, min=0.0, max=1.0);\nParam b_y(0.3499999940395355, min=0.0, max=1.0);\nParam c_effect(2, min=0, max=8);\nParam c_on(1, min=0, max=1);\nParam c_x(0.3199999928474426, min=0.0, max=1.0);\nParam c_y(0.5, min=0.0, max=1.0);\nParam d_effect(3, min=0, max=8);\nParam d_on(1, min=0, max=1);\nParam d_x(0.4000000059604645, min=0.0, max=1.0);\nParam d_y(0.4099999964237213, min=0.0, max=1.0);\nParam e_effect(4, min=0, max=8);\nParam e_on(1, min=0, max=1);\nParam e_x(0.44999998807907104, min=0.0, max=1.0);\nParam e_y(0.6000000238418579, min=0.0, max=1.0);\nParam f_effect(6, min=0, max=8);\nParam f_on(1, min=0, max=1);\nParam f_x(0.6000000238418579, min=0.0, max=1.0);\nParam f_y(0.5, min=0.0, max=1.0);\nParam follow_live(1, min=0, max=1);\nParam manual_bpm(120, min=20, max=999);\nParam manual_num(4, min=1, max=99);\nParam manual_den(4, min=1, max=64);\nParam tempo(120, min=20, max=999);\nParam live_num(4, min=1, max=99);\nParam live_den(4, min=1, max=64);\nParam live_beat(0, min=-1000000000, max=1000000000);\nParam live_playing(0, min=0, max=1);\n\nHistory position(0);\nHistory old_beat(0);\nHistory old_ramp(0);\nHistory synced(0);\nHistory block_at(0);\nHistory active_code(-1);\nHistory changing(0);\nHistory route_wet(1);\nHistory last_mix(1);\nHistory mix_slope(0);\nHistory last_trim(0);\nHistory last_gain(1);\nHistory trim_slope(0);\n\nData sequence(6);\nData remaining(6);\nData selected(6);\nData controls(6, 4); // x, y, wet target, wet slope\nData factors(6, 3);  // effect-specific coefficients\nData memory(6, 4);   // filter poles, phase, echo transition, envelope or held samples\nData levels(6);\nData heads(6);\nData counts(6);\n// Two channels per letter. A Room uses two short regions of that same\n// stereo line. No allocation or buffer-filling loop on a switch.\n// 12 * (4 * samplerate + 2) * 8 bytes, about 17.6 MiB at 48 kHz, 70.3 at 192 kHz.\nData tape(samplerate * 4 + 2, 12);\n\n// Discard invalid or dangerously large samples before any feedback path.\ndryL = abs(in1) <= 64 ? fixnan(in1) : 0;\ndryR = abs(in2) <= 64 ? fixnan(in2) : 0;\nbpm = clamp(follow_live ? tempo : manual_bpm, 20, 999);\n// Use samplerate directly. Max 9.1.5 can emit clock temporaries before\n// their declarations on first load. Both denominators have a minimum of one.\nbar_num = follow_live ? live_num : manual_num;\nbar_den = follow_live ? live_den : manual_den;\nbar_length = 4 * bar_num / bar_den;\nbar_beats = bar_length < 0.125 ? 0.125 : bar_length;\n\n// The song-time observer supplies the whole-beat anchor on start, seek\n// and loop. Ignore small scheduling errors between observer notifications.\n// If plugphasor~ moves by one sample per sample, use its fractional beat.\n// Free-run at the selected tempo if stopped, in local mode, or between\n// notifications when no beat ramp is available. Do not cut any tails.\nadvance = bpm / (60 * samplerate);\nnow = position;\nlocked = follow_live && live_playing;\nramp = clamp(fixnan(in3), 0, 1);\nmotion = wrap(ramp - old_ramp, 0, 1);\nif (locked) {\n\t// An actual backwards move is a loop or seek even if it is shorter\n\t// than the tolerance for the observer's ordinary update jitter.\n\tif (!synced || live_beat < old_beat || (old_beat != live_beat && abs(live_beat - now) > max(0.125, bpm / 1200))) {\n\t\tnow = live_beat;\n\t}\n\tif (synced && abs(motion - advance) < 0.2 * advance) {\n\t\tnow = floor(now - ramp + 0.5) + ramp;\n\t}\n}\nold_ramp = ramp;\nold_beat = live_beat;\nsynced = locked;\nposition = now + advance;\n\n// Coefficients are updated every 32 samples, independently of vector size.\n// Bypass, type and order change together only while fully dry. A second\n// edit during the fade supersedes the first, just like a native route edit.\nfirst = active_code < 0;\ncode = active_code;\npending = changing;\nnext_mix = last_mix;\nnext_trim = last_trim;\nnext_gain = last_gain;\nmix_delta = mix_slope;\ngain_delta = trim_slope;\nif (block_at == 0) {\n\tcommit = first || route_wet <= 0;\n\trequest = clamp(floor(order + 0.5), 0, 719);\n\tif (commit && code != request) {\n\t\t// Lehmer digits select a letter from those not yet taken.\n\t\tleft = request;\n\t\tfor (i = 0; i < 6; i += 1) {\n\t\t\tpoke(remaining, i, i);\n\t\t}\n\t\tfor (i = 0; i < 6; i += 1) {\n\t\t\tweight = letter(i, 120, 24, 6, 2, 1, 1);\n\t\t\tpick = floor(left / weight);\n\t\t\tleft = left - pick * weight;\n\t\t\tpoke(sequence, peek(remaining, pick), i);\n\t\t\tfor (j = pick; j < 5 - i; j += 1) {\n\t\t\t\tpoke(remaining, peek(remaining, j + 1), j);\n\t\t\t}\n\t\t}\n\t\tcode = request;\n\t}\n\tpending = code != request;\n\tcoef = first ? 1 : 1 - exp(-32 / (0.012 * samplerate));\n\tnext_mix = glide_to(last_mix, stack_mix, coef);\n\tnext_trim = first ? output : 42 * glide_to((last_trim + 36) / 42, (output + 36) / 42, coef) - 36;\n\tnext_gain = dbtoa(next_trim);\n\tmix_delta = first ? 0 : (next_mix - last_mix) / 32;\n\tgain_delta = first ? 0 : (next_gain - last_gain) / 32;\n\tfor (k = 0; k < 6; k += 1) {\n\t\tenabled = letter(k, a_on, b_on, c_on, d_on, e_on, f_on);\n\t\tfx = letter(k, a_effect, b_effect, c_effect, d_effect, e_effect, f_effect);\n\t\twant = enabled >= 0.5 ? clamp(floor(fx + 0.5), 0, 8) : -1;\n\t\tcurrent = peek(selected, k);\n\t\tif (commit && (first || want != current)) {\n\t\t\t// Forget this letter in constant time. No tap can see older data.\n\t\t\tcurrent = want;\n\t\t\tpoke(selected, want, k);\n\t\t\tpoke(heads, 0, k);\n\t\t\tpoke(counts, 0, k);\n\t\t\tpoke(levels, 0, k);\n\t\t\tfor (j = 0; j < 4; j += 1) {\n\t\t\t\tpoke(memory, 0, k, j);\n\t\t\t}\n\t\t}\n\t\tpending = pending || want != current;\n\t\tx = glide_to(peek(controls, k, 0), letter(k, a_x, b_x, c_x, d_x, e_x, f_x), coef);\n\t\ty = glide_to(peek(controls, k, 1), letter(k, a_y, b_y, c_y, d_y, e_y, f_y), coef);\n\t\told_wet = peek(controls, k, 2);\n\t\tnew_wet = glide_to(old_wet, letter(k, a_mix, b_mix, c_mix, d_mix, e_mix, f_mix), coef);\n\t\tpoke(controls, x, k, 0);\n\t\tpoke(controls, y, k, 1);\n\t\tpoke(controls, new_wet, k, 2);\n\t\tpoke(controls, first ? 0 : (new_wet - old_wet) / 32, k, 3);\n\t\t// Calculate the costly powers and filter coefficients once per chunk.\n\t\tu = 0;\n\t\tv = 0;\n\t\tw = 0;\n\t\tif (current == 0) {\n\t\t\tu = exp2(4 * x);\n\t\t\tv = 1 / sqrt(u);\n\t\t\tw = 1 - exp(-twopi * 600 * pow(30, y) / samplerate);\n\t\t} else if (current == 1) {\n\t\t\tu = tan(pi * min(70 * pow(225, x) / samplerate, 0.44));\n\t\t\tv = 1 / (1 + u * (u + 2 - 1.65 * y));\n\t\t} else if (current == 2) {\n\t\t\tu = 0.06 * pow(64, x) / samplerate;\n\t\t\tv = 0.009 * y * samplerate;\n\t\t} else if (current == 3) {\n\t\t\tu = min(dim(tape) - 2, min(4, division_beats(x, bar_beats) * 60 / bpm) * samplerate);\n\t\t\tv = 0.7 * y;\n\t\t\told_lag = peek(memory, k, 0);\n\t\t\told_fade = peek(memory, k, 2);\n\t\t\tif (old_lag == 0) {\n\t\t\t\tpoke(memory, u, k, 0);\n\t\t\t} else if (old_fade <= 0 && abs(u - old_lag) > 0.1) {\n\t\t\t\tpoke(memory, u, k, 1);\n\t\t\t\tpoke(memory, 1, k, 2);\n\t\t\t}\n\t\t} else if (current == 4) {\n\t\t\tu = 0.32 + 0.6 * x;\n\t\t\tv = 1 - 0.92 * y;\n\t\t} else if (current == 5) {\n\t\t\tu = 1 / division_beats(x, bar_beats);\n\t\t\tv = 0.5 * y;\n\t\t} else if (current == 6) {\n\t\t\tu = x;\n\t\t\tv = min(1, 2 - 2 * y);\n\t\t\tw = min(1, 2 * y);\n\t\t} else if (current == 7) {\n\t\t\tu = dbtoa(-6 - 36 * x);\n\t\t\tv = 1 - 1 / (1 + 11 * y);\n\t\t} else if (current == 8) {\n\t\t\tu = exp2(16 - floor(13 * x + 0.5));\n\t\t\tv = 1 + floor(31 * y + 0.5);\n\t\t}\n\t\tpoke(factors, u, k, 0);\n\t\tpoke(factors, v, k, 1);\n\t\tpoke(factors, w, k, 2);\n\t}\n}\nactive_code = code;\nchanging = pending;\nlast_mix = next_mix;\nlast_trim = next_trim;\nlast_gain = next_gain;\nmix_slope = mix_delta;\ntrim_slope = gain_delta;\n\nremain = 31 - block_at;\nroom_size = floor(samplerate * 0.05) + 2;\nsize = dim(tape);\nsigL = dryL;\nsigR = dryR;\nfor (row = 0; row < 6; row += 1) {\n\tslot = peek(sequence, row);\n\tkind = peek(selected, slot);\n\tif (kind >= 0) {\n\t\tp = peek(factors, slot, 0);\n\t\tq = peek(factors, slot, 1);\n\t\tr = peek(factors, slot, 2);\n\t\twetL = sigL;\n\t\twetR = sigR;\n\t\tif (kind == 0) {\n\t\t\t// Drive. Saturate before the tone filter.\n\t\t\twetL = mix(peek(memory, slot, 0), tanh(sigL * p) * q, r);\n\t\t\twetR = mix(peek(memory, slot, 1), tanh(sigR * p) * q, r);\n\t\t\tpoke(memory, fixdenorm(wetL), slot, 0);\n\t\t\tpoke(memory, fixdenorm(wetR), slot, 1);\n\t\t} else if (kind == 1) {\n\t\t\t// Low pass. Topology-preserving state-variable filter.\n\t\t\tlowL = peek(memory, slot, 0);\n\t\t\tlowR = peek(memory, slot, 1);\n\t\t\tbandL = peek(memory, slot, 2);\n\t\t\tbandR = peek(memory, slot, 3);\n\t\t\tbL = q * (bandL + p * (sigL - lowL));\n\t\t\tbR = q * (bandR + p * (sigR - lowR));\n\t\t\twetL = lowL + p * bL;\n\t\t\twetR = lowR + p * bR;\n\t\t\tpoke(memory, fixdenorm(2 * wetL - lowL), slot, 0);\n\t\t\tpoke(memory, fixdenorm(2 * wetR - lowR), slot, 1);\n\t\t\tpoke(memory, fixdenorm(2 * bL - bandL), slot, 2);\n\t\t\tpoke(memory, fixdenorm(2 * bR - bandR), slot, 3);\n\t\t} else if (kind == 2 || kind == 3) {\n\t\t\thead = peek(heads, slot);\n\t\t\tvalid = peek(counts, slot);\n\t\t\tch = 2 * slot;\n\t\t\tlead = peek(memory, slot, 0);\n\t\t\tif (kind == 2) {\n\t\t\t\t// Chorus. One quarter cycle of separation.\n\t\t\t\tlagL = 0.014 * samplerate + q * sin(twopi * lead);\n\t\t\t\tlagR = 0.014 * samplerate + q * cos(twopi * lead);\n\t\t\t\tiL, jL, aL, b0L = tap_pair(head, lagL, valid, size);\n\t\t\t\tiR, jR, aR, b0R = tap_pair(head, lagR, valid, size);\n\t\t\t\twetL = peek(tape, iL, ch) * aL + peek(tape, jL, ch) * b0L;\n\t\t\t\twetR = peek(tape, iR, ch + 1) * aR + peek(tape, jR, ch + 1) * b0R;\n\t\t\t\tpoke(tape, sigL, head, ch);\n\t\t\t\tpoke(tape, sigR, head, ch + 1);\n\t\t\t\tpoke(memory, wrap(lead + p, 0, 1), slot, 0);\n\t\t\t} else {\n\t\t\t\t// Echo. Crossfade stationary taps over 15 ms. Feedback\n\t\t\t\t// crosses the stereo field only inside this letter.\n\t\t\t\ti0, j0, a0, b0 = tap_pair(head, lead, valid, size);\n\t\t\t\twetL = peek(tape, i0, ch) * a0 + peek(tape, j0, ch) * b0;\n\t\t\t\twetR = peek(tape, i0, ch + 1) * a0 + peek(tape, j0, ch + 1) * b0;\n\t\t\t\tfade = peek(memory, slot, 2);\n\t\t\t\tif (fade > 0) {\n\t\t\t\t\tnext_lag = peek(memory, slot, 1);\n\t\t\t\t\ti1, j1, a1, b1 = tap_pair(head, next_lag, valid, size);\n\t\t\t\t\ttapL = peek(tape, i1, ch) * a1 + peek(tape, j1, ch) * b1;\n\t\t\t\t\ttapR = peek(tape, i1, ch + 1) * a1 + peek(tape, j1, ch + 1) * b1;\n\t\t\t\t\twetL = mix(wetL, tapL, 1 - fade);\n\t\t\t\t\twetR = mix(wetR, tapR, 1 - fade);\n\t\t\t\t\tfade = max(0, fade - 1 / (0.015 * samplerate));\n\t\t\t\t\tpoke(memory, fade, slot, 2);\n\t\t\t\t\tif (fade <= 0) {\n\t\t\t\t\t\tpoke(memory, next_lag, slot, 0);\n\t\t\t\t\t}\n\t\t\t\t}\n\t\t\t\tpoke(tape, fixdenorm(sigL + q * wetR), head, ch);\n\t\t\t\tpoke(tape, fixdenorm(sigR + q * wetL), head, ch + 1);\n\t\t\t}\n\t\t\tpoke(heads, head + 1 >= size ? 0 : head + 1, slot);\n\t\t\tpoke(counts, min(valid + 1, size), slot);\n\t\t} else if (kind == 4) {\n\t\t\t// Room. Four damped delays coupled by an orthogonal reflection.\n\t\t\th = peek(heads, slot);\n\t\t\tn = peek(counts, slot);\n\t\t\tchannel = 2 * slot;\n\t\t\tt0 = floor(0.0297 * samplerate + 0.5);\n\t\t\tt1 = floor(0.0371 * samplerate + 0.5);\n\t\t\tt2 = floor(0.0411 * samplerate + 0.5);\n\t\t\tt3 = floor(0.0473 * samplerate + 0.5);\n\t\t\td0 = (n >= t0) * peek(tape, room_tap(h, t0, room_size), channel);\n\t\t\td1 = (n >= t1) * peek(tape, room_tap(h, t1, room_size), channel + 1);\n\t\t\td2 = (n >= t2) * peek(tape, room_size + room_tap(h, t2, room_size), channel);\n\t\t\td3 = (n >= t3) * peek(tape, room_size + room_tap(h, t3, room_size), channel + 1);\n\t\t\tz0 = fixdenorm(mix(peek(memory, slot, 0), d0, q));\n\t\t\tz1 = fixdenorm(mix(peek(memory, slot, 1), d1, q));\n\t\t\tz2 = fixdenorm(mix(peek(memory, slot, 2), d2, q));\n\t\t\tz3 = fixdenorm(mix(peek(memory, slot, 3), d3, q));\n\t\t\tpoke(memory, z0, slot, 0);\n\t\t\tpoke(memory, z1, slot, 1);\n\t\t\tpoke(memory, z2, slot, 2);\n\t\t\tpoke(memory, z3, slot, 3);\n\t\t\thalf_sum = 0.5 * (z0 + z1 + z2 + z3);\n\t\t\tpoke(tape, 0.4 * sigL + (z0 - half_sum) * p, h, channel);\n\t\t\tpoke(tape, 0.4 * sigR + (z1 - half_sum) * p, h, channel + 1);\n\t\t\tpoke(tape, 0.4 * sigL + (z2 - half_sum) * p, room_size + h, channel);\n\t\t\tpoke(tape, 0.4 * sigR + (z3 - half_sum) * p, room_size + h, channel + 1);\n\t\t\tpoke(heads, h + 1 >= room_size ? 0 : h + 1, slot);\n\t\t\tpoke(counts, min(n + 1, room_size), slot);\n\t\t\twetL = z0 + z2;\n\t\t\twetR = z1 + z3;\n\t\t} else if (kind == 5) {\n\t\t\t// Pulse. Ease sudden seeks and division changes over 1.25 ms.\n\t\t\tdip = q * (1 - cos(twopi * wrap(now * p, 0, 1)));\n\t\t\tenv = mix(peek(memory, slot, 0), dip, min(1, 800 / samplerate));\n\t\t\tpoke(memory, fixdenorm(env), slot, 0);\n\t\t\twetL = sigL * (1 - env);\n\t\t\twetR = sigR * (1 - env);\n\t\t} else if (kind == 6) {\n\t\t\t// Width and balance.\n\t\t\tmid = 0.5 * (sigL + sigR);\n\t\t\tside = (sigL - sigR) * p;\n\t\t\twetL = (mid + side) * q;\n\t\t\twetR = (mid - side) * r;\n\t\t} else if (kind == 7) {\n\t\t\t// Linked stereo compressor.\n\t\t\tdetector = max(abs(sigL), abs(sigR));\n\t\t\tenv0 = peek(memory, slot, 0);\n\t\t\tenvelope = fixdenorm(mix(env0, detector, (detector > env0 ? 250 : 10) / samplerate));\n\t\t\tpoke(memory, envelope, slot, 0);\n\t\t\treduce = envelope > p ? pow(p / max(p, envelope), q) : 1;\n\t\t\twetL = sigL * reduce;\n\t\t\twetR = sigR * reduce;\n\t\t} else {\n\t\t\t// Crush. Symmetric half-away-from-zero rounding.\n\t\t\tremain_hold = peek(memory, slot, 2);\n\t\t\tif (remain_hold < 1) {\n\t\t\t\tpoke(memory, sign(sigL) * floor(abs(sigL) * p + 0.5) / p, slot, 0);\n\t\t\t\tpoke(memory, sign(sigR) * floor(abs(sigR) * p + 0.5) / p, slot, 1);\n\t\t\t\tremain_hold = q;\n\t\t\t}\n\t\t\tpoke(memory, remain_hold - 1, slot, 2);\n\t\t\twetL = peek(memory, slot, 0);\n\t\t\twetR = peek(memory, slot, 1);\n\t\t}\n\t\tamount = peek(controls, slot, 2) - remain * peek(controls, slot, 3);\n\t\tsigL = mix(sigL, wetL, amount);\n\t\tsigR = mix(sigR, wetR, amount);\n\t\tmeter = max(peek(levels, slot) * (1 - 12 / samplerate), max(abs(sigL), abs(sigR)));\n\t\tpoke(levels, fixdenorm(meter), slot);\n\t}\n}\n\nroute_wet = clamp(route_wet + (changing ? -1 : 1) / (0.005 * samplerate), 0, 1);\ntotal = (last_mix - remain * mix_slope) * route_wet;\nlevel = last_gain - remain * trim_slope;\nout1 = finish(dryL, sigL, total, level);\nout2 = finish(dryR, sigR, total, level);\nout3 = peek(levels, 0);\nout4 = peek(levels, 1);\nout5 = peek(levels, 2);\nout6 = peek(levels, 3);\nout7 = peek(levels, 4);\nout8 = peek(levels, 5);\nblock_at = block_at >= 31 ? 0 : block_at + 1;\n",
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
              },
              {
                "box": {
                  "id": "out-5",
                  "numinlets": 1,
                  "numoutlets": 0,
                  "patching_rect": [
                    500,
                    560,
                    38,
                    22
                  ],
                  "maxclass": "newobj",
                  "text": "out 5"
                }
              },
              {
                "box": {
                  "id": "out-6",
                  "numinlets": 1,
                  "numoutlets": 0,
                  "patching_rect": [
                    620,
                    560,
                    38,
                    22
                  ],
                  "maxclass": "newobj",
                  "text": "out 6"
                }
              },
              {
                "box": {
                  "id": "out-7",
                  "numinlets": 1,
                  "numoutlets": 0,
                  "patching_rect": [
                    740,
                    560,
                    38,
                    22
                  ],
                  "maxclass": "newobj",
                  "text": "out 7"
                }
              },
              {
                "box": {
                  "id": "out-8",
                  "numinlets": 1,
                  "numoutlets": 0,
                  "patching_rect": [
                    860,
                    560,
                    38,
                    22
                  ],
                  "maxclass": "newobj",
                  "text": "out 8"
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
                    "in-3",
                    0
                  ],
                  "destination": [
                    "code",
                    2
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
              },
              {
                "patchline": {
                  "source": [
                    "code",
                    4
                  ],
                  "destination": [
                    "out-5",
                    0
                  ]
                }
              },
              {
                "patchline": {
                  "source": [
                    "code",
                    5
                  ],
                  "destination": [
                    "out-6",
                    0
                  ]
                }
              },
              {
                "patchline": {
                  "source": [
                    "code",
                    6
                  ],
                  "destination": [
                    "out-7",
                    0
                  ]
                }
              },
              {
                "patchline": {
                  "source": [
                    "code",
                    7
                  ],
                  "destination": [
                    "out-8",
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
          "id": "obj-7",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            "signal"
          ],
          "patching_rect": [
            200,
            420,
            89,
            22
          ],
          "text": "plugphasor~"
        }
      },
      {
        "box": {
          "id": "obj-8",
          "maxclass": "v8.codebox",
          "numinlets": 1,
          "numoutlets": 5,
          "outlettype": [
            "",
            "",
            "",
            "",
            ""
          ],
          "patching_rect": [
            2020,
            420,
            420,
            120
          ],
          "code": "var RECTS = {\"a_paint\": [5, 5, 153, 159], \"a_base\": [9, 84, 145, 76], \"a_letter\": [13, 9, 16, 19], \"a_effect\": [31, 9, 121, 19], \"a_face\": [9, 29, 145, 54], \"a_x\": [10, 86, 47, 48], \"a_y\": [58, 86, 47, 48], \"a_mix\": [106, 86, 47, 48], \"a_on\": [57, 137, 49, 20], \"a_earlier\": [11, 137, 44, 20], \"a_later\": [108, 137, 44, 20], \"b_paint\": [162, 5, 153, 159], \"b_base\": [166, 84, 145, 76], \"b_letter\": [170, 9, 16, 19], \"b_effect\": [188, 9, 121, 19], \"b_face\": [166, 29, 145, 54], \"b_x\": [167, 86, 47, 48], \"b_y\": [215, 86, 47, 48], \"b_mix\": [263, 86, 47, 48], \"b_on\": [214, 137, 49, 20], \"b_earlier\": [168, 137, 44, 20], \"b_later\": [265, 137, 44, 20], \"c_paint\": [319, 5, 153, 159], \"c_base\": [323, 84, 145, 76], \"c_letter\": [327, 9, 16, 19], \"c_effect\": [345, 9, 121, 19], \"c_face\": [323, 29, 145, 54], \"c_x\": [324, 86, 47, 48], \"c_y\": [372, 86, 47, 48], \"c_mix\": [420, 86, 47, 48], \"c_on\": [371, 137, 49, 20], \"c_earlier\": [325, 137, 44, 20], \"c_later\": [422, 137, 44, 20], \"d_paint\": [476, 5, 153, 159], \"d_base\": [480, 84, 145, 76], \"d_letter\": [484, 9, 16, 19], \"d_effect\": [502, 9, 121, 19], \"d_face\": [480, 29, 145, 54], \"d_x\": [481, 86, 47, 48], \"d_y\": [529, 86, 47, 48], \"d_mix\": [577, 86, 47, 48], \"d_on\": [528, 137, 49, 20], \"d_earlier\": [482, 137, 44, 20], \"d_later\": [579, 137, 44, 20], \"e_paint\": [633, 5, 153, 159], \"e_base\": [637, 84, 145, 76], \"e_letter\": [641, 9, 16, 19], \"e_effect\": [659, 9, 121, 19], \"e_face\": [637, 29, 145, 54], \"e_x\": [638, 86, 47, 48], \"e_y\": [686, 86, 47, 48], \"e_mix\": [734, 86, 47, 48], \"e_on\": [685, 137, 49, 20], \"e_earlier\": [639, 137, 44, 20], \"e_later\": [736, 137, 44, 20], \"f_paint\": [790, 5, 153, 159], \"f_base\": [794, 84, 145, 76], \"f_letter\": [798, 9, 16, 19], \"f_effect\": [816, 9, 121, 19], \"f_face\": [794, 29, 145, 54], \"f_x\": [795, 86, 47, 48], \"f_y\": [843, 86, 47, 48], \"f_mix\": [891, 86, 47, 48], \"f_on\": [842, 137, 49, 20], \"f_earlier\": [796, 137, 44, 20], \"f_later\": [893, 137, 44, 20]};\nvar BANK = [{\"a_mix\": 0.3199999928474426, \"b_mix\": 0.5, \"c_mix\": 0.23000000417232513, \"d_mix\": 0.1899999976158142, \"e_mix\": 0.1599999964237213, \"f_mix\": 0.47999998927116394, \"stack_mix\": 1.0, \"output\": 0.0, \"order\": 0, \"a_effect\": 0, \"a_on\": 1, \"a_x\": 0.2800000011920929, \"a_y\": 0.75, \"b_effect\": 7, \"b_on\": 1, \"b_x\": 0.44999998807907104, \"b_y\": 0.3499999940395355, \"c_effect\": 2, \"c_on\": 1, \"c_x\": 0.3199999928474426, \"c_y\": 0.5, \"d_effect\": 3, \"d_on\": 1, \"d_x\": 0.4000000059604645, \"d_y\": 0.4099999964237213, \"e_effect\": 4, \"e_on\": 1, \"e_x\": 0.44999998807907104, \"e_y\": 0.6000000238418579, \"f_effect\": 6, \"f_on\": 1, \"f_x\": 0.6000000238418579, \"f_y\": 0.5}, {\"a_mix\": 0.3199999928474426, \"b_mix\": 0.5, \"c_mix\": 0.23000000417232513, \"d_mix\": 0.1899999976158142, \"e_mix\": 0.1599999964237213, \"f_mix\": 0.47999998927116394, \"stack_mix\": 1.0, \"output\": 0.0, \"order\": 0, \"a_effect\": 0, \"a_on\": 0, \"a_x\": 0.2800000011920929, \"a_y\": 0.75, \"b_effect\": 7, \"b_on\": 0, \"b_x\": 0.44999998807907104, \"b_y\": 0.3499999940395355, \"c_effect\": 2, \"c_on\": 0, \"c_x\": 0.3199999928474426, \"c_y\": 0.5, \"d_effect\": 3, \"d_on\": 0, \"d_x\": 0.4000000059604645, \"d_y\": 0.4099999964237213, \"e_effect\": 4, \"e_on\": 0, \"e_x\": 0.44999998807907104, \"e_y\": 0.6000000238418579, \"f_effect\": 6, \"f_on\": 0, \"f_x\": 0.6000000238418579, \"f_y\": 0.5}, {\"a_mix\": 0.3199999928474426, \"b_mix\": 0.5, \"c_mix\": 0.41999998688697815, \"d_mix\": 0.38999998569488525, \"e_mix\": 0.10000000149011612, \"f_mix\": 0.47999998927116394, \"stack_mix\": 1.0, \"output\": 0.0, \"order\": 0, \"a_effect\": 0, \"a_on\": 0, \"a_x\": 0.2800000011920929, \"a_y\": 0.75, \"b_effect\": 7, \"b_on\": 0, \"b_x\": 0.44999998807907104, \"b_y\": 0.3499999940395355, \"c_effect\": 3, \"c_on\": 1, \"c_x\": 0.20000000298023224, \"c_y\": 0.5, \"d_effect\": 3, \"d_on\": 1, \"d_x\": 0.4000000059604645, \"d_y\": 0.4099999964237213, \"e_effect\": 4, \"e_on\": 1, \"e_x\": 0.44999998807907104, \"e_y\": 0.6000000238418579, \"f_effect\": 6, \"f_on\": 1, \"f_x\": 0.6000000238418579, \"f_y\": 0.5}, {\"a_mix\": 0.800000011920929, \"b_mix\": 1.0, \"c_mix\": 0.23000000417232513, \"d_mix\": 0.1899999976158142, \"e_mix\": 0.10000000149011612, \"f_mix\": 0.47999998927116394, \"stack_mix\": 1.0, \"output\": 0.0, \"order\": 0, \"a_effect\": 8, \"a_on\": 1, \"a_x\": 0.800000011920929, \"a_y\": 0.1899999976158142, \"b_effect\": 1, \"b_on\": 1, \"b_x\": 0.6299999952316284, \"b_y\": 0.3499999940395355, \"c_effect\": 2, \"c_on\": 0, \"c_x\": 0.3199999928474426, \"c_y\": 0.5, \"d_effect\": 3, \"d_on\": 0, \"d_x\": 0.4000000059604645, \"d_y\": 0.4099999964237213, \"e_effect\": 4, \"e_on\": 1, \"e_x\": 0.44999998807907104, \"e_y\": 0.6000000238418579, \"f_effect\": 6, \"f_on\": 1, \"f_x\": 0.10000000149011612, \"f_y\": 0.5}, {\"a_mix\": 0.3199999928474426, \"b_mix\": 0.5, \"c_mix\": 0.23000000417232513, \"d_mix\": 0.1899999976158142, \"e_mix\": 0.550000011920929, \"f_mix\": 1.0, \"stack_mix\": 1.0, \"output\": 0.0, \"order\": 0, \"a_effect\": 0, \"a_on\": 0, \"a_x\": 0.2800000011920929, \"a_y\": 0.75, \"b_effect\": 7, \"b_on\": 0, \"b_x\": 0.44999998807907104, \"b_y\": 0.3499999940395355, \"c_effect\": 2, \"c_on\": 0, \"c_x\": 0.3199999928474426, \"c_y\": 0.5, \"d_effect\": 3, \"d_on\": 0, \"d_x\": 0.4000000059604645, \"d_y\": 0.4099999964237213, \"e_effect\": 4, \"e_on\": 1, \"e_x\": 0.800000011920929, \"e_y\": 0.6000000238418579, \"f_effect\": 5, \"f_on\": 1, \"f_x\": 0.5, \"f_y\": 0.9399999976158142}, {\"a_mix\": 0.3199999928474426, \"b_mix\": 0.5, \"c_mix\": 0.44999998807907104, \"d_mix\": 0.1899999976158142, \"e_mix\": 0.1599999964237213, \"f_mix\": 0.47999998927116394, \"stack_mix\": 1.0, \"output\": 0.0, \"order\": 120, \"a_effect\": 0, \"a_on\": 1, \"a_x\": 0.550000011920929, \"a_y\": 0.75, \"b_effect\": 7, \"b_on\": 1, \"b_x\": 0.44999998807907104, \"b_y\": 0.3499999940395355, \"c_effect\": 2, \"c_on\": 1, \"c_x\": 0.20999999344348907, \"c_y\": 0.5, \"d_effect\": 3, \"d_on\": 0, \"d_x\": 0.4000000059604645, \"d_y\": 0.4099999964237213, \"e_effect\": 4, \"e_on\": 1, \"e_x\": 0.44999998807907104, \"e_y\": 0.6000000238418579, \"f_effect\": 6, \"f_on\": 1, \"f_x\": 0.7300000190734863, \"f_y\": 0.5}, {\"a_mix\": 0.10000000149011612, \"b_mix\": 0.10000000149011612, \"c_mix\": 0.10000000149011612, \"d_mix\": 0.10000000149011612, \"e_mix\": 0.10000000149011612, \"f_mix\": 0.10000000149011612, \"stack_mix\": 1.0, \"output\": 0.0, \"order\": 0, \"a_effect\": 0, \"a_on\": 1, \"a_x\": 0.2800000011920929, \"a_y\": 0.75, \"b_effect\": 7, \"b_on\": 1, \"b_x\": 0.44999998807907104, \"b_y\": 0.3499999940395355, \"c_effect\": 2, \"c_on\": 1, \"c_x\": 0.3199999928474426, \"c_y\": 0.5, \"d_effect\": 3, \"d_on\": 1, \"d_x\": 0.4000000059604645, \"d_y\": 0.4099999964237213, \"e_effect\": 4, \"e_on\": 1, \"e_x\": 0.44999998807907104, \"e_y\": 0.6000000238418579, \"f_effect\": 6, \"f_on\": 1, \"f_x\": 0.6000000238418579, \"f_y\": 0.5}];\nvar PALETTE = [[1.0, 0.592157, 0.247059, 1.0], [0.690196, 0.74902, 0.45098, 1.0], [0.156863, 0.384314, 0.572549, 1.0], [0.086275, 0.372549, 0.333333, 1.0], [0.937255, 0.87451, 0.745098, 1.0], [0.976471, 0.803922, 0.286275, 1.0], [0.462745, 0.305882, 0.541176, 1.0], [0.258824, 0.298039, 0.329412, 1.0], [0.658824, 0.227451, 0.207843, 1.0]];\nvar INKS = [[0.062745, 0.090196, 0.098039, 1.0], [0.062745, 0.090196, 0.098039, 1.0], [0.988235, 0.980392, 0.952941, 1.0], [0.988235, 0.980392, 0.952941, 1.0], [0.062745, 0.090196, 0.098039, 1.0], [0.062745, 0.090196, 0.098039, 1.0], [0.988235, 0.980392, 0.952941, 1.0], [0.988235, 0.980392, 0.952941, 1.0], [0.988235, 0.980392, 0.952941, 1.0]];\nvar PITCH = 157;\n// The permanent letter is always the destination of automation. Only the\n// front-panel positions and the single stored order change when moving.\ninlets = 1; outlets = 5;\nvar LETTERS = \"abcdef\", WEIGHTS = [120, 24, 6, 2, 1, 1];\nvar P = { tempo:120, live_num:4, live_den:4, follow_live:1, manual_bpm:120, manual_num:4, manual_den:4 };\nfor (var key in BANK[0]) P[key] = BANK[0][key];\nvar homes = this.patcher, lastPath = \"\", fixed = false;\nvar layoutTask = new Task(arrange, this);\nfunction notifydeleted() { layoutTask.cancel(); }\nfunction decode(n) {\n    var rest = LETTERS.split(\"\"), row = \"\";\n    n = Math.max(0, Math.min(719, Math.round(n)));\n    for (var i = 0; i < 6; i++) {\n        row += rest.splice(Math.floor(n / WEIGHTS[i]), 1)[0];\n        n %= WEIGHTS[i];\n    }\n    return row;\n}\nfunction encode(row) {\n    var rest = LETTERS.split(\"\"), n = 0;\n    for (var i = 0; i < 6; i++) {\n        var j = rest.indexOf(row[i]);\n        if (j < 0) return -1;\n        rest.splice(j, 1);\n        n += j * WEIGHTS[i];\n    }\n    return n;\n}\nfunction positionOne(row, name) {\n    var c = name[0], target = homes.getnamed(name), rect = RECTS[name].slice();\n    rect[0] += (row.indexOf(c) - LETTERS.indexOf(c)) * PITCH;\n    if (typeof target.setattr === \"function\") {\n        target.setattr(\"presentation_rect\", rect);\n        if (typeof target.getattr === \"function\") {\n            var seen = target.getattr(\"presentation_rect\");\n            if (!seen || Math.abs(seen[0] - rect[0]) > 0.5) throw new Error(\"fixed presentation\");\n        }\n    } else {\n        // Plain boxes in the repository's Max object model.\n        target.presentation_rect = rect;\n    }\n}\nfunction arrange() {\n    var row = decode(P.order);\n    if (row === lastPath || fixed) return;\n    try {\n        for (var name in RECTS) positionOne(row, name);\n        lastPath = row;\n    } catch (err) {\n        fixed = true;\n        // A host can refuse only one box partway through an otherwise valid\n        // move. Restore every other control to its last confirmed rectangle.\n        for (var key in RECTS) {\n            try { positionOne(lastPath || LETTERS, key); } catch (ignored) {}\n        }\n    }\n}\nfunction showPath() {\n    var row = decode(P.order);\n    outlet(2, \"master\", \"path\", row.toUpperCase());\n    if (!fixed && row !== lastPath) layoutTask.schedule(0);\n}\nfunction face(c, tint) {\n    var kind = P[c + \"_effect\"], live = P.follow_live;\n    var bpm = live ? P.tempo : P.manual_bpm;\n    var bar = 4 * (live ? P.live_num : P.manual_num) / Math.max(1, live ? P.live_den : P.manual_den);\n    if (tint) {\n        var tintRGB = PALETTE[kind], inkRGB = INKS[kind];\n        outlet(3, c, \"tint\", tintRGB[0], tintRGB[1], tintRGB[2], 1);\n        outlet(3, c, \"ink\", inkRGB[0], inkRGB[1], inkRGB[2], 1);\n    }\n    outlet(2, c, \"state\", kind, P[c + \"_x\"], P[c + \"_y\"], P[c + \"_mix\"], P[c + \"_on\"],\n           bpm, Math.max(0.125, bar), INKS[kind][0] > 0.5 ? 1 : 0);\n}\nfunction refresh(tint) {\n    for (var i = 0; i < 6; i++) face(LETTERS[i], tint);\n}\nfunction bang() { refresh(true); showPath(); }\nfunction expand() {\n    // A fresh snapshot also covers a Set restored while the editor was closed.\n    for (var id in P) outlet(4, \"param\", id, P[id]);\n    outlet(4, \"front\");\n}\nfunction param(id, value) {\n    if (!isFinite(value) || !(id in P)) return;\n    outlet(4, \"param\", id, value);\n    if (id === \"order\") {\n        P.order = Math.max(0, Math.min(719, Math.round(value)));\n        showPath();\n        return;\n    }\n    if (P[id] === value) return;\n    P[id] = value;\n    if (id[1] === \"_\") face(id[0], id.slice(2) === \"effect\");\n    else if (id !== \"stack_mix\" && id !== \"output\") refresh(false);\n}\nfunction put(id, value) {\n    P[id] = value;\n    outlet(0, id, value);  // 'set' to the one real Live control\n    outlet(1, id, value);  // 'set' suppresses its ordinary output\n    outlet(4, \"param\", id, value);\n}\nfunction move(c, step, pressed) {\n    if (pressed === 0 || (step !== 1 && step !== -1)) return;\n    var row = decode(P.order).split(\"\"), i = row.indexOf(c);\n    if (i < 0 || i + step < 0 || i + step > 5) return;\n    row.splice(i, 1);\n    row.splice(i + step, 0, c);\n    put(\"order\", encode(row));\n    showPath();\n}\nfunction recall(n) {\n    // The menu is a command. It never re-applies a sound on project recall.\n    if (!(n > 0 && n <= BANK.length && n === Math.floor(n))) return;\n    var row = BANK[n - 1];\n    outlet(0, \"factory\", 0);\n    for (var id in row) put(id, row[id]);\n    bang();\n}\n",
          "filename": "none",
          "fontface": 0,
          "fontname": "<Monospaced>",
          "fontsize": 11,
          "saved_object_attributes": {
            "parameter_enable": 0
          },
          "varname": "board"
        }
      },
      {
        "box": {
          "id": "obj-9",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            2020,
            360,
            103,
            22
          ],
          "text": "prepend param"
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
            380,
            190,
            103,
            22
          ],
          "text": "prepend tempo"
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
            380,
            40,
            103,
            22
          ],
          "text": "path live_set"
        }
      },
      {
        "box": {
          "id": "obj-12",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            ""
          ],
          "patching_rect": [
            380,
            70,
            75,
            22
          ],
          "text": "live.path"
        }
      },
      {
        "box": {
          "id": "obj-13",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "bang",
            ""
          ],
          "patching_rect": [
            380,
            100,
            47,
            22
          ],
          "text": "t b l"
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
            380,
            130,
            110,
            22
          ],
          "text": "property tempo"
        }
      },
      {
        "box": {
          "id": "obj-15",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            380,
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
          "id": "obj-16",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            580,
            190,
            124,
            22
          ],
          "text": "prepend live_num"
        }
      },
      {
        "box": {
          "id": "obj-17",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            580,
            40,
            103,
            22
          ],
          "text": "path live_set"
        }
      },
      {
        "box": {
          "id": "obj-18",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            ""
          ],
          "patching_rect": [
            580,
            70,
            75,
            22
          ],
          "text": "live.path"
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
            ""
          ],
          "patching_rect": [
            580,
            100,
            47,
            22
          ],
          "text": "t b l"
        }
      },
      {
        "box": {
          "id": "obj-20",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            580,
            130,
            208,
            22
          ],
          "text": "property signature_numerator"
        }
      },
      {
        "box": {
          "id": "obj-21",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            580,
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
          "id": "obj-22",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            780,
            190,
            124,
            22
          ],
          "text": "prepend live_den"
        }
      },
      {
        "box": {
          "id": "obj-23",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            780,
            40,
            103,
            22
          ],
          "text": "path live_set"
        }
      },
      {
        "box": {
          "id": "obj-24",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            ""
          ],
          "patching_rect": [
            780,
            70,
            75,
            22
          ],
          "text": "live.path"
        }
      },
      {
        "box": {
          "id": "obj-25",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "bang",
            ""
          ],
          "patching_rect": [
            780,
            100,
            47,
            22
          ],
          "text": "t b l"
        }
      },
      {
        "box": {
          "id": "obj-26",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            780,
            130,
            222,
            22
          ],
          "text": "property signature_denominator"
        }
      },
      {
        "box": {
          "id": "obj-27",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            780,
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
          "id": "obj-28",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            980,
            190,
            131,
            22
          ],
          "text": "prepend live_beat"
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
            980,
            40,
            103,
            22
          ],
          "text": "path live_set"
        }
      },
      {
        "box": {
          "id": "obj-30",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            ""
          ],
          "patching_rect": [
            980,
            70,
            75,
            22
          ],
          "text": "live.path"
        }
      },
      {
        "box": {
          "id": "obj-31",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "bang",
            ""
          ],
          "patching_rect": [
            980,
            100,
            47,
            22
          ],
          "text": "t b l"
        }
      },
      {
        "box": {
          "id": "obj-32",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            980,
            130,
            194,
            22
          ],
          "text": "property current_song_time"
        }
      },
      {
        "box": {
          "id": "obj-33",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            980,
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
          "id": "obj-34",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1180,
            190,
            152,
            22
          ],
          "text": "prepend live_playing"
        }
      },
      {
        "box": {
          "id": "obj-35",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1180,
            40,
            103,
            22
          ],
          "text": "path live_set"
        }
      },
      {
        "box": {
          "id": "obj-36",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            ""
          ],
          "patching_rect": [
            1180,
            70,
            75,
            22
          ],
          "text": "live.path"
        }
      },
      {
        "box": {
          "id": "obj-37",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "bang",
            ""
          ],
          "patching_rect": [
            1180,
            100,
            47,
            22
          ],
          "text": "t b l"
        }
      },
      {
        "box": {
          "id": "obj-38",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1180,
            130,
            145,
            22
          ],
          "text": "property is_playing"
        }
      },
      {
        "box": {
          "id": "obj-39",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            1180,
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
          "id": "obj-40",
          "maxclass": "newobj",
          "numinlets": 35,
          "numoutlets": 35,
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
            ""
          ],
          "patching_rect": [
            1620,
            620,
            790,
            22
          ],
          "text": "route a_mix b_mix c_mix d_mix e_mix f_mix stack_mix output order a_effect a_on a_x a_y b_effect b_on b_x b_y c_effect c_on c_x c_y d_effect d_on d_x d_y e_effect e_on e_x e_y f_effect f_on f_x f_y factory"
        }
      },
      {
        "box": {
          "id": "obj-41",
          "maxclass": "newobj",
          "numinlets": 8,
          "numoutlets": 8,
          "outlettype": [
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
            1900,
            850,
            180,
            22
          ],
          "text": "route a b c d e f master"
        }
      },
      {
        "box": {
          "id": "obj-42",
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
            2200,
            850,
            131,
            22
          ],
          "text": "route a b c d e f"
        }
      },
      {
        "box": {
          "id": "obj-212",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2550,
            475,
            40,
            22
          ],
          "presentation_rect": [
            947,
            5,
            185,
            159
          ],
          "presentation": 1,
          "background": 1,
          "ignoreclick": 1,
          "rounded": 4,
          "mode": 0,
          "bgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "varname": "master_base"
        }
      },
      {
        "box": {
          "id": "obj-185",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2550,
            600,
            40,
            22
          ],
          "presentation_rect": [
            794,
            84,
            145,
            76
          ],
          "presentation": 1,
          "background": 1,
          "ignoreclick": 1,
          "rounded": 4,
          "mode": 0,
          "bgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "varname": "f_base"
        }
      },
      {
        "box": {
          "id": "obj-184",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2550,
            575,
            40,
            22
          ],
          "presentation_rect": [
            790,
            5,
            153,
            159
          ],
          "presentation": 1,
          "background": 1,
          "ignoreclick": 1,
          "rounded": 6,
          "mode": 0,
          "bgcolor": [
            0.462745,
            0.305882,
            0.541176,
            1.0
          ],
          "varname": "f_paint"
        }
      },
      {
        "box": {
          "id": "obj-46",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2640,
            325,
            40,
            22
          ],
          "text": "A",
          "presentation_rect": [
            13,
            9,
            16,
            19
          ],
          "presentation": 1,
          "varname": "a_letter",
          "fontname": "Ableton Sans Medium",
          "fontsize": 11.0,
          "fontface": 1,
          "textcolor": [
            0.062745,
            0.090196,
            0.098039,
            1.0
          ],
          "textjustification": 0
        }
      },
      {
        "box": {
          "id": "obj-47",
          "maxclass": "newobj",
          "numinlets": 3,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            ""
          ],
          "patching_rect": [
            1540,
            910,
            110,
            22
          ],
          "text": "route tint ink"
        }
      },
      {
        "box": {
          "id": "obj-48",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1540,
            950,
            145,
            22
          ],
          "text": "prepend bgfillcolor"
        }
      },
      {
        "box": {
          "id": "obj-49",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1540,
            980,
            131,
            22
          ],
          "text": "prepend textcolor"
        }
      },
      {
        "box": {
          "id": "obj-50",
          "maxclass": "live.menu",
          "numinlets": 1,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            "float"
          ],
          "patching_rect": [
            260,
            250,
            121,
            19
          ],
          "varname": "a_effect",
          "parameter_enable": 1,
          "annotation": "Change this processor and clear its tail. Control automation keeps the same letter and knob. Choices: Drive, Low pass, Chorus, Echo, Room, Pulse, Width, Compressor, Crush. Default Drive.",
          "annotation_name": "A Effect",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            31,
            9,
            121,
            19
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "A Effect",
              "parameter_enum": [
                "Drive",
                "Low pass",
                "Chorus",
                "Echo",
                "Room",
                "Pulse",
                "Width",
                "Compressor",
                "Crush"
              ],
              "parameter_info": "Change this processor and clear its tail. Control automation keeps the same letter and knob. Choices: Drive, Low pass, Chorus, Echo, Room, Pulse, Width, Compressor, Crush. Default Drive.",
              "parameter_initial": [
                0
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "A Effect",
              "parameter_mmax": 8,
              "parameter_modmode": 0,
              "parameter_shortname": "A Effect",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "hltcolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "tricolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-51",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            260,
            302,
            124,
            22
          ],
          "text": "prepend a_effect"
        }
      },
      {
        "box": {
          "id": "obj-52",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1620,
            692,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-53",
          "maxclass": "v8ui",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            330,
            1010,
            40,
            22
          ],
          "filename": "ct-fx_stack-pedal-4d5b4bd4.js",
          "varname": "a_face",
          "presentation": 1,
          "presentation_rect": [
            9,
            29,
            145,
            54
          ],
          "border": 0,
          "ignoreclick": 1,
          "parameter_enable": 0,
          "embed": 0,
          "textfile": {
            "filename": "ct-fx_stack-pedal-4d5b4bd4.js",
            "flags": 0,
            "embed": 0,
            "autowatch": 1
          }
        }
      },
      {
        "box": {
          "id": "obj-54",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            "float"
          ],
          "patching_rect": [
            330,
            940,
            96,
            22
          ],
          "text": "snapshot~ 33"
        }
      },
      {
        "box": {
          "id": "obj-55",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            330,
            970,
            96,
            22
          ],
          "text": "prepend peak"
        }
      },
      {
        "box": {
          "id": "obj-56",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            405,
            250,
            47,
            48
          ],
          "varname": "a_x",
          "parameter_enable": 1,
          "annotation": "In effect menu order, turn up Drive, Cutoff, Rate, Time, Decay, Period, Width, Threshold or Bits. Changing effect reuses this position. Range 0 to 1, default 0.28.",
          "annotation_name": "A Control 1",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            10,
            86,
            47,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "A Control 1",
              "parameter_info": "In effect menu order, turn up Drive, Cutoff, Rate, Time, Decay, Period, Width, Threshold or Bits. Changing effect reuses this position. Range 0 to 1, default 0.28.",
              "parameter_initial": [
                0.2800000011920929
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "A Control 1",
              "parameter_mmax": 1.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "A Ctrl 1",
              "parameter_type": 0,
              "parameter_unitstyle": 1
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activedialcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activefgdialcolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "activeneedlecolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "showname": 0,
          "shownumber": 0
        }
      },
      {
        "box": {
          "id": "obj-57",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            405,
            302,
            89,
            22
          ],
          "text": "prepend a_x"
        }
      },
      {
        "box": {
          "id": "obj-58",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1816,
            692,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-59",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            550,
            250,
            47,
            48
          ],
          "varname": "a_y",
          "parameter_enable": 1,
          "annotation": "In effect menu order, turn up Tone, Resonance, Depth, Feedback, Damping, Depth, Balance, Ratio or Hold. Changing effect reuses this position. Range 0 to 1, default 0.75.",
          "annotation_name": "A Control 2",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            58,
            86,
            47,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "A Control 2",
              "parameter_info": "In effect menu order, turn up Tone, Resonance, Depth, Feedback, Damping, Depth, Balance, Ratio or Hold. Changing effect reuses this position. Range 0 to 1, default 0.75.",
              "parameter_initial": [
                0.75
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "A Control 2",
              "parameter_mmax": 1.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "A Ctrl 2",
              "parameter_type": 0,
              "parameter_unitstyle": 1
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activedialcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activefgdialcolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "activeneedlecolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "showname": 0,
          "shownumber": 0
        }
      },
      {
        "box": {
          "id": "obj-60",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            550,
            302,
            89,
            22
          ],
          "text": "prepend a_y"
        }
      },
      {
        "box": {
          "id": "obj-61",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1914,
            692,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-62",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            695,
            250,
            47,
            48
          ],
          "varname": "a_mix",
          "parameter_enable": 1,
          "annotation": "Blend this pedal with its input. At zero, echoes continue running silently. Range 0 to 1, default 0.32.",
          "annotation_name": "Wet A",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            106,
            86,
            47,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Wet A",
              "parameter_info": "Blend this pedal with its input. At zero, echoes continue running silently. Range 0 to 1, default 0.32.",
              "parameter_initial": [
                0.3199999928474426
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Wet A",
              "parameter_mmax": 1.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "Wet A",
              "parameter_type": 0,
              "parameter_unitstyle": 1
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activedialcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activefgdialcolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "activeneedlecolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "showname": 0,
          "shownumber": 0
        }
      },
      {
        "box": {
          "id": "obj-63",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            695,
            302,
            103,
            22
          ],
          "text": "prepend a_mix"
        }
      },
      {
        "box": {
          "id": "obj-64",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1620,
            664,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-65",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            840,
            250,
            49,
            20
          ],
          "text": "OFF",
          "varname": "a_on",
          "parameter_enable": 1,
          "annotation": "Switch off to clear this pedal and bypass it. Wet zero preserves the tail. Choices: Off, On. Default On.",
          "annotation_name": "A On",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            57,
            137,
            49,
            20
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "A On",
              "parameter_enum": [
                "Off",
                "On"
              ],
              "parameter_info": "Switch off to clear this pedal and bypass it. Wet zero preserves the tail. Choices: Off, On. Default On.",
              "parameter_initial": [
                1
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "A On",
              "parameter_mmax": 1,
              "parameter_modmode": 0,
              "parameter_shortname": "A On",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "mode": 1,
          "texton": "ON",
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activebgoncolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activetextcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activetextoncolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-66",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            840,
            302,
            96,
            22
          ],
          "text": "prepend a_on"
        }
      },
      {
        "box": {
          "id": "obj-67",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1718,
            692,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-68",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "bang",
            ""
          ],
          "patching_rect": [
            330,
            1050,
            61,
            22
          ],
          "text": "Earlier",
          "texton": "Earlier",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "parameter_enable": 0,
          "mode": 0,
          "presentation": 1,
          "presentation_rect": [
            11,
            137,
            44,
            20
          ],
          "varname": "a_earlier",
          "annotation": "Move A one step earlier.",
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activebgoncolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activetextcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activetextoncolor": [
            0.113725,
            0.145098,
            0.14902,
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
            330,
            1080,
            131,
            22
          ],
          "text": "prepend move a -1"
        }
      },
      {
        "box": {
          "id": "obj-70",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "bang",
            ""
          ],
          "patching_rect": [
            330,
            1150,
            47,
            22
          ],
          "text": "Later",
          "texton": "Later",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "parameter_enable": 0,
          "mode": 0,
          "presentation": 1,
          "presentation_rect": [
            108,
            137,
            44,
            20
          ],
          "varname": "a_later",
          "annotation": "Move A one step later.",
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activebgoncolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activetextcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activetextoncolor": [
            0.113725,
            0.145098,
            0.14902,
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
            330,
            1180,
            124,
            22
          ],
          "text": "prepend move a 1"
        }
      },
      {
        "box": {
          "id": "obj-157",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2550,
            700,
            40,
            22
          ],
          "presentation_rect": [
            637,
            84,
            145,
            76
          ],
          "presentation": 1,
          "background": 1,
          "ignoreclick": 1,
          "rounded": 4,
          "mode": 0,
          "bgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "varname": "e_base"
        }
      },
      {
        "box": {
          "id": "obj-156",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2550,
            675,
            40,
            22
          ],
          "presentation_rect": [
            633,
            5,
            153,
            159
          ],
          "presentation": 1,
          "background": 1,
          "ignoreclick": 1,
          "rounded": 6,
          "mode": 0,
          "bgcolor": [
            0.937255,
            0.87451,
            0.745098,
            1.0
          ],
          "varname": "e_paint"
        }
      },
      {
        "box": {
          "id": "obj-74",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2640,
            225,
            40,
            22
          ],
          "text": "B",
          "presentation_rect": [
            170,
            9,
            16,
            19
          ],
          "presentation": 1,
          "varname": "b_letter",
          "fontname": "Ableton Sans Medium",
          "fontsize": 11.0,
          "fontface": 1,
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "textjustification": 0
        }
      },
      {
        "box": {
          "id": "obj-75",
          "maxclass": "newobj",
          "numinlets": 3,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            ""
          ],
          "patching_rect": [
            1700,
            910,
            110,
            22
          ],
          "text": "route tint ink"
        }
      },
      {
        "box": {
          "id": "obj-76",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1700,
            950,
            145,
            22
          ],
          "text": "prepend bgfillcolor"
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
            1700,
            980,
            131,
            22
          ],
          "text": "prepend textcolor"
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
            985,
            250,
            121,
            19
          ],
          "varname": "b_effect",
          "parameter_enable": 1,
          "annotation": "Change this processor and clear its tail. Control automation keeps the same letter and knob. Choices: Drive, Low pass, Chorus, Echo, Room, Pulse, Width, Compressor, Crush. Default Compressor.",
          "annotation_name": "B Effect",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            188,
            9,
            121,
            19
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "B Effect",
              "parameter_enum": [
                "Drive",
                "Low pass",
                "Chorus",
                "Echo",
                "Room",
                "Pulse",
                "Width",
                "Compressor",
                "Crush"
              ],
              "parameter_info": "Change this processor and clear its tail. Control automation keeps the same letter and knob. Choices: Drive, Low pass, Chorus, Echo, Room, Pulse, Width, Compressor, Crush. Default Compressor.",
              "parameter_initial": [
                7
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "B Effect",
              "parameter_mmax": 8,
              "parameter_modmode": 0,
              "parameter_shortname": "B Effect",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "hltcolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "tricolor": [
            0.988235,
            0.980392,
            0.952941,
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
            985,
            302,
            124,
            22
          ],
          "text": "prepend b_effect"
        }
      },
      {
        "box": {
          "id": "obj-80",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            2012,
            692,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-81",
          "maxclass": "v8ui",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            490,
            1010,
            40,
            22
          ],
          "filename": "ct-fx_stack-pedal-4d5b4bd4.js",
          "varname": "b_face",
          "presentation": 1,
          "presentation_rect": [
            166,
            29,
            145,
            54
          ],
          "border": 0,
          "ignoreclick": 1,
          "parameter_enable": 0,
          "embed": 0,
          "textfile": {
            "filename": "ct-fx_stack-pedal-4d5b4bd4.js",
            "flags": 0,
            "embed": 0,
            "autowatch": 1
          }
        }
      },
      {
        "box": {
          "id": "obj-82",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            "float"
          ],
          "patching_rect": [
            490,
            940,
            96,
            22
          ],
          "text": "snapshot~ 33"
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
            490,
            970,
            96,
            22
          ],
          "text": "prepend peak"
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
            1130,
            250,
            47,
            48
          ],
          "varname": "b_x",
          "parameter_enable": 1,
          "annotation": "In effect menu order, turn up Drive, Cutoff, Rate, Time, Decay, Period, Width, Threshold or Bits. Changing effect reuses this position. Range 0 to 1, default 0.45.",
          "annotation_name": "B Control 1",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            167,
            86,
            47,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "B Control 1",
              "parameter_info": "In effect menu order, turn up Drive, Cutoff, Rate, Time, Decay, Period, Width, Threshold or Bits. Changing effect reuses this position. Range 0 to 1, default 0.45.",
              "parameter_initial": [
                0.44999998807907104
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "B Control 1",
              "parameter_mmax": 1.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "B Ctrl 1",
              "parameter_type": 0,
              "parameter_unitstyle": 1
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activedialcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activefgdialcolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "activeneedlecolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "showname": 0,
          "shownumber": 0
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
            1130,
            302,
            89,
            22
          ],
          "text": "prepend b_x"
        }
      },
      {
        "box": {
          "id": "obj-86",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            2208,
            692,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-87",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            1275,
            250,
            47,
            48
          ],
          "varname": "b_y",
          "parameter_enable": 1,
          "annotation": "In effect menu order, turn up Tone, Resonance, Depth, Feedback, Damping, Depth, Balance, Ratio or Hold. Changing effect reuses this position. Range 0 to 1, default 0.35.",
          "annotation_name": "B Control 2",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            215,
            86,
            47,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "B Control 2",
              "parameter_info": "In effect menu order, turn up Tone, Resonance, Depth, Feedback, Damping, Depth, Balance, Ratio or Hold. Changing effect reuses this position. Range 0 to 1, default 0.35.",
              "parameter_initial": [
                0.3499999940395355
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "B Control 2",
              "parameter_mmax": 1.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "B Ctrl 2",
              "parameter_type": 0,
              "parameter_unitstyle": 1
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activedialcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activefgdialcolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "activeneedlecolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "showname": 0,
          "shownumber": 0
        }
      },
      {
        "box": {
          "id": "obj-88",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1275,
            302,
            89,
            22
          ],
          "text": "prepend b_y"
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
            2306,
            692,
            89,
            22
          ],
          "text": "prepend set"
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
            1420,
            250,
            47,
            48
          ],
          "varname": "b_mix",
          "parameter_enable": 1,
          "annotation": "Blend this pedal with its input. At zero, echoes continue running silently. Range 0 to 1, default 0.5.",
          "annotation_name": "Wet B",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            263,
            86,
            47,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Wet B",
              "parameter_info": "Blend this pedal with its input. At zero, echoes continue running silently. Range 0 to 1, default 0.5.",
              "parameter_initial": [
                0.5
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Wet B",
              "parameter_mmax": 1.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "Wet B",
              "parameter_type": 0,
              "parameter_unitstyle": 1
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activedialcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activefgdialcolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "activeneedlecolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "showname": 0,
          "shownumber": 0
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
            1420,
            302,
            103,
            22
          ],
          "text": "prepend b_mix"
        }
      },
      {
        "box": {
          "id": "obj-92",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1718,
            664,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-93",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            260,
            352,
            49,
            20
          ],
          "text": "OFF",
          "varname": "b_on",
          "parameter_enable": 1,
          "annotation": "Switch off to clear this pedal and bypass it. Wet zero preserves the tail. Choices: Off, On. Default On.",
          "annotation_name": "B On",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            214,
            137,
            49,
            20
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "B On",
              "parameter_enum": [
                "Off",
                "On"
              ],
              "parameter_info": "Switch off to clear this pedal and bypass it. Wet zero preserves the tail. Choices: Off, On. Default On.",
              "parameter_initial": [
                1
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "B On",
              "parameter_mmax": 1,
              "parameter_modmode": 0,
              "parameter_shortname": "B On",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "mode": 1,
          "texton": "ON",
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activebgoncolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activetextcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activetextoncolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-94",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            260,
            404,
            96,
            22
          ],
          "text": "prepend b_on"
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
            2110,
            692,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-96",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "bang",
            ""
          ],
          "patching_rect": [
            490,
            1050,
            61,
            22
          ],
          "text": "Earlier",
          "texton": "Earlier",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "parameter_enable": 0,
          "mode": 0,
          "presentation": 1,
          "presentation_rect": [
            168,
            137,
            44,
            20
          ],
          "varname": "b_earlier",
          "annotation": "Move B one step earlier.",
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activebgoncolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activetextcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activetextoncolor": [
            0.113725,
            0.145098,
            0.14902,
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
            490,
            1080,
            131,
            22
          ],
          "text": "prepend move b -1"
        }
      },
      {
        "box": {
          "id": "obj-98",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "bang",
            ""
          ],
          "patching_rect": [
            490,
            1150,
            47,
            22
          ],
          "text": "Later",
          "texton": "Later",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "parameter_enable": 0,
          "mode": 0,
          "presentation": 1,
          "presentation_rect": [
            265,
            137,
            44,
            20
          ],
          "varname": "b_later",
          "annotation": "Move B one step later.",
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activebgoncolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activetextcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activetextoncolor": [
            0.113725,
            0.145098,
            0.14902,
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
            490,
            1180,
            124,
            22
          ],
          "text": "prepend move b 1"
        }
      },
      {
        "box": {
          "id": "obj-129",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2550,
            0,
            40,
            22
          ],
          "presentation_rect": [
            480,
            84,
            145,
            76
          ],
          "presentation": 1,
          "background": 1,
          "ignoreclick": 1,
          "rounded": 4,
          "mode": 0,
          "bgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "varname": "d_base"
        }
      },
      {
        "box": {
          "id": "obj-128",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2550,
            775,
            40,
            22
          ],
          "presentation_rect": [
            476,
            5,
            153,
            159
          ],
          "presentation": 1,
          "background": 1,
          "ignoreclick": 1,
          "rounded": 6,
          "mode": 0,
          "bgcolor": [
            0.086275,
            0.372549,
            0.333333,
            1.0
          ],
          "varname": "d_paint"
        }
      },
      {
        "box": {
          "id": "obj-102",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2640,
            125,
            40,
            22
          ],
          "text": "C",
          "presentation_rect": [
            327,
            9,
            16,
            19
          ],
          "presentation": 1,
          "varname": "c_letter",
          "fontname": "Ableton Sans Medium",
          "fontsize": 11.0,
          "fontface": 1,
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "textjustification": 0
        }
      },
      {
        "box": {
          "id": "obj-103",
          "maxclass": "newobj",
          "numinlets": 3,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            ""
          ],
          "patching_rect": [
            1860,
            910,
            110,
            22
          ],
          "text": "route tint ink"
        }
      },
      {
        "box": {
          "id": "obj-104",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1860,
            950,
            145,
            22
          ],
          "text": "prepend bgfillcolor"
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
            1860,
            980,
            131,
            22
          ],
          "text": "prepend textcolor"
        }
      },
      {
        "box": {
          "id": "obj-106",
          "maxclass": "live.menu",
          "numinlets": 1,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            "float"
          ],
          "patching_rect": [
            405,
            352,
            121,
            19
          ],
          "varname": "c_effect",
          "parameter_enable": 1,
          "annotation": "Change this processor and clear its tail. Control automation keeps the same letter and knob. Choices: Drive, Low pass, Chorus, Echo, Room, Pulse, Width, Compressor, Crush. Default Chorus.",
          "annotation_name": "C Effect",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            345,
            9,
            121,
            19
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "C Effect",
              "parameter_enum": [
                "Drive",
                "Low pass",
                "Chorus",
                "Echo",
                "Room",
                "Pulse",
                "Width",
                "Compressor",
                "Crush"
              ],
              "parameter_info": "Change this processor and clear its tail. Control automation keeps the same letter and knob. Choices: Drive, Low pass, Chorus, Echo, Room, Pulse, Width, Compressor, Crush. Default Chorus.",
              "parameter_initial": [
                2
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "C Effect",
              "parameter_mmax": 8,
              "parameter_modmode": 0,
              "parameter_shortname": "C Effect",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "hltcolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "tricolor": [
            0.988235,
            0.980392,
            0.952941,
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
            405,
            404,
            124,
            22
          ],
          "text": "prepend c_effect"
        }
      },
      {
        "box": {
          "id": "obj-108",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            2404,
            692,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-109",
          "maxclass": "v8ui",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            650,
            1010,
            40,
            22
          ],
          "filename": "ct-fx_stack-pedal-4d5b4bd4.js",
          "varname": "c_face",
          "presentation": 1,
          "presentation_rect": [
            323,
            29,
            145,
            54
          ],
          "border": 0,
          "ignoreclick": 1,
          "parameter_enable": 0,
          "embed": 0,
          "textfile": {
            "filename": "ct-fx_stack-pedal-4d5b4bd4.js",
            "flags": 0,
            "embed": 0,
            "autowatch": 1
          }
        }
      },
      {
        "box": {
          "id": "obj-110",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            "float"
          ],
          "patching_rect": [
            650,
            940,
            96,
            22
          ],
          "text": "snapshot~ 33"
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
            650,
            970,
            96,
            22
          ],
          "text": "prepend peak"
        }
      },
      {
        "box": {
          "id": "obj-112",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            550,
            352,
            47,
            48
          ],
          "varname": "c_x",
          "parameter_enable": 1,
          "annotation": "In effect menu order, turn up Drive, Cutoff, Rate, Time, Decay, Period, Width, Threshold or Bits. Changing effect reuses this position. Range 0 to 1, default 0.32.",
          "annotation_name": "C Control 1",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            324,
            86,
            47,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "C Control 1",
              "parameter_info": "In effect menu order, turn up Drive, Cutoff, Rate, Time, Decay, Period, Width, Threshold or Bits. Changing effect reuses this position. Range 0 to 1, default 0.32.",
              "parameter_initial": [
                0.3199999928474426
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "C Control 1",
              "parameter_mmax": 1.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "C Ctrl 1",
              "parameter_type": 0,
              "parameter_unitstyle": 1
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activedialcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activefgdialcolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "activeneedlecolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "showname": 0,
          "shownumber": 0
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
            550,
            404,
            89,
            22
          ],
          "text": "prepend c_x"
        }
      },
      {
        "box": {
          "id": "obj-114",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1718,
            720,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-115",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            695,
            352,
            47,
            48
          ],
          "varname": "c_y",
          "parameter_enable": 1,
          "annotation": "In effect menu order, turn up Tone, Resonance, Depth, Feedback, Damping, Depth, Balance, Ratio or Hold. Changing effect reuses this position. Range 0 to 1, default 0.5.",
          "annotation_name": "C Control 2",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            372,
            86,
            47,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "C Control 2",
              "parameter_info": "In effect menu order, turn up Tone, Resonance, Depth, Feedback, Damping, Depth, Balance, Ratio or Hold. Changing effect reuses this position. Range 0 to 1, default 0.5.",
              "parameter_initial": [
                0.5
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "C Control 2",
              "parameter_mmax": 1.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "C Ctrl 2",
              "parameter_type": 0,
              "parameter_unitstyle": 1
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activedialcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activefgdialcolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "activeneedlecolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "showname": 0,
          "shownumber": 0
        }
      },
      {
        "box": {
          "id": "obj-116",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            695,
            404,
            89,
            22
          ],
          "text": "prepend c_y"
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
            1816,
            720,
            89,
            22
          ],
          "text": "prepend set"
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
            840,
            352,
            47,
            48
          ],
          "varname": "c_mix",
          "parameter_enable": 1,
          "annotation": "Blend this pedal with its input. At zero, echoes continue running silently. Range 0 to 1, default 0.23.",
          "annotation_name": "Wet C",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            420,
            86,
            47,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Wet C",
              "parameter_info": "Blend this pedal with its input. At zero, echoes continue running silently. Range 0 to 1, default 0.23.",
              "parameter_initial": [
                0.23000000417232513
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Wet C",
              "parameter_mmax": 1.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "Wet C",
              "parameter_type": 0,
              "parameter_unitstyle": 1
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activedialcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activefgdialcolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "activeneedlecolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "showname": 0,
          "shownumber": 0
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
            840,
            404,
            103,
            22
          ],
          "text": "prepend c_mix"
        }
      },
      {
        "box": {
          "id": "obj-120",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1816,
            664,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-121",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            985,
            352,
            49,
            20
          ],
          "text": "OFF",
          "varname": "c_on",
          "parameter_enable": 1,
          "annotation": "Switch off to clear this pedal and bypass it. Wet zero preserves the tail. Choices: Off, On. Default On.",
          "annotation_name": "C On",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            371,
            137,
            49,
            20
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "C On",
              "parameter_enum": [
                "Off",
                "On"
              ],
              "parameter_info": "Switch off to clear this pedal and bypass it. Wet zero preserves the tail. Choices: Off, On. Default On.",
              "parameter_initial": [
                1
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "C On",
              "parameter_mmax": 1,
              "parameter_modmode": 0,
              "parameter_shortname": "C On",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "mode": 1,
          "texton": "ON",
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activebgoncolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activetextcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activetextoncolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-122",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            985,
            404,
            96,
            22
          ],
          "text": "prepend c_on"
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
            1620,
            720,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-124",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "bang",
            ""
          ],
          "patching_rect": [
            650,
            1050,
            61,
            22
          ],
          "text": "Earlier",
          "texton": "Earlier",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "parameter_enable": 0,
          "mode": 0,
          "presentation": 1,
          "presentation_rect": [
            325,
            137,
            44,
            20
          ],
          "varname": "c_earlier",
          "annotation": "Move C one step earlier.",
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activebgoncolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activetextcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activetextoncolor": [
            0.113725,
            0.145098,
            0.14902,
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
            650,
            1080,
            131,
            22
          ],
          "text": "prepend move c -1"
        }
      },
      {
        "box": {
          "id": "obj-126",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "bang",
            ""
          ],
          "patching_rect": [
            650,
            1150,
            47,
            22
          ],
          "text": "Later",
          "texton": "Later",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "parameter_enable": 0,
          "mode": 0,
          "presentation": 1,
          "presentation_rect": [
            422,
            137,
            44,
            20
          ],
          "varname": "c_later",
          "annotation": "Move C one step later.",
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activebgoncolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activetextcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activetextoncolor": [
            0.113725,
            0.145098,
            0.14902,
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
            650,
            1180,
            124,
            22
          ],
          "text": "prepend move c 1"
        }
      },
      {
        "box": {
          "id": "obj-101",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2550,
            100,
            40,
            22
          ],
          "presentation_rect": [
            323,
            84,
            145,
            76
          ],
          "presentation": 1,
          "background": 1,
          "ignoreclick": 1,
          "rounded": 4,
          "mode": 0,
          "bgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "varname": "c_base"
        }
      },
      {
        "box": {
          "id": "obj-100",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2550,
            75,
            40,
            22
          ],
          "presentation_rect": [
            319,
            5,
            153,
            159
          ],
          "presentation": 1,
          "background": 1,
          "ignoreclick": 1,
          "rounded": 6,
          "mode": 0,
          "bgcolor": [
            0.156863,
            0.384314,
            0.572549,
            1.0
          ],
          "varname": "c_paint"
        }
      },
      {
        "box": {
          "id": "obj-130",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2640,
            25,
            40,
            22
          ],
          "text": "D",
          "presentation_rect": [
            484,
            9,
            16,
            19
          ],
          "presentation": 1,
          "varname": "d_letter",
          "fontname": "Ableton Sans Medium",
          "fontsize": 11.0,
          "fontface": 1,
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "textjustification": 0
        }
      },
      {
        "box": {
          "id": "obj-131",
          "maxclass": "newobj",
          "numinlets": 3,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            ""
          ],
          "patching_rect": [
            2020,
            910,
            110,
            22
          ],
          "text": "route tint ink"
        }
      },
      {
        "box": {
          "id": "obj-132",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            2020,
            950,
            145,
            22
          ],
          "text": "prepend bgfillcolor"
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
            2020,
            980,
            131,
            22
          ],
          "text": "prepend textcolor"
        }
      },
      {
        "box": {
          "id": "obj-134",
          "maxclass": "live.menu",
          "numinlets": 1,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            "float"
          ],
          "patching_rect": [
            1130,
            352,
            121,
            19
          ],
          "varname": "d_effect",
          "parameter_enable": 1,
          "annotation": "Change this processor and clear its tail. Control automation keeps the same letter and knob. Choices: Drive, Low pass, Chorus, Echo, Room, Pulse, Width, Compressor, Crush. Default Echo.",
          "annotation_name": "D Effect",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            502,
            9,
            121,
            19
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "D Effect",
              "parameter_enum": [
                "Drive",
                "Low pass",
                "Chorus",
                "Echo",
                "Room",
                "Pulse",
                "Width",
                "Compressor",
                "Crush"
              ],
              "parameter_info": "Change this processor and clear its tail. Control automation keeps the same letter and knob. Choices: Drive, Low pass, Chorus, Echo, Room, Pulse, Width, Compressor, Crush. Default Echo.",
              "parameter_initial": [
                3
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "D Effect",
              "parameter_mmax": 8,
              "parameter_modmode": 0,
              "parameter_shortname": "D Effect",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "hltcolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "tricolor": [
            0.988235,
            0.980392,
            0.952941,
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
            1130,
            404,
            124,
            22
          ],
          "text": "prepend d_effect"
        }
      },
      {
        "box": {
          "id": "obj-136",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1914,
            720,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-137",
          "maxclass": "v8ui",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            810,
            1010,
            40,
            22
          ],
          "filename": "ct-fx_stack-pedal-4d5b4bd4.js",
          "varname": "d_face",
          "presentation": 1,
          "presentation_rect": [
            480,
            29,
            145,
            54
          ],
          "border": 0,
          "ignoreclick": 1,
          "parameter_enable": 0,
          "embed": 0,
          "textfile": {
            "filename": "ct-fx_stack-pedal-4d5b4bd4.js",
            "flags": 0,
            "embed": 0,
            "autowatch": 1
          }
        }
      },
      {
        "box": {
          "id": "obj-138",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            "float"
          ],
          "patching_rect": [
            810,
            940,
            96,
            22
          ],
          "text": "snapshot~ 33"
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
            810,
            970,
            96,
            22
          ],
          "text": "prepend peak"
        }
      },
      {
        "box": {
          "id": "obj-140",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            1275,
            352,
            47,
            48
          ],
          "varname": "d_x",
          "parameter_enable": 1,
          "annotation": "In effect menu order, turn up Drive, Cutoff, Rate, Time, Decay, Period, Width, Threshold or Bits. Changing effect reuses this position. Range 0 to 1, default 0.4.",
          "annotation_name": "D Control 1",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            481,
            86,
            47,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "D Control 1",
              "parameter_info": "In effect menu order, turn up Drive, Cutoff, Rate, Time, Decay, Period, Width, Threshold or Bits. Changing effect reuses this position. Range 0 to 1, default 0.4.",
              "parameter_initial": [
                0.4000000059604645
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "D Control 1",
              "parameter_mmax": 1.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "D Ctrl 1",
              "parameter_type": 0,
              "parameter_unitstyle": 1
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activedialcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activefgdialcolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "activeneedlecolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "showname": 0,
          "shownumber": 0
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
            1275,
            404,
            89,
            22
          ],
          "text": "prepend d_x"
        }
      },
      {
        "box": {
          "id": "obj-142",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            2110,
            720,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-143",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            1420,
            352,
            47,
            48
          ],
          "varname": "d_y",
          "parameter_enable": 1,
          "annotation": "In effect menu order, turn up Tone, Resonance, Depth, Feedback, Damping, Depth, Balance, Ratio or Hold. Changing effect reuses this position. Range 0 to 1, default 0.41.",
          "annotation_name": "D Control 2",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            529,
            86,
            47,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "D Control 2",
              "parameter_info": "In effect menu order, turn up Tone, Resonance, Depth, Feedback, Damping, Depth, Balance, Ratio or Hold. Changing effect reuses this position. Range 0 to 1, default 0.41.",
              "parameter_initial": [
                0.4099999964237213
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "D Control 2",
              "parameter_mmax": 1.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "D Ctrl 2",
              "parameter_type": 0,
              "parameter_unitstyle": 1
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activedialcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activefgdialcolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "activeneedlecolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "showname": 0,
          "shownumber": 0
        }
      },
      {
        "box": {
          "id": "obj-144",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1420,
            404,
            89,
            22
          ],
          "text": "prepend d_y"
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
            2208,
            720,
            89,
            22
          ],
          "text": "prepend set"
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
            260,
            454,
            47,
            48
          ],
          "varname": "d_mix",
          "parameter_enable": 1,
          "annotation": "Blend this pedal with its input. At zero, echoes continue running silently. Range 0 to 1, default 0.19.",
          "annotation_name": "Wet D",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            577,
            86,
            47,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Wet D",
              "parameter_info": "Blend this pedal with its input. At zero, echoes continue running silently. Range 0 to 1, default 0.19.",
              "parameter_initial": [
                0.1899999976158142
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Wet D",
              "parameter_mmax": 1.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "Wet D",
              "parameter_type": 0,
              "parameter_unitstyle": 1
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activedialcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activefgdialcolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "activeneedlecolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "showname": 0,
          "shownumber": 0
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
            260,
            506,
            103,
            22
          ],
          "text": "prepend d_mix"
        }
      },
      {
        "box": {
          "id": "obj-148",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1914,
            664,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-149",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            405,
            454,
            49,
            20
          ],
          "text": "OFF",
          "varname": "d_on",
          "parameter_enable": 1,
          "annotation": "Switch off to clear this pedal and bypass it. Wet zero preserves the tail. Choices: Off, On. Default On.",
          "annotation_name": "D On",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            528,
            137,
            49,
            20
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "D On",
              "parameter_enum": [
                "Off",
                "On"
              ],
              "parameter_info": "Switch off to clear this pedal and bypass it. Wet zero preserves the tail. Choices: Off, On. Default On.",
              "parameter_initial": [
                1
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "D On",
              "parameter_mmax": 1,
              "parameter_modmode": 0,
              "parameter_shortname": "D On",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "mode": 1,
          "texton": "ON",
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activebgoncolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activetextcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activetextoncolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-150",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            405,
            506,
            96,
            22
          ],
          "text": "prepend d_on"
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
            2012,
            720,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-152",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "bang",
            ""
          ],
          "patching_rect": [
            810,
            1050,
            61,
            22
          ],
          "text": "Earlier",
          "texton": "Earlier",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "parameter_enable": 0,
          "mode": 0,
          "presentation": 1,
          "presentation_rect": [
            482,
            137,
            44,
            20
          ],
          "varname": "d_earlier",
          "annotation": "Move D one step earlier.",
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activebgoncolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activetextcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activetextoncolor": [
            0.113725,
            0.145098,
            0.14902,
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
            810,
            1080,
            131,
            22
          ],
          "text": "prepend move d -1"
        }
      },
      {
        "box": {
          "id": "obj-154",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "bang",
            ""
          ],
          "patching_rect": [
            810,
            1150,
            47,
            22
          ],
          "text": "Later",
          "texton": "Later",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "parameter_enable": 0,
          "mode": 0,
          "presentation": 1,
          "presentation_rect": [
            579,
            137,
            44,
            20
          ],
          "varname": "d_later",
          "annotation": "Move D one step later.",
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activebgoncolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activetextcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activetextoncolor": [
            0.113725,
            0.145098,
            0.14902,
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
            810,
            1180,
            124,
            22
          ],
          "text": "prepend move d 1"
        }
      },
      {
        "box": {
          "id": "obj-73",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2550,
            200,
            40,
            22
          ],
          "presentation_rect": [
            166,
            84,
            145,
            76
          ],
          "presentation": 1,
          "background": 1,
          "ignoreclick": 1,
          "rounded": 4,
          "mode": 0,
          "bgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "varname": "b_base"
        }
      },
      {
        "box": {
          "id": "obj-72",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2550,
            175,
            40,
            22
          ],
          "presentation_rect": [
            162,
            5,
            153,
            159
          ],
          "presentation": 1,
          "background": 1,
          "ignoreclick": 1,
          "rounded": 6,
          "mode": 0,
          "bgcolor": [
            0.258824,
            0.298039,
            0.329412,
            1.0
          ],
          "varname": "b_paint"
        }
      },
      {
        "box": {
          "id": "obj-158",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2640,
            725,
            40,
            22
          ],
          "text": "E",
          "presentation_rect": [
            641,
            9,
            16,
            19
          ],
          "presentation": 1,
          "varname": "e_letter",
          "fontname": "Ableton Sans Medium",
          "fontsize": 11.0,
          "fontface": 1,
          "textcolor": [
            0.062745,
            0.090196,
            0.098039,
            1.0
          ],
          "textjustification": 0
        }
      },
      {
        "box": {
          "id": "obj-159",
          "maxclass": "newobj",
          "numinlets": 3,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            ""
          ],
          "patching_rect": [
            2180,
            910,
            110,
            22
          ],
          "text": "route tint ink"
        }
      },
      {
        "box": {
          "id": "obj-160",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            2180,
            950,
            145,
            22
          ],
          "text": "prepend bgfillcolor"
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
            2180,
            980,
            131,
            22
          ],
          "text": "prepend textcolor"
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
            550,
            454,
            121,
            19
          ],
          "varname": "e_effect",
          "parameter_enable": 1,
          "annotation": "Change this processor and clear its tail. Control automation keeps the same letter and knob. Choices: Drive, Low pass, Chorus, Echo, Room, Pulse, Width, Compressor, Crush. Default Room.",
          "annotation_name": "E Effect",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            659,
            9,
            121,
            19
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "E Effect",
              "parameter_enum": [
                "Drive",
                "Low pass",
                "Chorus",
                "Echo",
                "Room",
                "Pulse",
                "Width",
                "Compressor",
                "Crush"
              ],
              "parameter_info": "Change this processor and clear its tail. Control automation keeps the same letter and knob. Choices: Drive, Low pass, Chorus, Echo, Room, Pulse, Width, Compressor, Crush. Default Room.",
              "parameter_initial": [
                4
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "E Effect",
              "parameter_mmax": 8,
              "parameter_modmode": 0,
              "parameter_shortname": "E Effect",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "hltcolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "tricolor": [
            0.988235,
            0.980392,
            0.952941,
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
            550,
            506,
            124,
            22
          ],
          "text": "prepend e_effect"
        }
      },
      {
        "box": {
          "id": "obj-164",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            2306,
            720,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-165",
          "maxclass": "v8ui",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            970,
            1010,
            40,
            22
          ],
          "filename": "ct-fx_stack-pedal-4d5b4bd4.js",
          "varname": "e_face",
          "presentation": 1,
          "presentation_rect": [
            637,
            29,
            145,
            54
          ],
          "border": 0,
          "ignoreclick": 1,
          "parameter_enable": 0,
          "embed": 0,
          "textfile": {
            "filename": "ct-fx_stack-pedal-4d5b4bd4.js",
            "flags": 0,
            "embed": 0,
            "autowatch": 1
          }
        }
      },
      {
        "box": {
          "id": "obj-166",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            "float"
          ],
          "patching_rect": [
            970,
            940,
            96,
            22
          ],
          "text": "snapshot~ 33"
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
            970,
            970,
            96,
            22
          ],
          "text": "prepend peak"
        }
      },
      {
        "box": {
          "id": "obj-168",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            695,
            454,
            47,
            48
          ],
          "varname": "e_x",
          "parameter_enable": 1,
          "annotation": "In effect menu order, turn up Drive, Cutoff, Rate, Time, Decay, Period, Width, Threshold or Bits. Changing effect reuses this position. Range 0 to 1, default 0.45.",
          "annotation_name": "E Control 1",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            638,
            86,
            47,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "E Control 1",
              "parameter_info": "In effect menu order, turn up Drive, Cutoff, Rate, Time, Decay, Period, Width, Threshold or Bits. Changing effect reuses this position. Range 0 to 1, default 0.45.",
              "parameter_initial": [
                0.44999998807907104
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "E Control 1",
              "parameter_mmax": 1.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "E Ctrl 1",
              "parameter_type": 0,
              "parameter_unitstyle": 1
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activedialcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activefgdialcolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "activeneedlecolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "showname": 0,
          "shownumber": 0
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
            695,
            506,
            89,
            22
          ],
          "text": "prepend e_x"
        }
      },
      {
        "box": {
          "id": "obj-170",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1620,
            748,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-171",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            840,
            454,
            47,
            48
          ],
          "varname": "e_y",
          "parameter_enable": 1,
          "annotation": "In effect menu order, turn up Tone, Resonance, Depth, Feedback, Damping, Depth, Balance, Ratio or Hold. Changing effect reuses this position. Range 0 to 1, default 0.6.",
          "annotation_name": "E Control 2",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            686,
            86,
            47,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "E Control 2",
              "parameter_info": "In effect menu order, turn up Tone, Resonance, Depth, Feedback, Damping, Depth, Balance, Ratio or Hold. Changing effect reuses this position. Range 0 to 1, default 0.6.",
              "parameter_initial": [
                0.6000000238418579
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "E Control 2",
              "parameter_mmax": 1.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "E Ctrl 2",
              "parameter_type": 0,
              "parameter_unitstyle": 1
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activedialcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activefgdialcolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "activeneedlecolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "showname": 0,
          "shownumber": 0
        }
      },
      {
        "box": {
          "id": "obj-172",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            840,
            506,
            89,
            22
          ],
          "text": "prepend e_y"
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
            1718,
            748,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-174",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            985,
            454,
            47,
            48
          ],
          "varname": "e_mix",
          "parameter_enable": 1,
          "annotation": "Blend this pedal with its input. At zero, echoes continue running silently. Range 0 to 1, default 0.16.",
          "annotation_name": "Wet E",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            734,
            86,
            47,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Wet E",
              "parameter_info": "Blend this pedal with its input. At zero, echoes continue running silently. Range 0 to 1, default 0.16.",
              "parameter_initial": [
                0.1599999964237213
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Wet E",
              "parameter_mmax": 1.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "Wet E",
              "parameter_type": 0,
              "parameter_unitstyle": 1
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activedialcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activefgdialcolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "activeneedlecolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "showname": 0,
          "shownumber": 0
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
            985,
            506,
            103,
            22
          ],
          "text": "prepend e_mix"
        }
      },
      {
        "box": {
          "id": "obj-176",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            2012,
            664,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-177",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            1130,
            454,
            49,
            20
          ],
          "text": "OFF",
          "varname": "e_on",
          "parameter_enable": 1,
          "annotation": "Switch off to clear this pedal and bypass it. Wet zero preserves the tail. Choices: Off, On. Default On.",
          "annotation_name": "E On",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            685,
            137,
            49,
            20
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "E On",
              "parameter_enum": [
                "Off",
                "On"
              ],
              "parameter_info": "Switch off to clear this pedal and bypass it. Wet zero preserves the tail. Choices: Off, On. Default On.",
              "parameter_initial": [
                1
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "E On",
              "parameter_mmax": 1,
              "parameter_modmode": 0,
              "parameter_shortname": "E On",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "mode": 1,
          "texton": "ON",
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activebgoncolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activetextcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activetextoncolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-178",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1130,
            506,
            96,
            22
          ],
          "text": "prepend e_on"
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
            2404,
            720,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-180",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "bang",
            ""
          ],
          "patching_rect": [
            970,
            1050,
            61,
            22
          ],
          "text": "Earlier",
          "texton": "Earlier",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "parameter_enable": 0,
          "mode": 0,
          "presentation": 1,
          "presentation_rect": [
            639,
            137,
            44,
            20
          ],
          "varname": "e_earlier",
          "annotation": "Move E one step earlier.",
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activebgoncolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activetextcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activetextoncolor": [
            0.113725,
            0.145098,
            0.14902,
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
            970,
            1080,
            131,
            22
          ],
          "text": "prepend move e -1"
        }
      },
      {
        "box": {
          "id": "obj-182",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "bang",
            ""
          ],
          "patching_rect": [
            970,
            1150,
            47,
            22
          ],
          "text": "Later",
          "texton": "Later",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "parameter_enable": 0,
          "mode": 0,
          "presentation": 1,
          "presentation_rect": [
            736,
            137,
            44,
            20
          ],
          "varname": "e_later",
          "annotation": "Move E one step later.",
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activebgoncolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activetextcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activetextoncolor": [
            0.113725,
            0.145098,
            0.14902,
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
            970,
            1180,
            124,
            22
          ],
          "text": "prepend move e 1"
        }
      },
      {
        "box": {
          "id": "obj-45",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2550,
            300,
            40,
            22
          ],
          "presentation_rect": [
            9,
            84,
            145,
            76
          ],
          "presentation": 1,
          "background": 1,
          "ignoreclick": 1,
          "rounded": 4,
          "mode": 0,
          "bgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "varname": "a_base"
        }
      },
      {
        "box": {
          "id": "obj-44",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2550,
            275,
            40,
            22
          ],
          "presentation_rect": [
            5,
            5,
            153,
            159
          ],
          "presentation": 1,
          "background": 1,
          "ignoreclick": 1,
          "rounded": 6,
          "mode": 0,
          "bgcolor": [
            1.0,
            0.592157,
            0.247059,
            1.0
          ],
          "varname": "a_paint"
        }
      },
      {
        "box": {
          "id": "obj-186",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2640,
            625,
            40,
            22
          ],
          "text": "F",
          "presentation_rect": [
            798,
            9,
            16,
            19
          ],
          "presentation": 1,
          "varname": "f_letter",
          "fontname": "Ableton Sans Medium",
          "fontsize": 11.0,
          "fontface": 1,
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "textjustification": 0
        }
      },
      {
        "box": {
          "id": "obj-187",
          "maxclass": "newobj",
          "numinlets": 3,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            ""
          ],
          "patching_rect": [
            2340,
            910,
            110,
            22
          ],
          "text": "route tint ink"
        }
      },
      {
        "box": {
          "id": "obj-188",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            2340,
            950,
            145,
            22
          ],
          "text": "prepend bgfillcolor"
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
            2340,
            980,
            131,
            22
          ],
          "text": "prepend textcolor"
        }
      },
      {
        "box": {
          "id": "obj-190",
          "maxclass": "live.menu",
          "numinlets": 1,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            "float"
          ],
          "patching_rect": [
            1275,
            454,
            121,
            19
          ],
          "varname": "f_effect",
          "parameter_enable": 1,
          "annotation": "Change this processor and clear its tail. Control automation keeps the same letter and knob. Choices: Drive, Low pass, Chorus, Echo, Room, Pulse, Width, Compressor, Crush. Default Width.",
          "annotation_name": "F Effect",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            816,
            9,
            121,
            19
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "F Effect",
              "parameter_enum": [
                "Drive",
                "Low pass",
                "Chorus",
                "Echo",
                "Room",
                "Pulse",
                "Width",
                "Compressor",
                "Crush"
              ],
              "parameter_info": "Change this processor and clear its tail. Control automation keeps the same letter and knob. Choices: Drive, Low pass, Chorus, Echo, Room, Pulse, Width, Compressor, Crush. Default Width.",
              "parameter_initial": [
                6
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "F Effect",
              "parameter_mmax": 8,
              "parameter_modmode": 0,
              "parameter_shortname": "F Effect",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "hltcolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "tricolor": [
            0.988235,
            0.980392,
            0.952941,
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
            1275,
            506,
            124,
            22
          ],
          "text": "prepend f_effect"
        }
      },
      {
        "box": {
          "id": "obj-192",
          "maxclass": "newobj",
          "numinlets": 1,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1816,
            748,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-193",
          "maxclass": "v8ui",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1130,
            1010,
            40,
            22
          ],
          "filename": "ct-fx_stack-pedal-4d5b4bd4.js",
          "varname": "f_face",
          "presentation": 1,
          "presentation_rect": [
            794,
            29,
            145,
            54
          ],
          "border": 0,
          "ignoreclick": 1,
          "parameter_enable": 0,
          "embed": 0,
          "textfile": {
            "filename": "ct-fx_stack-pedal-4d5b4bd4.js",
            "flags": 0,
            "embed": 0,
            "autowatch": 1
          }
        }
      },
      {
        "box": {
          "id": "obj-194",
          "maxclass": "newobj",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            "float"
          ],
          "patching_rect": [
            1130,
            940,
            96,
            22
          ],
          "text": "snapshot~ 33"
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
            1130,
            970,
            96,
            22
          ],
          "text": "prepend peak"
        }
      },
      {
        "box": {
          "id": "obj-196",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            1420,
            454,
            47,
            48
          ],
          "varname": "f_x",
          "parameter_enable": 1,
          "annotation": "In effect menu order, turn up Drive, Cutoff, Rate, Time, Decay, Period, Width, Threshold or Bits. Changing effect reuses this position. Range 0 to 1, default 0.6.",
          "annotation_name": "F Control 1",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            795,
            86,
            47,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "F Control 1",
              "parameter_info": "In effect menu order, turn up Drive, Cutoff, Rate, Time, Decay, Period, Width, Threshold or Bits. Changing effect reuses this position. Range 0 to 1, default 0.6.",
              "parameter_initial": [
                0.6000000238418579
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "F Control 1",
              "parameter_mmax": 1.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "F Ctrl 1",
              "parameter_type": 0,
              "parameter_unitstyle": 1
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activedialcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activefgdialcolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "activeneedlecolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "showname": 0,
          "shownumber": 0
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
            1420,
            506,
            89,
            22
          ],
          "text": "prepend f_x"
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
            2012,
            748,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-199",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            260,
            556,
            47,
            48
          ],
          "varname": "f_y",
          "parameter_enable": 1,
          "annotation": "In effect menu order, turn up Tone, Resonance, Depth, Feedback, Damping, Depth, Balance, Ratio or Hold. Changing effect reuses this position. Range 0 to 1, default 0.5.",
          "annotation_name": "F Control 2",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            843,
            86,
            47,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "F Control 2",
              "parameter_info": "In effect menu order, turn up Tone, Resonance, Depth, Feedback, Damping, Depth, Balance, Ratio or Hold. Changing effect reuses this position. Range 0 to 1, default 0.5.",
              "parameter_initial": [
                0.5
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "F Control 2",
              "parameter_mmax": 1.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "F Ctrl 2",
              "parameter_type": 0,
              "parameter_unitstyle": 1
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activedialcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activefgdialcolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "activeneedlecolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "showname": 0,
          "shownumber": 0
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
            260,
            608,
            89,
            22
          ],
          "text": "prepend f_y"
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
            2110,
            748,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-202",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            405,
            556,
            47,
            48
          ],
          "varname": "f_mix",
          "parameter_enable": 1,
          "annotation": "Blend this pedal with its input. At zero, echoes continue running silently. Range 0 to 1, default 0.48.",
          "annotation_name": "Wet F",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            891,
            86,
            47,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Wet F",
              "parameter_info": "Blend this pedal with its input. At zero, echoes continue running silently. Range 0 to 1, default 0.48.",
              "parameter_initial": [
                0.47999998927116394
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Wet F",
              "parameter_mmax": 1.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "Wet F",
              "parameter_type": 0,
              "parameter_unitstyle": 1
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activedialcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activefgdialcolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "activeneedlecolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "showname": 0,
          "shownumber": 0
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
            405,
            608,
            103,
            22
          ],
          "text": "prepend f_mix"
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
            2110,
            664,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-205",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            550,
            556,
            49,
            20
          ],
          "text": "OFF",
          "varname": "f_on",
          "parameter_enable": 1,
          "annotation": "Switch off to clear this pedal and bypass it. Wet zero preserves the tail. Choices: Off, On. Default On.",
          "annotation_name": "F On",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            842,
            137,
            49,
            20
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "F On",
              "parameter_enum": [
                "Off",
                "On"
              ],
              "parameter_info": "Switch off to clear this pedal and bypass it. Wet zero preserves the tail. Choices: Off, On. Default On.",
              "parameter_initial": [
                1
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "F On",
              "parameter_mmax": 1,
              "parameter_modmode": 0,
              "parameter_shortname": "F On",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "mode": 1,
          "texton": "ON",
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activebgoncolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activetextcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activetextoncolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ]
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
            550,
            608,
            96,
            22
          ],
          "text": "prepend f_on"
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
            1914,
            748,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-208",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "bang",
            ""
          ],
          "patching_rect": [
            1130,
            1050,
            61,
            22
          ],
          "text": "Earlier",
          "texton": "Earlier",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "parameter_enable": 0,
          "mode": 0,
          "presentation": 1,
          "presentation_rect": [
            796,
            137,
            44,
            20
          ],
          "varname": "f_earlier",
          "annotation": "Move F one step earlier.",
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activebgoncolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activetextcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activetextoncolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ]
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
            1130,
            1080,
            131,
            22
          ],
          "text": "prepend move f -1"
        }
      },
      {
        "box": {
          "id": "obj-210",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "bang",
            ""
          ],
          "patching_rect": [
            1130,
            1150,
            47,
            22
          ],
          "text": "Later",
          "texton": "Later",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "parameter_enable": 0,
          "mode": 0,
          "presentation": 1,
          "presentation_rect": [
            893,
            137,
            44,
            20
          ],
          "varname": "f_later",
          "annotation": "Move F one step later.",
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activebgoncolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activetextcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activetextoncolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ]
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
            1130,
            1180,
            124,
            22
          ],
          "text": "prepend move f 1"
        }
      },
      {
        "box": {
          "id": "obj-43",
          "maxclass": "panel",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2550,
            250,
            40,
            22
          ],
          "presentation_rect": [
            0,
            0,
            1137,
            169
          ],
          "presentation": 1,
          "background": 1,
          "ignoreclick": 1,
          "rounded": 4,
          "mode": 0,
          "bgcolor": [
            0.062745,
            0.082353,
            0.098039,
            1.0
          ],
          "varname": "frame"
        }
      },
      {
        "box": {
          "id": "obj-213",
          "maxclass": "v8ui",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            1290,
            1010,
            40,
            22
          ],
          "filename": "ct-fx_stack-path-8728313c.js",
          "varname": "path",
          "presentation": 1,
          "presentation_rect": [
            953,
            9,
            173,
            20
          ],
          "border": 0,
          "ignoreclick": 1,
          "parameter_enable": 0,
          "embed": 0,
          "textfile": {
            "filename": "ct-fx_stack-path-8728313c.js",
            "flags": 0,
            "embed": 0,
            "autowatch": 1
          }
        }
      },
      {
        "box": {
          "id": "obj-214",
          "maxclass": "live.menu",
          "numinlets": 1,
          "numoutlets": 3,
          "outlettype": [
            "",
            "",
            "float"
          ],
          "patching_rect": [
            695,
            556,
            173,
            18
          ],
          "varname": "factory",
          "parameter_enable": 1,
          "annotation": "Apply a starting sound. The clock stays as it is. Choosing a sound replaces all six pedal settings. Choices: Load a preset, Studio path, Blank canvas, Two clocks, Night radio, Breathing room, Soft edges, Pad play. Default Load a preset.",
          "annotation_name": "Factory",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            953,
            31,
            173,
            18
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Factory",
              "parameter_enum": [
                "Load a preset",
                "Studio path",
                "Blank canvas",
                "Two clocks",
                "Night radio",
                "Breathing room",
                "Soft edges",
                "Pad play"
              ],
              "parameter_info": "Apply a starting sound. The clock stays as it is. Choosing a sound replaces all six pedal settings. Choices: Load a preset, Studio path, Blank canvas, Two clocks, Night radio, Breathing room, Soft edges, Pad play. Default Load a preset.",
              "parameter_initial": [
                0
              ],
              "parameter_initial_enable": 1,
              "parameter_invisible": 2,
              "parameter_linknames": 0,
              "parameter_longname": "Factory",
              "parameter_mmax": 7,
              "parameter_modmode": 0,
              "parameter_shortname": "Preset",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "hltcolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "tricolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ]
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
            695,
            608,
            110,
            22
          ],
          "text": "prepend recall"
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
            2208,
            748,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-217",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            840,
            556,
            59,
            48
          ],
          "varname": "stack_mix",
          "parameter_enable": 1,
          "annotation": "Blend all six pedals with the untouched signal. At zero, hear the original signal. Range 0 to 1, default 1.",
          "annotation_name": "Stack mix",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            953,
            51,
            59,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Stack mix",
              "parameter_info": "Blend all six pedals with the untouched signal. At zero, hear the original signal. Range 0 to 1, default 1.",
              "parameter_initial": [
                1.0
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Stack mix",
              "parameter_mmax": 1.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 3,
              "parameter_shortname": "Stack mix",
              "parameter_type": 0,
              "parameter_unitstyle": 1
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activedialcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activefgdialcolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "activeneedlecolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ]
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
            840,
            608,
            131,
            22
          ],
          "text": "prepend stack_mix"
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
            2208,
            664,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-220",
          "maxclass": "live.dial",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            985,
            556,
            56,
            48
          ],
          "varname": "output",
          "parameter_enable": 1,
          "annotation": "Trim both channels after the blend. Peaks can exceed full scale. Range -36 to 6 dB, default 0 dB.",
          "annotation_name": "Output",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            1015,
            51,
            56,
            48
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Output",
              "parameter_info": "Trim both channels after the blend. Peaks can exceed full scale. Range -36 to 6 dB, default 0 dB.",
              "parameter_initial": [
                0.0
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Output dB",
              "parameter_mmax": 6.0,
              "parameter_mmin": -36.0,
              "parameter_modmode": 3,
              "parameter_shortname": "Output",
              "parameter_type": 0,
              "parameter_unitstyle": 4
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activedialcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activefgdialcolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "activeneedlecolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ]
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
            985,
            608,
            110,
            22
          ],
          "text": "prepend output"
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
            2306,
            664,
            89,
            22
          ],
          "text": "prepend set"
        }
      },
      {
        "box": {
          "id": "obj-223",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            ""
          ],
          "patching_rect": [
            1130,
            556,
            52,
            21
          ],
          "text": "LOCAL",
          "varname": "follow_live",
          "parameter_enable": 1,
          "annotation": "Use the Set tempo and meter for synced values. Off uses Local Tempo and four beats per bar. Free rates stay free. Choices: Off, On. Default On.",
          "annotation_name": "Follow Live",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            1074,
            64,
            52,
            21
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Follow Live",
              "parameter_enum": [
                "Off",
                "On"
              ],
              "parameter_info": "Use the Set tempo and meter for synced values. Off uses Local Tempo and four beats per bar. Free rates stay free. Choices: Off, On. Default On.",
              "parameter_initial": [
                1
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Follow Live",
              "parameter_mmax": 1,
              "parameter_modmode": 0,
              "parameter_shortname": "Live",
              "parameter_type": 2
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "mode": 1,
          "texton": "LIVE",
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activebgoncolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activetextcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activetextoncolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ]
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
            1130,
            608,
            145,
            22
          ],
          "text": "prepend follow_live"
        }
      },
      {
        "box": {
          "id": "obj-225",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2640,
            0,
            47,
            22
          ],
          "text": "Clock",
          "presentation_rect": [
            1074,
            50,
            52,
            13
          ],
          "presentation": 1,
          "varname": "clock_title",
          "fontname": "Ableton Sans Medium",
          "fontsize": 11.0,
          "fontface": 1,
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "textjustification": 0
        }
      },
      {
        "box": {
          "id": "obj-226",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2640,
            25,
            75,
            22
          ],
          "text": "Local BPM",
          "presentation_rect": [
            953,
            102,
            73,
            13
          ],
          "presentation": 1,
          "varname": "manual_bpm_label",
          "fontname": "Ableton Sans Medium",
          "fontsize": 11.0,
          "fontface": 1,
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "textjustification": 0
        }
      },
      {
        "box": {
          "id": "obj-227",
          "maxclass": "live.numbox",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            1275,
            556,
            73,
            19
          ],
          "varname": "manual_bpm",
          "parameter_enable": 1,
          "annotation": "Tempo in BPM for this device when Follow Live is off. Live still starts and stops MIDI playback. Range 20 to 999 BPM, default 120 BPM.",
          "annotation_name": "Local Tempo",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            953,
            116,
            73,
            19
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Local Tempo",
              "parameter_info": "Tempo in BPM for this device when Follow Live is off. Live still starts and stops MIDI playback. Range 20 to 999 BPM, default 120 BPM.",
              "parameter_initial": [
                120
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Local Tempo BPM",
              "parameter_mmax": 999.0,
              "parameter_mmin": 20.0,
              "parameter_modmode": 3,
              "parameter_shortname": "BPM",
              "parameter_type": 0,
              "parameter_units": "BPM",
              "parameter_unitstyle": 9
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "appearance": 2,
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activeslidercolor": [
            0.223529,
            0.321569,
            0.298039,
            1.0
          ]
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
            1275,
            608,
            138,
            22
          ],
          "text": "prepend manual_bpm"
        }
      },
      {
        "box": {
          "id": "obj-229",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2640,
            100,
            47,
            22
          ],
          "text": "Beats",
          "presentation_rect": [
            1029,
            102,
            47,
            13
          ],
          "presentation": 1,
          "varname": "manual_num_label",
          "fontname": "Ableton Sans Medium",
          "fontsize": 11.0,
          "fontface": 1,
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "textjustification": 0
        }
      },
      {
        "box": {
          "id": "obj-230",
          "maxclass": "live.numbox",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            1420,
            556,
            47,
            19
          ],
          "varname": "manual_num",
          "parameter_enable": 1,
          "annotation": "Beats per bar with Follow Live off. Seven and eight make a 7/8 bar. Range 1 to 99, default 4.",
          "annotation_name": "Numerator",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            1029,
            116,
            47,
            19
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Numerator",
              "parameter_info": "Beats per bar with Follow Live off. Seven and eight make a 7/8 bar. Range 1 to 99, default 4.",
              "parameter_initial": [
                4
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Numerator",
              "parameter_mmax": 99.0,
              "parameter_mmin": 1.0,
              "parameter_modmode": 4,
              "parameter_shortname": "Numerator",
              "parameter_type": 1,
              "parameter_unitstyle": 0
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "appearance": 2,
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activeslidercolor": [
            0.223529,
            0.321569,
            0.298039,
            1.0
          ]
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
            1420,
            608,
            138,
            22
          ],
          "text": "prepend manual_num"
        }
      },
      {
        "box": {
          "id": "obj-232",
          "maxclass": "live.comment",
          "numinlets": 1,
          "numoutlets": 0,
          "patching_rect": [
            2640,
            175,
            40,
            22
          ],
          "text": "Unit",
          "presentation_rect": [
            1079,
            102,
            47,
            13
          ],
          "presentation": 1,
          "varname": "manual_den_label",
          "fontname": "Ableton Sans Medium",
          "fontsize": 11.0,
          "fontface": 1,
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "textjustification": 0
        }
      },
      {
        "box": {
          "id": "obj-233",
          "maxclass": "live.numbox",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            260,
            658,
            47,
            19
          ],
          "varname": "manual_den",
          "parameter_enable": 1,
          "annotation": "Note value of each beat with Follow Live off. Eight means eighth notes. Range 1 to 64, default 4.",
          "annotation_name": "Denom",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 1,
          "presentation_rect": [
            1079,
            116,
            47,
            19
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Denom",
              "parameter_info": "Note value of each beat with Follow Live off. Eight means eighth notes. Range 1 to 64, default 4.",
              "parameter_initial": [
                4
              ],
              "parameter_initial_enable": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Denom",
              "parameter_mmax": 64.0,
              "parameter_mmin": 1.0,
              "parameter_modmode": 4,
              "parameter_shortname": "Denom",
              "parameter_type": 1,
              "parameter_unitstyle": 0
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "appearance": 2,
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activeslidercolor": [
            0.223529,
            0.321569,
            0.298039,
            1.0
          ]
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
            260,
            710,
            138,
            22
          ],
          "text": "prepend manual_den"
        }
      },
      {
        "box": {
          "id": "obj-235",
          "maxclass": "live.text",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "bang",
            ""
          ],
          "patching_rect": [
            1950,
            1510,
            54,
            22
          ],
          "text": "Expand",
          "texton": "Expand",
          "fontname": "Ableton Sans Medium",
          "fontsize": 12.0,
          "fontface": 1,
          "parameter_enable": 0,
          "mode": 0,
          "presentation": 1,
          "presentation_rect": [
            953,
            139,
            123,
            20
          ],
          "varname": "expand",
          "annotation": "Open a larger editor for this FX Stack.",
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activebgoncolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "activetextcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "activetextoncolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ]
        }
      },
      {
        "box": {
          "id": "obj-236",
          "maxclass": "live.numbox",
          "numinlets": 1,
          "numoutlets": 2,
          "outlettype": [
            "",
            "float"
          ],
          "patching_rect": [
            405,
            658,
            64,
            19
          ],
          "varname": "order",
          "parameter_enable": 1,
          "annotation": "The arrows change this saved order. Automation follows each letter. Range 0 to 719, default 0.",
          "annotation_name": "Signal order",
          "fontname": "Ableton Sans Medium",
          "fontsize": 10.0,
          "presentation": 0,
          "presentation_rect": [
            0,
            0,
            64,
            19
          ],
          "saved_attribute_attributes": {
            "valueof": {
              "parameter_annotation_name": "Signal order",
              "parameter_info": "The arrows change this saved order. Automation follows each letter. Range 0 to 719, default 0.",
              "parameter_initial": [
                0
              ],
              "parameter_initial_enable": 1,
              "parameter_invisible": 1,
              "parameter_linknames": 0,
              "parameter_longname": "Signal order",
              "parameter_mmax": 719.0,
              "parameter_mmin": 0.0,
              "parameter_modmode": 0,
              "parameter_shortname": "Order",
              "parameter_type": 0,
              "parameter_unitstyle": 1
            }
          },
          "textcolor": [
            0.988235,
            0.980392,
            0.952941,
            1.0
          ],
          "bordercolor": [
            0.533333,
            0.603922,
            0.6,
            1.0
          ],
          "focusbordercolor": [
            0.635294,
            0.956863,
            0.803922,
            1.0
          ],
          "appearance": 2,
          "activebgcolor": [
            0.113725,
            0.145098,
            0.14902,
            1.0
          ],
          "activeslidercolor": [
            0.223529,
            0.321569,
            0.298039,
            1.0
          ]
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
            405,
            710,
            103,
            22
          ],
          "text": "prepend order"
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
            2404,
            664,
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
            2130,
            1540,
            82,
            22
          ],
          "text": "p FX_Stack",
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
              1020,
              620
            ],
            "openrect": [
              100,
              100,
              1020,
              620
            ],
            "openrectmode": 0,
            "openinpresentation": 1,
            "bglocked": 1,
            "toolbarvisible": 0,
            "title": "Openata FX Stack",
            "boxes": [
              {
                "box": {
                  "id": "obj-1",
                  "maxclass": "inlet",
                  "numinlets": 0,
                  "numoutlets": 1,
                  "outlettype": [
                    ""
                  ],
                  "patching_rect": [
                    10,
                    10,
                    40,
                    22
                  ],
                  "index": 1
                }
              },
              {
                "box": {
                  "id": "obj-2",
                  "maxclass": "newobj",
                  "numinlets": 2,
                  "numoutlets": 2,
                  "outlettype": [
                    "",
                    ""
                  ],
                  "patching_rect": [
                    10,
                    46,
                    89,
                    22
                  ],
                  "text": "route front"
                }
              },
              {
                "box": {
                  "id": "obj-3",
                  "maxclass": "message",
                  "numinlets": 2,
                  "numoutlets": 1,
                  "outlettype": [
                    ""
                  ],
                  "patching_rect": [
                    10,
                    82,
                    47,
                    22
                  ],
                  "text": "front"
                }
              },
              {
                "box": {
                  "id": "obj-4",
                  "maxclass": "newobj",
                  "numinlets": 1,
                  "numoutlets": 2,
                  "outlettype": [
                    "",
                    ""
                  ],
                  "patching_rect": [
                    10,
                    118,
                    89,
                    22
                  ],
                  "text": "thispatcher"
                }
              },
              {
                "box": {
                  "id": "obj-5",
                  "maxclass": "outlet",
                  "numinlets": 1,
                  "numoutlets": 0,
                  "patching_rect": [
                    140,
                    528,
                    40,
                    22
                  ],
                  "index": 1
                }
              },
              {
                "box": {
                  "id": "obj-6",
                  "maxclass": "v8ui",
                  "numinlets": 1,
                  "numoutlets": 1,
                  "outlettype": [
                    ""
                  ],
                  "patching_rect": [
                    140,
                    82,
                    714,
                    434
                  ],
                  "filename": "ct-fx_stack-editor-82d07765.js",
                  "varname": "surface",
                  "presentation": 1,
                  "border": 0,
                  "presentation_rect": [
                    0,
                    0,
                    1020,
                    620
                  ],
                  "parameter_enable": 0,
                  "embed": 0,
                  "ignoreclick": 0,
                  "textfile": {
                    "filename": "ct-fx_stack-editor-82d07765.js",
                    "flags": 0,
                    "embed": 0,
                    "autowatch": 1
                  }
                }
              }
            ],
            "lines": [
              {
                "patchline": {
                  "source": [
                    "obj-1",
                    0
                  ],
                  "destination": [
                    "obj-2",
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
                    "obj-3",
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
                    "obj-4",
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
              }
            ]
          },
          "varname": "editor"
        }
      },
      {
        "box": {
          "id": "obj-240",
          "maxclass": "message",
          "numinlets": 2,
          "numoutlets": 1,
          "outlettype": [
            ""
          ],
          "patching_rect": [
            1950,
            1540,
            54,
            22
          ],
          "text": "expand"
        }
      },
      {
        "box": {
          "id": "obj-241",
          "maxclass": "newobj",
          "numinlets": 39,
          "numoutlets": 39,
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
            ""
          ],
          "patching_rect": [
            2130,
            1580,
            980,
            22
          ],
          "text": "route move a_effect a_x a_y a_mix a_on b_effect b_x b_y b_mix b_on c_effect c_x c_y c_mix c_on d_effect d_x d_y d_mix d_on e_effect e_x e_y e_mix e_on f_effect f_x f_y f_mix f_on factory stack_mix output follow_live manual_bpm manual_num manual_den"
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
            2130,
            1620,
            96,
            22
          ],
          "text": "prepend move"
        }
      }
    ],
    "lines": [
      {
        "patchline": {
          "source": [
            "obj-4",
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
            1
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
            "obj-5",
            1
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
            "obj-6",
            2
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
            "obj-6",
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
            "obj-2",
            0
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
            "obj-11",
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
            "obj-15",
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
            "obj-13",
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
            "obj-10",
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
            "obj-16",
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
            "obj-16",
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
            "obj-21",
            1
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
            "obj-9",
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
            "obj-22",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-25",
            1
          ],
          "destination": [
            "obj-27",
            1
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
            "obj-9",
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
            "obj-30",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-30",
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
            "obj-31",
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
            "obj-32",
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
            "obj-33",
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
            "obj-31",
            1
          ],
          "destination": [
            "obj-33",
            1
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-34",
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
            "obj-35",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-35",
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
            "obj-36",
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
            "obj-37",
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
            "obj-38",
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
            "obj-39",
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
            "obj-37",
            1
          ],
          "destination": [
            "obj-39",
            1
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
            "obj-40",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-8",
            2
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
            "obj-8",
            3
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
            "obj-42",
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
            "obj-47",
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
            "obj-48",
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
            "obj-47",
            1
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
            "obj-49",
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
            "obj-51",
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
            "obj-50",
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
            "obj-51",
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
            "obj-40",
            9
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
            "obj-52",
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
            "obj-41",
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
            "obj-6",
            2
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
            "obj-54",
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
            "obj-55",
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
            "obj-57",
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
            "obj-56",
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
            "obj-57",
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
            "obj-40",
            11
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
            "obj-58",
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
            "obj-60",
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
            "obj-59",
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
            "obj-60",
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
            "obj-40",
            12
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
            "obj-61",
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
            "obj-63",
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
            "obj-62",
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
            "obj-63",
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
            "obj-40",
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
            "obj-64",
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
            "obj-66",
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
            "obj-65",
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
            "obj-66",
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
            "obj-40",
            10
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
            "obj-67",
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
            "obj-8",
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
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-42",
            1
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
            "obj-76",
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
            "obj-72",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-75",
            1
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
            "obj-74",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            13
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
            "obj-80",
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
            "obj-41",
            1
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
            "obj-6",
            3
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
            "obj-81",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            15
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
            "obj-86",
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
            "obj-88",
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
            "obj-88",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            16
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
            "obj-87",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            1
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
            "obj-92",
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
            "obj-94",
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
            "obj-94",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            14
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
            "obj-93",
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
            "obj-8",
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
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-42",
            2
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
            "obj-104",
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
            "obj-100",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-103",
            1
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
            "obj-102",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            17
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
            "obj-108",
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
            "obj-41",
            2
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
            "obj-6",
            4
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
            "obj-109",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            19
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
            "obj-114",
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
            "obj-116",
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
            "obj-116",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            20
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
            "obj-115",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            2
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
            "obj-120",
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
            "obj-122",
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
            "obj-122",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            18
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
            "obj-121",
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
            "obj-8",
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
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-42",
            3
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
            "obj-132",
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
            "obj-128",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-131",
            1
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
            "obj-130",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            21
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
            "obj-136",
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
            "obj-41",
            3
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
            "obj-6",
            5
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
            "obj-137",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            23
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
            "obj-142",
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
            "obj-144",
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
            "obj-144",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            24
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
            "obj-143",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            3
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
            "obj-148",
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
            "obj-150",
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
            "obj-150",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            22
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
            "obj-149",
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
            "obj-8",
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
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-42",
            4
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
            "obj-160",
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
            "obj-156",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-159",
            1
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
            "obj-158",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            25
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
            "obj-164",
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
            "obj-41",
            4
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
            "obj-6",
            6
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
            "obj-165",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            27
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
            "obj-170",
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
            "obj-172",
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
            "obj-172",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            28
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
            "obj-171",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            4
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
            "obj-176",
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
            "obj-178",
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
            "obj-178",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            26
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
            "obj-177",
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
            "obj-8",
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
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-42",
            5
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
            "obj-188",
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
            "obj-184",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-187",
            1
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
            "obj-186",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            29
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
            "obj-192",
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
            "obj-41",
            5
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
            "obj-6",
            7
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
            "obj-193",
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
            "obj-6",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            31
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
            "obj-196",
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
            "obj-6",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            32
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
            "obj-199",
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
            "obj-6",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            5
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
            "obj-202",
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
            "obj-6",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            30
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
            "obj-205",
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
            "obj-8",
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
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-41",
            6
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
            "obj-214",
            0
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
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            33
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
            "obj-214",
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
            "obj-6",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            6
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
            "obj-217",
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
            "obj-6",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            7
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
            "obj-220",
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
            "obj-6",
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
            "obj-9",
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
            "obj-6",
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
            "obj-9",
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
            "obj-6",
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
            "obj-9",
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
            "obj-6",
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
            "obj-9",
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
            "obj-6",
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
            "obj-9",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-40",
            8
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
            "obj-236",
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
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-8",
            4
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
            "obj-8",
            0
          ]
        }
      },
      {
        "patchline": {
          "source": [
            "obj-241",
            1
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
            "obj-241",
            2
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
            "obj-241",
            3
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
            "obj-241",
            4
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
            "obj-241",
            5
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
            "obj-241",
            6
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
            "obj-241",
            7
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
            "obj-241",
            8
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
            "obj-241",
            9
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
            "obj-241",
            10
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
            "obj-241",
            11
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
            "obj-241",
            12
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
            "obj-241",
            13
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
            "obj-241",
            14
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
            "obj-241",
            15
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
            "obj-241",
            16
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
            "obj-241",
            17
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
            "obj-241",
            18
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
            "obj-241",
            19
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
            "obj-241",
            20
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
            "obj-241",
            21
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
            "obj-241",
            22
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
            "obj-241",
            23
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
            "obj-241",
            24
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
            "obj-241",
            25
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
            "obj-241",
            26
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
            "obj-241",
            27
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
            "obj-241",
            28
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
            "obj-241",
            29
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
            "obj-241",
            30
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
            "obj-241",
            31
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
            "obj-241",
            32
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
            "obj-241",
            33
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
            "obj-241",
            34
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
            "obj-241",
            35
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
            "obj-241",
            36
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
            "obj-241",
            37
          ],
          "destination": [
            "obj-233",
            0
          ]
        }
      }
    ],
    "parameters": {
      "obj-62": [
        "Wet A",
        "Wet A",
        0
      ],
      "obj-90": [
        "Wet B",
        "Wet B",
        0
      ],
      "obj-118": [
        "Wet C",
        "Wet C",
        0
      ],
      "obj-146": [
        "Wet D",
        "Wet D",
        0
      ],
      "obj-174": [
        "Wet E",
        "Wet E",
        0
      ],
      "obj-202": [
        "Wet F",
        "Wet F",
        0
      ],
      "obj-217": [
        "Stack mix",
        "Stack mix",
        0
      ],
      "obj-220": [
        "Output dB",
        "Output",
        0
      ],
      "obj-236": [
        "Signal order",
        "Order",
        0
      ],
      "obj-50": [
        "A Effect",
        "A Effect",
        0
      ],
      "obj-65": [
        "A On",
        "A On",
        0
      ],
      "obj-56": [
        "A Control 1",
        "A Ctrl 1",
        0
      ],
      "obj-59": [
        "A Control 2",
        "A Ctrl 2",
        0
      ],
      "obj-78": [
        "B Effect",
        "B Effect",
        0
      ],
      "obj-93": [
        "B On",
        "B On",
        0
      ],
      "obj-84": [
        "B Control 1",
        "B Ctrl 1",
        0
      ],
      "obj-87": [
        "B Control 2",
        "B Ctrl 2",
        0
      ],
      "obj-106": [
        "C Effect",
        "C Effect",
        0
      ],
      "obj-121": [
        "C On",
        "C On",
        0
      ],
      "obj-112": [
        "C Control 1",
        "C Ctrl 1",
        0
      ],
      "obj-115": [
        "C Control 2",
        "C Ctrl 2",
        0
      ],
      "obj-134": [
        "D Effect",
        "D Effect",
        0
      ],
      "obj-149": [
        "D On",
        "D On",
        0
      ],
      "obj-140": [
        "D Control 1",
        "D Ctrl 1",
        0
      ],
      "obj-143": [
        "D Control 2",
        "D Ctrl 2",
        0
      ],
      "obj-162": [
        "E Effect",
        "E Effect",
        0
      ],
      "obj-177": [
        "E On",
        "E On",
        0
      ],
      "obj-168": [
        "E Control 1",
        "E Ctrl 1",
        0
      ],
      "obj-171": [
        "E Control 2",
        "E Ctrl 2",
        0
      ],
      "obj-190": [
        "F Effect",
        "F Effect",
        0
      ],
      "obj-205": [
        "F On",
        "F On",
        0
      ],
      "obj-196": [
        "F Control 1",
        "F Ctrl 1",
        0
      ],
      "obj-199": [
        "F Control 2",
        "F Ctrl 2",
        0
      ],
      "obj-223": [
        "Follow Live",
        "Live",
        0
      ],
      "obj-227": [
        "Local Tempo BPM",
        "BPM",
        0
      ],
      "obj-230": [
        "Numerator",
        "Numerator",
        0
      ],
      "obj-233": [
        "Denom",
        "Denom",
        0
      ],
      "parameterbanks": {
        "0": {
          "index": 0,
          "name": "Main",
          "parameters": [
            "Wet A",
            "Wet B",
            "Wet C",
            "Wet D",
            "Wet E",
            "Wet F",
            "Stack mix",
            "Output dB"
          ],
          "buttons": [
            "-",
            "A On",
            "B On",
            "C On",
            "D On",
            "E On",
            "F On",
            "-"
          ]
        },
        "1": {
          "index": 1,
          "name": "A",
          "parameters": [
            "A Effect",
            "A Control 1",
            "A Control 2",
            "Wet A",
            "A On",
            "-",
            "-",
            "-"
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
          "name": "B",
          "parameters": [
            "B Effect",
            "B Control 1",
            "B Control 2",
            "Wet B",
            "B On",
            "-",
            "-",
            "-"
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
          "name": "C",
          "parameters": [
            "C Effect",
            "C Control 1",
            "C Control 2",
            "Wet C",
            "C On",
            "-",
            "-",
            "-"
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
          "name": "D",
          "parameters": [
            "D Effect",
            "D Control 1",
            "D Control 2",
            "Wet D",
            "D On",
            "-",
            "-",
            "-"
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
          "name": "E",
          "parameters": [
            "E Effect",
            "E Control 1",
            "E Control 2",
            "Wet E",
            "E On",
            "-",
            "-",
            "-"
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
          "name": "F",
          "parameters": [
            "F Effect",
            "F Control 1",
            "F Control 2",
            "Wet F",
            "F On",
            "-",
            "-",
            "-"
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
          "name": "Timing",
          "parameters": [
            "Follow Live",
            "Local Tempo BPM",
            "Numerator",
            "Denom",
            "-",
            "-",
            "-",
            "-"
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
    "is_mpe": 0,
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
      "amxdtype": 1633771873,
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
