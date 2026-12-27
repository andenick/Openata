# 04 DSP: methods, coefficients, pitfalls and tests

Date: 2026-12-27. Scope: licence-safe DSP references for the Common Tone suite (Rust plugins; gen~ and v8 for Max for Live).

## 0. How to read this file

Status tags:

| Tag | Meaning here |
|---|---|
| VERIFIED | I read the primary source. For code-derived facts that means "this code does this", not "this is what the historical paper or hardware does". |
| VERIFIED (measured) | I ran my own clean-room numpy script on 2026-12-27. Conditions are stated beside the number. |
| REPORTED | Secondary source only (search summary, vendor manual excerpt, someone's port of a paper). |
| MEMORY | Textbook knowledge, no source opened. Check before it becomes a published claim. |
| UNKNOWN | Not established. |

**Access limit.** These hosts were not reachable from the research session, so their PDFs were NOT read: tech.ebu.ch, itu.int, dafx.de, arxiv.org (papers read through alphaXiv instead), ccrma.stanford.edu, vicanek.de, native-instruments.com, discodsp.net, pure.qub.ac.uk, eecs.qmul.ac.uk. Consequence: Zavalishin, Dattorro, EBU 3341/3342, BS.1770, Giannoulis et al., Vicanek and Werner are represented below by open code that implements them, or by search excerpts.

**Measured conventions.** fs = 48 kHz unless stated. "Alias" = strongest non-harmonic spectral component between 30 Hz and 20 kHz, relative to the fundamental, 100k-sample Kaiser(20) window. "Total" = summed non-harmonic power relative to the fundamental. No downloaded code was executed.

### 0.1 Findings that change the plan

1. **Two-sample polyBLEP cannot meet "-80 dB alias at a 5 kHz saw"** at 1x, 2x or 4x (-28.5, -52.9, -71.5 dB). It needs 8x (-88.7). A 4-sample B-spline BLEP meets it at 2x (-81.5), a 32-sample BLEP table at 1x (-112). Section 1.
2. **Faust's nicest compressors are GPL-3**, as are chowdsp's filters, compressor, reverb, modal and BBD modules. The repos look permissive at first glance. Section 25.
3. **The "eigenvalues on the unit circle" test for an FDN matrix is wrong.** Use orthogonality (or the diagonal-similarity condition). Section 8.
4. **4x true-peak metering under-reads by up to 0.47 dB at 20 kHz**, so a limiter that detects at 4x and holds exactly -1.0 dBTP will be shown as over by better meters. Section 11.
5. **LUFS test vectors can be synthesised in CI**: no EBU files needed. Section 12.
6. **The popular 8-section Niemitalo Hilbert pair gives only about 37 dB image rejection at 20 Hz** (44 dB from 40 Hz). A 16-section pair, given here, holds 79.7 dB from 20 Hz to 23.98 kHz. Section 20.

---

## 1. Anti-aliased oscillators

### 1.1 PolyBLEP, 2-sample

Phase t in [0,1), increment d = f/fs, falling-edge saw y = 2t - 1 - r(t):

    t < d      : u = t/d;        r = 2u - u^2 - 1
    t > 1 - d  : u = (t-1)/d;    r = u^2 + 2u + 1
    otherwise  : r = 0

Square = saw(t) - saw(t + pw). Triangle: integrate the square, or use polyBLAMP on the slope corners. Licence-safe code: martinfinke/PolyBLEP (zlib-style, 14 waveforms) [VERIFIED S1].

### 1.2 4-sample B-spline BLEP

Residual = integrated cubic B-spline minus the step, u = signed distance to the edge in samples:

    -2 <= u < -1 : r = (u+2)^4 / 24
    -1 <= u <  0 : r = 1/2 + 2u/3 - u^3/3 - u^4/8
    u >= 0       : r(u) = -r(-u)
    y = 2t - 1 - 2*r(u)      (a jump of -2)

Derived and checked numerically here. It needs the edge two samples ahead: natural phase is predictable, but hard sync, or FM that moves the edge, needs a 2-sample delay.

### 1.3 Measured alias, saw, dB re fundamental [VERIFIED (measured)]

| f0 | OS | naive | DPW2 | polyBLEP 2 | B-spline 4 | windowed-sinc BLEP 32 |
|---|---|---|---|---|---|---|
| 1013.1 | 1x | -29.0 | -34.9 | -40.6 | -52.1 | -126 |
| 1013.1 | 2x | -37.5 | -50.6 | -63.3 | -88.7 | -138 |
| 1013.1 | 4x | -44.4 | -63.4 | -82.4 | -120 | -146 |
| 4999.31 | 1x | -15.7 | -22.1 | -28.5 | -41.3 | **-112** |
| 4999.31 | 2x | -24.2 | -38.5 | -52.9 | **-81.5** | -125 |
| 4999.31 | 4x | -30.8 | -51.1 | -71.5 | -112 | -134 |
| 4999.31 | 8x | -37.3 | -63.0 | **-88.7** | -140 | -140 |

BLEP 32 = sinc cutoff 0.9 x Nyquist, Kaiser beta 9, 16 samples each side, 512x table with linear interpolation. High-frequency droop at 1x, relative to an ideal 1/k saw:

| | 5 kHz | 10 kHz | 15 kHz | 19 kHz |
|---|---|---|---|---|
| polyBLEP 2 | -0.39 | -1.14 | -2.71 | -4.55 dB |
| B-spline 4 | -0.69 | -2.39 | -5.59 | -9.28 dB |
| BLEP 32 | -0.09 | +0.10 | +0.16 | -0.09 dB |

**Recommendation.** Engine at 2x: B-spline-4 plus a small high-shelf to undo droop, then the section 5 halfband. Use a minBLEP table where 1x is required. Naive polyBLEP at 1x is fine only for LFOs and sub-oscillators.

### 1.4 Other methods

- **BLIT / BLEP / PTR lineage**: Stilson & Smith 1996, Brandt 2001, Kleimola & Valimaki 2011 [REPORTED, cited in S2].
- **DPW2**: y = (p[n]^2 - p[n-1]^2) / (4d), p = 2t - 1. Noise grows at very low f because of the 1/d gain; use f64 [formula measured above; origin MEMORY, Valimaki 2005].
- **Mipmapped wavetable**: one table per 1/2 or 1/3 octave, FFT-built, harmonics above (fs - 20 kHz) removed (allows inaudible aliasing). Read with at least cubic interpolation on 2048 points; crossfade tables. Best cost/quality for arbitrary shapes [MEMORY].
- **Additive hard sync, exact**: follower coefficients c_n = sum_k c_k sinc(n - kP), P = f_follow/f_lead, with a phase term per harmonic; O(N^2), 2.7-5.8 ms in NumPy at N = 512. Good as a *reference generator for tests*, too heavy for audio-rate modulation [VERIFIED S2].

**Pitfalls.** d must be the instantaneous increment under FM. Two edges inside one sample at high f. A sync reset must insert a BLEP of the *actual* jump height plus a BLAMP for the slope change. DC appears in a PWM square unless 2*pw - 1 is subtracted.

**TEST O1.** Saw at 446.7, 1013.1 and 4999.31 Hz: alias < -80 dB. Avoid 440.123 or 1000.37 Hz: aliases fall almost on top of harmonics, sit inside the guard band, and flatter the result by about 25 dB (polyBLEP at 1000.37 Hz read -66 instead of -41).
**TEST O2.** Harmonic k is within 0.5 dB of 1/k up to 16 kHz.
**TEST O3.** |mean| < 1e-4 FS over an integer number of cycles, for every pulse width.

---

## 2. ADAA waveshaping

First order, F1 = antiderivative of f [VERIFIED S3, BSD-3]:

    y[n] = (F1(x[n]) - F1(x[n-1])) / (x[n] - x[n-1])
    if |x[n]-x[n-1]| < 1e-5 :  y[n] = f((x[n]+x[n-1])/2)

Second order:

    D(a,b) = (F2(a)-F2(b))/(a-b),   fallback F1((a+b)/2)
    y[n]   = 2/(x[n]-x[n-2]) * ( D(x[n],x[n-1]) - D(x[n-1],x[n-2]) )
    fallback when x[n] ~ x[n-2]:  xb=(x[n]+x[n-2])/2, dl=xb-x[n-1]
             y = 2/dl * ( F1(xb) + (F2(x[n-1])-F2(xb))/dl ),  or f((xb+x[n-1])/2) if dl ~ 0

| f | F1 | F2 |
|---|---|---|
| hard clip | x^2/2 inside; \|x\|-1/2 outside | x^3/6; (x^2/2+1/6)sgn(x) - x/2 |
| tanh | \|x\| + ln(1+e^(-2\|x\|)) - ln 2 | needs a dilogarithm: tabulate or use first order |
| x/sqrt(1+x^2) | sqrt(1+x^2) | |
| cubic x - x^3/3, clamped at 1 | x^2/2 - x^4/12 inside; (2/3)\|x\| - 1/4 outside | |

**Best trick: a form with no division hazard** for x/sqrt(1+x^2): y = (x + x') / (sqrt(1+x^2) + sqrt(1+x'^2)), where x' is the previous sample [VERIFIED S4 (`sinarctan`, MIT, cites Vicanek); algebraically exact]. Ideal default soft clipper for Rust and gen~.

### Measured, drive 10x [VERIFIED (measured)], total alias power, dB

| f0 | OS | tanh | tanh ADAA1 | hard clip | hc ADAA1 | hc ADAA2 |
|---|---|---|---|---|---|---|
| 1244.5 | 1x | -38.1 | -45.2 | -32.7 | -41.2 | -47.9 |
| 1244.5 | 2x | -92.4 | -107 | -46.2 | -68.9 | -87.6 |
| 1244.5 | 4x | -168 | -168 | -57.6 | -80.1 | -101 |
| 5003.3 | 2x | -30.2 | -50.2 | -26.0 | -46.0 | -65.6 |
| 5003.3 | 4x | -54.7 | -77.9 | -41.0 | -66.6 | **-89.5** |
| 5003.3 | 8x | -106 | -135 | -49.6 | -79.8 | -108 |

ADAA alone at 1x is not enough. ADAA + 4x is the sweet spot.

**Pitfalls.** ADAA1 costs half a sample of delay and has linear droop cos(pi f/fs): -2.0 dB at 10 kHz and -11.7 dB at 20 kHz at 1x. This breaks dry/wet mixing at 1x (comb); delay-match the dry path. Compute F1 and F2 in f64: f32 cancellation is audible as noise on quiet signals. In feedback loops the extra delay shifts tuning.
**TEST W1.** 5003.3 Hz, +20 dB drive: total alias < -75 dB in the "HQ" mode (ADAA1 tanh at 4x passes at -77.9).
**TEST W2.** Constant input returns f(x) to 1e-9; no NaN for inputs of 0, 1e-30, 1e6 and alternating full-scale.
**TEST W3.** -60 dBFS sine: residual noise < -140 dBFS with f64 internals.

Papers: Parker, Zavalishin, Le Bivic DAFx-16; Bilbao, Esqueda, Parker, Valimaki IEEE SPL 24(7) 2017; Holters DAFx-19 [REPORTED: cited in S3, S4; not read].

---

## 3. TPT / zero-delay SVF

    g = tan(pi*fc/fs);  k = 1/Q
    a1 = 1/(1 + g*(g+k));  a2 = g*a1;  a3 = g*a2
    v3 = x - s2
    v1 = a1*s1 + a2*v3              (band, peak gain Q; multiply by k for unity peak)
    v2 = s2 + a2*s1 + a3*v3         (low)
    s1 = 2*v1 - s1;  s2 = 2*v2 - s2
    high = x - k*v1 - v2;  notch = x - k*v1;  peak = 2*v2 - x + k*v1;  allpass = x - 2*k*v1

Bell with A = 10^(dB/40): k = 1/(Q*A), out = x + k*(A^2-1)*v1. Shelves: low g/sqrt(A), high g*sqrt(A), k = 1/Q; low-shelf out = x + k(A-1)v1 + (A^2-1)v2; high-shelf out = A^2 x + k(1-A)A v1 + (1-A^2) v2 [mix forms after A. Simper, recalled from MEMORY, then checked numerically: 12 dB bell and both shelves hit 0/12 dB and 6 dB at fc; SVF core VERIFIED S4 and by measurement].

**Why it is the default filter.** With zero input the stored energy s1^2 + s2^2 changes by -4 g k v1^2 per sample, which is never positive, so it stays stable under any modulation [VERIFIED S4 comment].

Measured [VERIFIED (measured)]: band peak error at most 0.0017 % for 20 Hz to 18 kHz at Q = 10; low-pass gain at fc 19.998-20.000 dB (theory 20). White noise with a *random cutoff every sample* (20 Hz to 20 kHz, Q = 20): peak |lp| = 7.6. An RBJ direct-form biquad under the same modulation diverged.

**Pitfalls.** tan() blows up near Nyquist: clamp fc to 0.49 fs. Smooth fc in log-frequency, or smooth g; never coefficients. Magnitude is cramped near Nyquist (section 7). Flush denormals (FTZ/DAZ, or add 1e-20).
**TEST F1.** Band peak within 1 % of fc over 20 Hz to 18 kHz at 44.1/48/96/192 kHz (expect < 0.01 %).
**TEST F2.** Random-per-sample cutoff, Q = 20, 10 s of noise: finite and |out| < 100.
**TEST F3.** Zero input after excitation: output below 1e-15 with no CPU spike.

Reference: V. Zavalishin, *The Art of VA Filter Design* rev 2.1.2 (2020), freely copyable complete and unaltered [REPORTED via search excerpt S5]. Learn from it; do not embed excerpts.

---

## 4. Ladder

Linear 4-pole TPT, solved without iteration [VERIFIED S4 `lowpassLadder4`, MIT; and measured]:

    g = tan(pi*fc/fs);  G = g/(1+g)
    S = (1-G)*(G^3*s0 + G^2*s1 + G*s2 + s3)
    u = (x - k*S)/(1 + k*G^4)
    each stage i: v = G*(in - s_i);  out = v + s_i;  s_i = out + v

- Self-oscillation at k = 4. DC gain is 1/(1+k): measured -9.542 dB at k = 2, exactly theory. Compensate with input gain (1 + c*k), c = 0..1, as a "bass keep" control.
- Measured resonance at k = 3.98: 99.88, 998.7, 7991.7 Hz for 100, 1000, 8000 Hz.
- Pole mixing [responses checked numerically]: LP2 = y2; BP (12 dB/oct each side, unity peak) = 4(y2 - 2y3 + y4); HP4 = u - 4y1 + 6y2 - 4y3 + y4.
- **Nonlinear**: put tanh on u, and optionally each stage. Cheap: one-step linearised solve (solve linear, saturate u, run stages). Accurate: 2-4 Newton steps with a fixed iteration cap. Run at 2x or more.
- Huovilainen style (DaisySP `ladder`, MIT) [VERIFIED S6]: stage input mix 1/1.3 and 0.3/1.3, tanh feedback, 4x linear oversampling.
- Diode ladder, Korg35, Oberheim: faust `vaeffects.lib`, STK-4.3 (MIT-style) per-function licence [VERIFIED S4].

**Pitfalls.** With tanh, self-oscillation amplitude and pitch depend on drive: tune at the shipped drive. At k > 4 without a limiter it explodes. Self-oscillation needs a seed: inject noise at about -120 dBFS.
**TEST L1.** k = 3.98: resonance within 0.5 % of fc for 50 Hz to 10 kHz.
**TEST L2.** Slope 23-25 dB/oct between 4fc and 8fc at fc = 500 Hz, k = 0 (theory 23.9).
**TEST L3.** Nonlinear, k = 4.2, silence in: settles to a stable sine, within 5 cents over 100 Hz to 5 kHz, peak < 2.

---

## 5. Oversampling: polyphase halfband

### 5.1 IIR (elliptic, near-zero latency)

    H(z) = 0.5*( A0(z^2) + z^-1 * A1(z^2) ),   A_i = product of (a + z^-2)/(1 + a z^-2)
    even-indexed coefficients go to A0, odd to A1

Run both branches at the low rate, where each section is y = a*(x - y1) + x1. Design (Valenzuela & Constantinides 1983), n coefficients, order N = 2n+1, transition half-width tb as a fraction of the high rate [VERIFIED S7, hiir, WTFPL]:

    k = tan^2((1-2*tb)*pi/4);  kk = (1-k^2)^(1/4);  e = 0.5*(1-kk)/(1+kk)
    q = e*(1 + 2e^4 + 15e^8 + 150e^12)
    for c = 1..n:
      num = q^(1/4) * sum_{i>=0} (-1)^i q^(i(i+1)) sin((2i+1) c pi/N)
      den = 1/2     + sum_{i>=1} (-1)^i q^(i^2)     cos(2 i c pi/N)
      w = (num/den)^2;  x = sqrt((1-w k)(1-w/k))/(1+w);  a_c = (1-x)/(1+x)

Coefficient sets computed with my own implementation of those formulas [VERIFIED (measured)]:

| Use | n | tb | Stopband | Coefficients |
|---|---|---|---|---|
| 48 to 96 k, pass 20 k | 8 | 1/24 (0.0416667) | -100.6 dB | 0.039731081211, 0.147442155247, 0.295456478164, 0.454132483052, 0.602787348495, 0.732784635911, 0.845343614212, 0.948309324958 |
| 44.1 k, or steep | 12 | 0.01 | -104.5 dB | 0.036681502164, 0.136547624632, 0.274631759379, 0.423138617437, 0.561098697879, 0.677540049974, 0.769741833863, 0.839889624850, 0.892260818004, 0.931541959963, 0.962094548378, 0.987816370733 |
| Light | 6 | 0.0417 | -75.5 dB | 0.066691629671, 0.235677024895, 0.441964767273, 0.634402037785, 0.795088603512, 0.932599892113 |
| Stage 2 (96 to 192 k) | 6 | 0.125 | -114.7 dB | 0.033549102022, 0.128269005246, 0.269741311140, 0.442899873653, 0.640098604105, 0.867526712926 |

CORRECTED: the first row gave tb = 0.0417. Its coefficients were computed with tb = 1/24: they regenerate to 5e-13 with 1/24 but differ by up to 1.3e-4 with 0.0417. The "Light" row really does use 0.0417. The coefficients themselves were right.

Passband ripple is at most 1.22e-7 dB in all four (rechecked; was given as "below 1.2e-7").

### 5.2 FIR (linear phase, for "mastering" mode)

Windowed-sinc halfband: every second tap except the centre is zero, centre = 0.5. Kaiser estimate: taps = (A - 7.95)/(2.285 * dw) + 1, beta = 0.1102(A - 8.7) [MEMORY]. Latency (N-1)/2 at the high rate; choose N so total latency is a whole number of host samples. Arbitrary ratios: rubato (MIT/Apache, Rust, 5.1.1, MSRV 1.87), r8brain-free-src (MIT) [VERIFIED S8, S9].

**Pitfalls.** IIR halfbands are not phase-linear: never mix an oversampled wet path with an undelayed dry path; run dry through the same pair, or use FIR for parallel processing. Report latency to the host and keep it constant when the quality switch changes (pad). Clear state when the ratio changes.
**TEST H1.** Up then down with no processing: flat within 0.01 dB, 20 Hz to 20 kHz at 48 kHz.
**TEST H2.** Downsample a 30 kHz sine from 96 kHz: residue < -95 dB.
**TEST H3.** FIR mode: impulse peak at exactly the reported latency; null against delayed dry < -100 dB.

---

## 6. Linkwitz-Riley crossovers

LR4 = Butterworth 2 squared (Q = 1/sqrt 2 each), K = tan(pi fc/fs), n = 1/(1 + sqrt2 K + K^2):

    LP b = [K^2, 2K^2, K^2]*n ;  HP b = [1, -2, 1]*n ;  a = [1, 2(K^2-1)n, (1 - sqrt2 K + K^2)n]

LP + HP = second-order allpass; each is -6.02 dB at fc. LR2 needs one leg inverted; LR4 and LR8 do not.

**Multiband.** In a tree split, the low band must pass through the allpass (LP+HP) of each later crossover. Measured [VERIFIED (measured)]: 2-way deviation 1.7e-13 dB; 3-way at 200/2500 Hz uncompensated 0.07 dB, but at 1 k/2 kHz **3.5 dB**; compensated below 1e-11 dB.

**Pitfalls.** A test with widely spaced crossovers hides a missing allpass. Use SVF/TPT sections if the frequency is modulated. The sum is allpass, not a null: a dry/wet control must blend against the allpassed dry.
**TEST X1.** Sum flat within 0.01 dB with crossovers one octave apart, 3 to 6 bands.
**TEST X2.** Bands at unity: null against the allpassed reference < -120 dB.

---

## 7. Biquads that match analog near Nyquist

### 7.1 Vicanek matched second-order [VERIFIED as code in S4 (MIT) and S10 (Signalsmith dsp, MIT); paper not read]

    w = 2 pi f/fs;  q = 1/(2Q)   (for a peak: q = 1/(2 Q sqrt(Gain)), Gain linear)
    a2 = exp(-2qw)
    a1 = -2 exp(-qw) cos(sqrt(1-q^2) w)    if q <= 1,   else cosh(sqrt(q^2-1) w)
    p1 = sin^2(w/2);  p0 = 1-p1;  p2 = 4 p0 p1
    A0 = (1+a1+a2)^2;  A1 = (1-a1+a2)^2;  A2 = -4 a2
    R1 = A0 p0 + A1 p1 + A2 p2;   R2 = -A0 + A1 + 4(p0-p1)A2

    LP:   B0 = A0;  B1 = (R1 Q^2 - B0 p0)/p1
          b0 = (sqrt B0 + sqrt B1)/2;  b1 = sqrt B0 - b0;  b2 = 0
    HP:   b0 = b2 = Q sqrt(R1)/(4 p1);  b1 = -2 b0
    BP:   B2 = (R1 - R2 p1)/(4 p1^2);  B1 = R2 + 4(p1-p0)B2
          b1 = -sqrt(B1)/2;  b0 = (sqrt(B2 + B1/4) - b1)/2;  b2 = -b0-b1
    PEAK: scale R1 and R2 by Gain^2;  B0 = A0;  B2 = (R1 - R2 p1 - B0)/(4 p1^2)
          B1 = R2 + B0 + 4(p1-p0)B2;  W = (sqrt B0 + sqrt B1)/2
          b0 = (W + sqrt(W^2+B2))/2;  b1 = (sqrt B0 - sqrt B1)/2;  b2 = -B2/(4 b0)

Clamp B1, and the term under every root, at 0.

Measured maximum deviation from analog, 20 Hz to 20 kHz at 48 kHz [VERIFIED (measured)]:

| fc, Q | LP bilinear | LP matched | +12 dB bell bilinear | bell matched |
|---|---|---|---|---|
| 1 k, 0.707 | 18.2 dB | 1.05 | 0.08 | 0.02 |
| 5 k, 0.707 | 17.6 | 1.03 | 1.55 | 0.36 |
| 10 k, 0.707 | 15.2 | 0.91 | 4.44 | 0.61 |
| 16 k, 0.707 | 8.2 | 0.52 | 5.56 | 0.29 |
| 10 k, 2.0 | 17.2 | 0.89 | 2.10 | 0.27 |

**Pitfalls.** At low fc the textbook form loses its digits: faust's notes report 2 % coefficient error in double at 50 Hz, Q 10, 192 kHz, and non-finite output in f32 [VERIFIED S4]. Design in f64 or use faust's reformulated terms. The form above in f64 measured under 0.0001 dB centre-gain error at 20 and 50 Hz, Q 10, 192 kHz, for all four shapes. The result is a static design in direct form: do not modulate it at audio rate. For moving EQs use the SVF, or crossfade.

### 7.2 Orfanidis prescribed-Nyquist gain

Sets the digital gain at Nyquist to the analog prototype's gain there [method REPORTED S11]. That gain follows directly from the analog peak with G0 = DC gain, G = peak, GB = bandwidth gain, radians/sample:

    B^2  = dw^2 (GB^2 - G0^2)/(G^2 - GB^2)
    G1^2 = (G0^2 (w0^2-pi^2)^2 + G^2 pi^2 B^2) / ((w0^2-pi^2)^2 + pi^2 B^2)

(derived here from the analog peak; the paper's full coefficient set was not read). Vicanek covers the same need with simpler code. US 7,831,645 (digital resonant shelf filter) appeared in the search; its legal status is UNKNOWN. Do not port from it.

**TEST E1.** +12 dB bell at 10 kHz, Q 0.707: within 0.7 dB of analog to 20 kHz.
**TEST E2.** f64 design at 20 Hz, Q 10, 192 kHz: centre gain within 0.05 dB.
**TEST E3.** 0 dB gain is bit-transparent: bypass or exact b = a.

---

## 8. FDN and allpass reverbs

    s_i[n+m_i] = sum_j A_ij g_j(z) s_j[n] + b_i x[n];   y = c^T s + d x
    per-line gain at T60:  g_i = 10^(-3 m_i/(fs T60))        (dB = -60 m_i/(fs T60))
    Householder: A = I - (2/N) 1 1^T  (O(N));   Hadamard: fast transform, N = 2^k, scale 1/sqrt N

- **Losslessness.** A is lossless for *every* choice of delays if and only if its irreducible blocks are diagonally similar to unitary. Unit-circle eigenvalues are not sufficient: A = [3 2; -4 -3] is lossless for m = [1,2] but unstable with the delays swapped [VERIFIED S12, arXiv 1606.07729]. Orthogonal A is always safe, and allpasses inside the loop are safe for |g| <= 1.
- **Frequency-dependent decay.** Per-line filter with dB(f) = -60 m_i/(fs T60(f)) [VERIFIED S13, S14]. Minimum: one-pole or low + high shelf. Better: parametric EQ; 12 bands matched a 31-band graphic EQ using 38 % of the operations [VERIFIED S13].
- **Delay sets** (samples) [VERIFIED S14]: N=4 [1499, 1889, 2381, 2999]; N=6 [997, 1153, 1327, 1559, 1801, 2099]; N=8 [809, 877, 937, 1049, 1151, 1249, 1373, 1499]. The sum of delays equals the number of modes; more than about 6000 is needed for low coloration, and short recirculating paths are the main cause of ringing.
- **Time-varying delay breaks strict losslessness**: modulate slowly (0.1-2 Hz, up to about 8 samples), different phase per line, and keep T60 finite [MEMORY]. Alternative: rotate the matrix with a slowly changing orthogonal matrix.
- **Allpass FDN.** Schroeder series as state space [VERIFIED S15, arXiv 2007.07337]: A_ii = -g_i; A_ij = (1-g_j^2) prod_{k=j+1}^{i-1} g_k for i > j; b_i = prod_{k<i} g_k; c_i = (1-g_i^2) prod_{k>i} g_k; d = prod g_k.
- **Diffuser front end**: 3-4 steps of (N parallel delays, polarity flips, Hadamard) builds echo density without metallic ring. Structure read in Signalsmith's reverb example [VERIFIED S16]; that repo has no licence file, so use the idea and write our own code.

Measured [VERIFIED (measured)]: the N=8 set with g = 1 keeps stored energy at 8.000000000 after 96,000 samples for both Householder and Hadamard; T60 set to 2.0 s measures 2.000 and 2.005 s.

**Pitfalls.** Householder with N = 4 has equal-magnitude entries; as N grows it approaches the identity and mixes slowly, so prefer Hadamard at N >= 8. Interpolating delay reads inside the loop lose treble on every pass. Smooth "size" changes by crossfading two read taps, not by jumping.
**TEST R1.** g = 1, no filters: energy drift < 1e-9 over 10 s.
**TEST R2.** T60 from a Schroeder backward integral (-5 to -35 dB) within 3 % at 500 Hz, 1 k and 4 kHz.
**TEST R3.** Normalised echo density reaches 0.9 in under 100 ms for the "room" preset.
**TEST R4.** Decay = infinity (freeze) for 60 s: level change < 0.1 dB.

**License-safe code:** faust `jpverb`/`greyhole` (MIT), Clouds/Rings reverbs (MIT STM32 code). **Read-only:** fdnToolbox (GPL-3). DaisySP keeps an LGPL submodule (`DaisySP-LGPL`) apart from its MIT tree; do not pull from it.

---

## 9. Dattorro plate

Delays in samples at 29,761 Hz; scale by fs/29761, re-derive pole coefficients as p^(29761/fs). Values cross-read from two ports, el-visio/dattorro-verb (MIT) and khoin/DattorroReverbNode (public domain) [VERIFIED as code S17, S18; paper not read].

    pre-delay -> one-pole bandwidth LP -> allpass 142 (0.75), 107 (0.75), 379 (0.625), 277 (0.625)
    LEFT  tank: allpass 672 + mod (-0.7) -> delay 4453 -> damping LP -> *decay -> allpass 1800 (0.5) -> delay 3720
    RIGHT tank: allpass 908 + mod (-0.7) -> delay 4217 -> damping LP -> *decay -> allpass 2656 (0.5) -> delay 3163
    each tank's end, times decay, feeds the other tank's input

    outL = 0.6*( R4217[266] + R4217[2974] - R2656[1913] + R3163[1996] - L4453[1990] - L1800[187] - L3720[1066] )
    outR = 0.6*( L4453[353] + L4453[3627] - L1800[1228] + L3720[2673] - R4217[2111] - R2656[335] - R3163[121] )

Defaults: input diffusion 0.75/0.625 and bandwidth 0.9995 [REPORTED S19]; decay 0.5, damping 0.0005, excursion about 16 samples [MEMORY]. The JS port uses bandwidth 0.9999 and damping 0.005, which is evidence that ports drift: do not treat any as canonical. Citation: J. Dattorro, "Effect Design Part 1", JAES 45(9) 660-684, 1997.

**Pitfalls.** Use allpass or cubic interpolation on the modulated 672/908 taps; linear interpolation darkens the tail. Decay diffuser 2 is often tied to decay: clamp(decay + 0.15, 0.25, 0.5) [MEMORY].
**TEST D1.** Impulse response at fs = 29,761 Hz with modulation off matches a stored reference vector to 1e-6.
**TEST D2.** T60 changes by less than 3 % between 44.1, 48, 96 and 192 kHz.
**TEST D3.** Correlation of L and R tails below 0.3 in magnitude.

---

## 10. Compressor

Gain computer in dB (T threshold, R ratio, W knee) [MEMORY of Giannoulis, Massberg, Reiss, JAES 60(6) 399-408, 2012; continuity measured]:

    2(x-T) < -W    : y = x
    |2(x-T)| <= W  : y = x + (1/R - 1)(x - T + W/2)^2/(2W)
    2(x-T) > W     : y = T + (x-T)/R
    gain dB = y - x + makeup;  soft-knee gain at x = T is exactly (1/R-1) W/8

Paper's recommendation: feed-forward, side chain in the log domain, smooth detector *after* the gain computer [REPORTED]. Detectors, on gain reduction xL >= 0, alpha = exp(-1/(tau fs)):

    branching:         y = a*y + (1-a)*xL,  a = aA if xL > y else aR
    smooth decoupled:  y1 = max(xL, aR*y1 + (1-aR)*xL);   y = aA*y + (1-aA)*y1

Measured, attack 10 ms, release 100 ms, 12 dB step [VERIFIED (measured)]: branching 10.00/100.0 ms to 63 %; smooth decoupled 10.00/**110.5 ms**, because the attack pole is in series with release. A test that expects exactly 100 ms will fail the correct algorithm.

- **Auto release**: two release poles in parallel, program dependent, as on SSL's Auto position. SSL-type values: ratio 2/4/10, attack 0.1-30 ms, release 0.1/0.3/0.6/1.2 s/Auto [VERIFIED S20, arXiv 2606.18573].
- **Test the gain trajectory, not the output waveform**; that paper's static-curve probe is a 1 kHz ramp, -48 to 0 dB at 1.6 dB/s [VERIFIED S20].
- **Linking**: max of both channels' GR for full link; blend per-channel and linked GR for partial.

**Pitfalls.** Detecting in linear then smoothing makes release level-dependent. Define tau = 63 % in the manual; some vendors use 10-90 %. Attack under 1 ms on bass modulates the waveform: aliasing and distortion, so oversample or add lookahead.
**TEST C1.** Static curve within 0.1 dB at T-20, T-W/2, T, T+W/2, T+20.
**TEST C2.** Attack within 5 %; release within 15 % (decoupled) or 5 % (branching).
**TEST C3.** Knee slope step < 0.01 per 0.01 dB (measured 0.0013 at W = 6).
**TEST C4.** R = 1: null < -140 dB.

**License trap.** Faust `peak_compression_gain_*`, `RMS_*`, `FFcompressor_*`, `limiter_lad_*`, `expander_*` and chowdsp_compressor are GPL-3. `compressor_mono` and `limiter_1176_R4` in the same faust file are STK-4.3 (MIT-style) [VERIFIED S4, S21].

### 10.1 Optical (LA-2A style)
Attack about 10 ms; release 0.06 s for the first 50 %, then 0.5-5 s to full [REPORTED S22]; other secondary sources say 1-15 s (conflict, UNKNOWN). Model: smooth-decoupled with two parallel release states, y = 0.5*fast(60 ms) + 0.5*slow(0.5-5 s), slow tau growing with how long and how deep the gain reduction has been; ratio about 3-4 with a wide knee (W = 10-20 dB); feedback topology [model is a design suggestion, MEMORY].
**TEST OP1.** After a 1 s burst at 10 dB GR, 50 % recovery in 40-90 ms; after a 10 s burst the full-recovery time is at least twice as long.

### 10.2 FET (1176 style)
Attack 20-800 us, release 50 ms-1.1 s, ratios 4/8/12/20 [REPORTED]. Feedback: the detector reads the *output*. Needs either a one-sample delay at 4x or more, or a closed-form static curve plus feed-forward ballistics. The hardware knobs run backwards (clockwise = faster): display times. "All buttons": ratio about 12-20 with an overshoot plateau and extra bias distortion [MEMORY].
**TEST FE1.** 20 us setting at 4x OS: 63 % of GR in at most 60 us, and no output sample above 1.5x steady-state after 1 ms.

Name products generically ("Opto", "FET"): the originals are trademarks.

---

## 11. Lookahead true-peak limiter

    p[n]  = max over 4x (or 8x) interpolated |x|, linked across channels
    r[n]  = min(1, c/p[n])
    m[n]  = min(r[n-L+1 .. n])          (monotonic deque, O(1) amortised)
    s[n]  = FIR smoother of length L, non-negative, summing to 1, over m
    y[n]  = x[n-(L-1)] * s[n]

**Guarantee**: every m inside the smoothing window contains the peak's gain, so |y| <= c exactly. Measured with L = 96: white noise plus spikes at 4x full scale gives max |y| = 1.0 [VERIFIED (measured)]. Cascade two or three box filters (total length L) for a smoother gain curve; add a release (one-pole in dB, only allowed to rise slowly) *before* the FIR so the guarantee survives.

**BS.1770 annex 2 interpolator** (48 taps, 4 phases) [REPORTED: from twl (MIT) S23, first phase matched to an ITU excerpt]:

    ph0 = [ 0.001708984375, 0.010986328125,-0.0196533203125, 0.033203125,-0.0594482421875, 0.1373291015625,
            0.97216796875,-0.102294921875, 0.047607421875,-0.026611328125, 0.014892578125,-0.00830078125]
    ph1 = [-0.0291748046875, 0.029296875,-0.0517578125, 0.089111328125,-0.16650390625, 0.465087890625,
            0.77978515625,-0.2003173828125, 0.1015625,-0.0582275390625, 0.0330810546875,-0.0189208984375]
    ph2 = reverse(ph1);  ph3 = reverse(ph0)

Measured: about -0.1 dB gain at 1 k, 15 k and 20 kHz. Worst-case under-read of an *ideal* Mx peak meter is cos(pi f/(fs M)): at 20 kHz/48 kHz, 2x 2.01 dB, **4x 0.47 dB**, 8x 0.12 dB, 16x 0.03 dB [VERIFIED (measured)].

**Pitfalls.** Limiting the 1x signal from a 4x envelope does not fully bound the reconstructed peak, because gain modulation creates new inter-sample peaks: verify the output with an 8x or 16x meter, and trim or iterate. Below 48 kHz host rates cascade so the detector runs at 192 kHz or more.
**TEST TP1.** 10 s of clipped noise and square waves at +12 dB: output at most ceiling +0.05 dB on an independent 16x meter.
**TEST TP2.** Sample-peak mode: max |y| <= ceiling exactly, in f64.
**TEST TP3.** Below threshold: null against dry delayed by the reported latency.

---

## 12. LUFS, LRA, true-peak metering

### 12.1 K-weighting, valid at any sample rate [VERIFIED S24 libebur128 (MIT), S23]

    shelf: f0=1681.974450955533, G=3.999843853973347 dB, Q=0.7071752369554196
      K=tan(pi f0/fs); Vh=10^(G/20); Vb=Vh^0.4996667741545416; a0=1+K/Q+K^2
      b=[Vh+Vb K/Q+K^2, 2(K^2-Vh), Vh-Vb K/Q+K^2]/a0;  a=[1, 2(K^2-1)/a0, (1-K/Q+K^2)/a0]
    high-pass: f0=38.13547087602444, Q=0.5003270373238773
      b=[1,-2,1] (not normalised);  a=[1, 2(K^2-1)/d, (1-K/Q+K^2)/d],  d=1+K/Q+K^2

Unit-test values at 48 kHz [VERIFIED (measured)]:

    shelf b = 1.53512485958697, -2.69169618940638, 1.19839281085285;  a = -1.69065929318241, 0.73248077421585
    hp    a = -1.99004745483398, 0.99007225036621

    L = -0.691 + 10 log10( sum_ch G_ch * mean(y^2) ),   G = 1 for L/R/C, 10^0.15 (about 1.41) for surrounds, LFE excluded

Momentary 400 ms, short-term 3 s. Integrated: 400 ms blocks, 75 % overlap; absolute gate -70 LUFS; relative gate -10 LU below the mean of the surviving blocks. LRA: 3 s windows at 10 Hz or better, gates -70 LUFS and **-20 LU**, then the 95th minus the 10th percentile [VERIFIED S23, S24].

### 12.2 Test vectors

Synthesis rules: 1 kHz sine, stereo in phase, level = *peak dBFS per channel* [VERIFIED as test code in S23, S24, S25; EBU documents not read]. Tolerance +/-0.1 LU.

| Tech 3341 case | Signal | Expect |
|---|---|---|
| 1 | 20 s at -23 | I = M = S = -23.0 |
| 2 | 20 s at -33 | -33.0 |
| 3 | 10 s -36, 60 s -23, 10 s -36 | I -23.0 |
| 4 | 10 s -72, 10 s -36, 60 s -23, 10 s -36, 10 s -72 | I -23.0 |
| 5 | 20 s -26, 20.1 s -20, 20 s -26 | I -23.0 |
| 6 | 5.0, 20 s: L/R -28, C -24, Ls/Rs -30 | I -23.0 |
| 7, 8 | authentic programme (files needed) | I -23.0 |
| 9 | 5 x (1.34 s -20, 1.66 s -30) | S -23.0, constant after 3 s |
| 10 | 20 files: (i-1)*0.15 s silence, 3 s -23, 1 s silence | max S -23.0 |
| 11 | 20 segments, i = 0..19, 6 s each: i*0.15 s silence, 3 s at -38+i, then 3 - i*0.15 s silence | max S -38 to -19 |
| 12 | 25 x (0.18 s -20, 0.22 s -30) | M -23.0 |
| 13 | 20 files: (i-1)*0.02 s silence, 0.4 s -23, 1 s silence | max M -23.0 |
| 14 | 20 segments, i = 0..19, 0.8 s each: i*0.02 s silence, 0.4 s at -38+i, then 0.4 - i*0.02 s silence | max M -38 to -19 |
| 15 | sine fs/4, 0 deg, amplitude 0.50 | -6.0 dBTP, +0.2/-0.4 |
| 16 | fs/4, 45 deg, 0.50 | -6.0 |
| 17 | fs/6, 60 deg, 0.50 | -6.0 |
| 18 | fs/8, 67.5 deg, 0.50 | -6.0 |
| 19 | fs/4, 45 deg, 1.41 | +3.0 |
| 20-23 | fs/6 tone at 0.5 holding one fs/4 period at 1.0, made at 4fs, decimated at offsets 0-3 | 0.0 |

CORRECTED: cases 11 and 14 omitted the trailing silence that pads every segment to a fixed length (checked in libebur128 `test_signals.cpp` and sdroege/ebur128 `reference_tests.rs`). Without it the segment starts drift from the reference signal; the effect on the readings was not measured. The EBU document itself was still not readable.

| Tech 3342 case (+/-1 LU) | 20 s segments | LRA |
|---|---|---|
| 1 | -20, -30 | 10 |
| 2 | -20, -15 | 5 |
| 3 | -40, -20 | 20 |
| 4 | -50, -35, -20, -35, -50 | 15 |
| 5, 6 | authentic programme | 5, 15 |

Plus calibration: 1 kHz stereo at -18 dBFS reads -18.0.

### 12.3 What my clean-room meter read [VERIFIED (measured)]

- 997 Hz, -23 dBFS stereo: -22.997 (44.1 k), **-23.000 (48 k)**, -23.017 (96 k), -23.027 (192 k). The same tone in one channel only: -26.01.
- Cases 3/4/5/6: -23.014, -23.014, -22.979, -23.014. LRA 1-4: 10.00, 5.00, 20.00, 15.00.
- True peak with the annex table, cases 15-19: -6.217, -5.976, -6.313, -6.026, +3.029. All pass, but **case 17 is only 0.09 dB inside the limit**.

**Pitfalls.** Reusing the 48 kHz coefficient table at 44.1 kHz is the commonest bug. An RBJ shelf with the same f0/G/Q is wrong by about 5e-2 per coefficient [VERIFIED S23 comment]. Case 13 needs momentary evaluated about every 10 ms: a 100 ms grid reads about 0.2 LU low. "0 dBFS sine = -3.01 LUFS" is per single channel. EBU test files may not be redistributable [REPORTED]: synthesise.

**Use directly:** Rust crate `ebur128` (MIT, sdroege) for production, and our own meter as an independent cross-check in tests.
**TEST M1.** All synthetic cases above, at 44.1/48/96/192 kHz.
**TEST M2.** Reset, then block sizes 1, 17, 512, 8192 give identical integrated values.

---

## 13. Transient shaper

Two envelope followers on the same signal, the second with slower attack; drive gain from their difference; the same idea with two releases for sustain. No threshold, so it behaves the same at all levels [REPORTED S26, SPL manual excerpt]. Do it in dB, where the difference is a ratio:

    dA = 20 log10((fast+e)/(slowA+e));   dS = 20 log10((slowR+e)/(fast+e))
    gain dB = clamp(attack*dA + sustain*dS, -24, +24), then 0.5-1 ms smoothing

Start: fast 1 ms / 50 ms; slow attack 20 ms / 50 ms; slow release 1 ms / 300 ms [design suggestion]. Measured for a 200 Hz decaying burst [VERIFIED (measured)]: dA peaks at 25.8 dB at 0 dBFS and 24.9 dB at -40 dBFS, and is 0.34 dB at 300 ms. So a raw control range of +/-1 is about 25 dB: scale it.

Patent status of the "Differential Envelope" idea: UNKNOWN (search found the trademark, no number). Do not use SPL's names.
**TEST T1.** Same input at 0 and -40 dBFS: gain curves within 1.5 dB.
**TEST T2.** Steady 100 Hz sine: gain ripple < 0.3 dB peak to peak at full setting. This is where naive versions fail, since a fast follower tracks the waveform: use max(|x|, |Hilbert x|) or a short peak-hold.
**TEST T3.** Knobs at zero: bit-exact.

---

## 14. Phase vocoder, time and pitch

    STFT: Hann analysis and synthesis, hop N/4: sum of w^2 = 1.5 exactly (divide by it); hop N/2 is NOT constant (67 % ripple)
    inst. freq: dphi = princarg(phi[m,k] - phi[m-1,k] - 2 pi k Ha/N);  w = 2 pi k/N + dphi/Ha
    synthesis:  psi[m,k] = psi[m-1,k] + Hs*w

[COLA numbers VERIFIED (measured); equations MEMORY.]

- **Best published recipe: phase gradient heap integration, "Phase Vocoder Done Right"** [VERIFIED S27, arXiv 2202.07382]: compute time and frequency phase derivatives; seed a max-heap with the previous frame's bins; pop the loudest; propagate phase in time or to neighbouring bins by trapezoidal integration; bins below 1e-6 of the maximum get random phase. Settings read: 4092-sample Hann in an 8192 FFT, synthesis hop 1024 at 44.1 kHz, analysis hop 1024/alpha; one frame of lookahead (a causal variant exists). Weaker on monophonic voice: use PSOLA there. The authors' reference code is GPL-3: **implement from the paper only**.
- **License-safe production option**: signalsmith-stretch (MIT, C++11) [VERIFIED S28]: multi-octave pitch shifts, best between 0.75x and 1.5x stretch, "tonality limit" non-linear frequency map (8 kHz suggested), separate input and output latencies, `splitComputation` to spread the FFT load.
- **Simple delay-line pitch shift**: two crossfading read heads moving at (1-ratio), window 30-60 ms, splice at the best correlation. Cheap, granular character.

**Pitfalls.** Phasiness from loss of vertical coherence. Transients smear: reset phases on onset. Stereo: derive the phase advance from the louder channel and apply it to both. The FFT burst breaks small buffers: split the work or use a worker thread, and report latency.
**TEST P1.** 440 Hz +12 st: 880 Hz within 1 cent, spurs < -60 dB.
**TEST P2.** alpha = 1: null < -100 dB after latency compensation.
**TEST P3.** Click train stretched 1.5x: peak at least 50 % of input peak with onset reset on.

---

## 15. Spectral freeze, denoise

- **Freeze**: hold |X| from one frame (better: a median of 3-5) and keep advancing phase at the *measured* instantaneous frequency. Holding phase too gives a buzz at the hop rate. A small random phase walk removes static beating. Crossfade frames on entry [MEMORY].
- **Denoise**: noise PSD from a learn button or minimum statistics; decision-directed a-priori SNR

      gamma = |X|^2/N;  xi = 0.98*(G_prev^2 * gamma_prev) + 0.02*max(gamma-1, 0);  G = max(xi/(1+xi), floor)

  floor -12 to -18 dB. The 0.98 smoothing is what suppresses "musical noise" (Ephraim & Malah 1984) [MEMORY]. For speech, RNNoise (BSD) runs a small GRU over band gains at 48 kHz [VERIFIED licence S29].
- **Spectral gate / morph / blur**: same STFT frame; 4x overlap minimum, 8x for strong gain changes.

**TEST S1.** All gains at 1: null < -120 dB.
**TEST S2.** Freeze a 440 Hz sine 10 s: level +/-0.2 dB, pitch within 1 cent, hop-rate sidebands < -60 dB.
**TEST S3.** Pink noise at -40 dBFS plus -20 dBFS tone: noise down at least 12 dB, tone changed by less than 0.5 dB.

---

## 16. Granular

- Pool of fixed grains (64-128), no allocation. Grain = start position, rate, phase, window, pan. Schedule onsets with sub-sample offsets, or a dense stream carries the block rate.
- Window: Hann for smooth; Tukey (taper 0.1-1) for a "shape" control. A gen~-friendly envelope: triangle through a power, or sin^2.
- Level: correlated grains sum as overlap (divide by it), uncorrelated grains as sqrt(overlap). Interpolate the exponent with position spray [MEMORY].
- Read with 4-point Hermite; band-limit when rate > 1.5 (mipmapped buffer) or it aliases.
- Freeze: stop the write head and keep grains at least one grain length from it.
- MIT reference: Mutable Clouds DSP in pichenettes/eurorack (STM32 code MIT; AVR projects in the same repo are GPL-3) [VERIFIED S30].

**TEST G1.** Density 4, zero spray, rate 1, sine input: output level +/-0.1 dB and no sidebands above -80 dB at the grain rate.
**TEST G2.** Density 1 to 128: RMS moves less than 2 dB with full spray.
**TEST G3.** 128 grains: zero allocations on the audio thread, checked with an allocation guard.

---

## 17. Tape: hysteresis, loss, wow and flutter

Equations read in the LaTeX source of Chowdhury's DAFx-19 paper, kept in the AnalogTapeModel repo [VERIFIED S31]. **The repo is GPL-3: read, do not copy.** Implement from the equations.

Jiles-Atherton:

    Q = (H + alpha M)/a;   L(x) = coth x - 1/x  (x/3 near 0);  L'(x) = 1/x^2 - coth^2 x + 1  (1/3 near 0)
    dM/dt = [ (1-c) dM_ (Ms L(Q) - M) / ((1-c) dS k - alpha(Ms L(Q) - M)) * H'  +  c (Ms/a) H' L'(Q) ]
            / ( 1 - c alpha (Ms/a) L'(Q) )
    dS = sign(H');   dM_ = 1 if sign(dS) = sign(Ms L(Q) - M), else 0

Constants (ferric oxide): Ms = 3.5e5 A/m, a = 22 kA/m, k = 27 kA/m, c = 0.17, alpha = 1.6e-3. The paper runs RK4 at 16x with 55 kHz bias; without oversampling it is unstable at Nyquist.

Playback loss, wavenumber k = 2 pi f/v (v tape speed, d spacing, delta thickness, g gap):

    H(f) = e^(-kd) * (1 - e^(-k delta))/(k delta) * sin(kg/2)/(kg/2)

Computed loss in dB with delta = 35 um, g = 5 um, d = 1 um [VERIFIED (measured)]:

| Speed | 1 kHz | 10 kHz | 16 kHz |
|---|---|---|---|
| 30 ips | -1.3 | -10.5 | -14.7 |
| 15 ips | -2.5 | -16.9 | -22.2 |
| 7.5 ips | -4.8 | -25.1 | -32.6 |
| 3.75 ips | -8.8 | -37.4 | -55.3 |

With d = 20 um (the paper's upper value) 15 ips loses 44 dB at 10 kHz: far too dark. Real machines equalise this (NAB/IEC). Normalise the curve and expose only the difference; default d near 0-1 um.

Wow and flutter = modulated delay. For peak pitch deviation c cents at rate f, delay amplitude A = (2^(c/1200) - 1)/(2 pi f) seconds: 5 cents at 0.5 Hz = 0.921 ms; 3 cents at 6 Hz = 0.046 ms [derived, computed]. Use 2-3 sines plus band-limited noise; share the modulator between L and R with a tiny offset.

**Pitfalls.** Mapping LFO to delay amplitude directly makes depth in cents scale with rate. L(x) needs the Taylor branch at |x| < 1e-3 or so. Cheap alternative for gen~: biased tanh ADAA + loss EQ + head-bump bell (40-100 Hz).
**TEST TA1.** 1 kHz at +/-5 cents wow: demodulated deviation 5.0 +/- 0.3 cents.
**TEST TA2.** Hysteresis with 20 Hz, 100 Hz, 1 kHz at 3 levels: finite, closed loop, zero mean within 1e-3.
**TEST TA3.** 3rd-harmonic level rises monotonically with drive.

---

## 18. BBD, chorus, ensemble

Method: Holters & Parker, "A Combined Model for a Bucket Brigade Device and its Input and Output Filters", DAFx-18 [REPORTED, paper not read]; implementation read in jpcima/bbd-delay-experimental, **Boost BSL-1.0** [VERIFIED S32]. The continuous-time anti-alias filters are split into first-order modes evaluated exactly at clock ticks, so the clock can slide freely with no oversampling.

    per mode m: pole P_m, residue R_m;  Pd = exp(Ts P)
    input  gain at a tick, fractional time d:  Gin  = Ts R Pd^d
    output gain:                               Gout = (R/P) Pd^(1-d);   direct term H0 = -sum R/P
    write on even clock ticks, read on odd;    delay = N/(2 fclk)

Juno-60 filter modes (rad/s) [VERIFIED S32]:

    in : R = 251589, -130428 -/+ 4165j, 4634 -/+ 22873j ;  P = -46580, -55482 +/- 25082j, -26292 -/+ 59437j
    out: R = 5092, 11256 -/+ 99566j, -13802 -/+ 24606j ;   P = -176261, -51468 +/- 21437j, -26276 -/+ 59699j

(upper signs pair together.) Evaluated here [VERIFIED (measured)]: input DC -0.29 dB, -3 dB at 6.5 kHz, -33.5 dB at 20 kHz; output DC -0.78 dB, -3 dB at 8.8 kHz.

Juno-60 chorus [VERIFIED S33, pendragon-andyh/Juno60, MIT, measurements by its author]: triangle LFO, right channel inverted; I 0.513 Hz, II 0.863 Hz, delay 1.66-5.35 ms; I+II 9.75 Hz, 3.3-3.7 ms, mono; 256 stages, no compander. 1.66 ms implies a 77 kHz clock, 5.35 ms implies 24 kHz.

**String ensemble** [MEMORY]: three delay lines, LFO phases 0/120/240 degrees, sum of a slow (about 0.6 Hz) and a fast (about 6 Hz) sine per line.
**Pitfalls.** Modulating *clock* is not the same as modulating *delay*: the pitch curve differs (each bucket sees the average clock over its transit). Digital chorus with linear interpolation gives the wrong treble modulation: -2.0 dB at 10 kHz at half-sample positions.
**TEST B1.** Fixed clock: impulse peak at N/(2 fclk) plus filter group delay, within 0.05 ms.
**TEST B2.** At a 24 kHz clock, a 9 kHz tone has images at 15 kHz: they must exist, with level within 1 dB of the model's reference.
**TEST B3.** Chorus I: L+R mono sum has no static comb notch deeper than 12 dB averaged over one LFO cycle.

---

## 19. Phaser

First-order TPT allpass: g = tan(pi fc/fs); v = (x - s) g/(1+g); lp = v + s; s = lp + v; ap = 2 lp - x. Each stage has phase -2 atan(f/fc) (after the sign). N equal stages mixed 50/50 with dry give N/2 notches; for 4 stages they sit at **0.414 fc and 2.414 fc** [derived; computed 414.7 and 2397.8 Hz for fc = 1 kHz at 48 kHz, over 95 dB deep].

Phase 90 (1974) facts [VERIFIED S4 `mxrPhase90`, MIT]: 4 stages, C = 47 nF, R = 24k parallel with a 2N5952 JFET (Vp = -2.021 V, Idss = 5.367 mA), LFO an asymmetric triangle (65 % rising), 0.1-10 Hz; the sweep is signal dependent because each JFET sees the audio. Basis: Giampiccolo et al. DAFx-24.

**Pitfalls.** Sweep fc in log frequency. Direct-form allpass coefficients clicked at signal rate misbehave: use the TPT form. Feedback needs the zero-delay solution (chain gain is linear in input: y = G x + S) or tuning shifts.
**TEST PH1.** fc = 1 kHz, 4 stages, 48 kHz: notches at 414.7 and 2397.8 Hz within 1 %, depth over 40 dB.
**TEST PH2.** Feedback 0.9, sweep 0.1-20 kHz at 10 Hz: finite, |out| < 20.

---

## 20. Ring modulation, frequency shift, Hilbert

    I, Q = quadrature pair;   up = I cos(wt) - Q sin(wt);   down = I cos(wt) + Q sin(wt)

Allpass section for the pair: (c - z^-2)/(1 - c z^-2). Branch A = z^-1 * product, branch B = product.

**Niemitalo 8-section pair** (values as c = a^2, read from cycfi/q, MIT) [VERIFIED S34]:

    A: 0.47940086558884, 0.8762184935393101, 0.976597589508199, 0.997499255935549  (then z^-1)
    B: 0.161758498367701, 0.733028932341491, 0.945349700329113, 0.990599156684529

Measured image rejection at 48 kHz: 36.9 dB from 20 Hz, 44.2 dB from 40 Hz to 20 kHz.

**16-section pair, 79.7 dB from 20 Hz to 23.98 kHz at 48 kHz** (computed with section 5.1, tb = 20/48000) [VERIFIED (measured)]:

    even index (branch 1):            0.0568785014, 0.3878480838, 0.7029725768, 0.8755201088, 0.9510265108, 0.9812720204, 0.9930811051, 0.9979181611
    odd index (branch 2, extra z^-1): 0.2036846025, 0.5623332158, 0.8054542211, 0.9215420013, 0.9696316458, 0.9885331300, 0.9959804394, 0.9993569783

Regenerate for other sample rates. Print more digits in production.

**Signalsmith hilbert-iir** (0BSD, single header): 12 complex poles in parallel, produces the analytic signal and band-limits below Nyquist [VERIFIED S35]. My evaluation of its coefficients at 48 kHz: negative-frequency rejection 54.5 dB over 100 Hz-15 kHz, 35.2 dB over 50 Hz-18 kHz, 19.1 dB over 20 Hz-20 kHz; gain 5.63-6.13 dB in band with its default gain of 2. The built-in high-end roll-off is a benefit for *up*-shifting, because it limits aliasing.

**Pitfalls.** The pair is phase-matched to each other, not to dry: dry/wet mixing combs. Ring mod of f1, f2 needs headroom to f1 + f2: 2x oversampling. Feedback with a small shift gives barber-pole effects: put a DC blocker and soft clip in the loop.
**TEST HI1.** 1 kHz shifted +100 Hz: 1100 Hz present, 900 Hz image < -70 dB.
**TEST HI2.** Shift of 0 Hz: magnitude flat within 0.05 dB, 20 Hz to 20 kHz.

---

## 21. Karplus-Strong and modal

    loop:  y[n] = x[n] + rho * LP( frac_delay( y[n-D] ) )
    D + frac = fs/f0 - phase_delay_LP(f0)          (0.5 sample for (1+z^-1)/2)
    allpass (first-order Thiran):  y = C a + a1 - C y1,   C = (1-d)/(1+d),  d in [0.5, 1.5)
    exact at f0:  C = sin((1-d) w0/2)/sin((1+d) w0/2),   w0 = 2 pi f0/fs
    T60 at f0:    rho = 10^(-3/(f0 T60)) / |LP(f0)|

STK `Plucked`/`DelayA` use the same scheme: delay = fs/f minus loop-filter phase delay, and d kept in 0.5-1.5 [VERIFIED S36].

Measured tuning error in cents, 48 kHz [VERIFIED (measured)]:

| f0 | rounded delay | Thiran | exact allpass | linear |
|---|---|---|---|---|
| 440 | -6.49 | 0.01 | 0.01 | 0.01 |
| 1760 | -14.4 | -0.08 | -0.01 | -0.06 |
| 4186 | -5.1 | -0.37 | -0.12 | -0.38 |

Linear interpolation tunes well but damps the string (-2 dB at 10 kHz *per pass* at half-sample positions). Allpass is lossless but clicks when d jumps: ramp, or crossfade for bends; use Lagrange-3 or Hermite for continuous vibrato (measured -0.53 dB at 10 kHz, half-sample).

Extensions: pick position = comb 1 - z^-(beta P); stiffness = allpass chain in the loop (re-solve tuning after adding its phase delay); body = short modal bank.

**Modal**:

    r = exp(-1/(tau fs));  y = 2 r cos(w) y1 - r^2 y2 + r sin(w) x        (T60 = 6.91 tau)

Measured decay ratio over one tau: 0.36806 against 1/e = 0.36788. Prefer SVF band-passes when modes are modulated, as Rings does (MIT): up to 64 modes, partial k stretched by a running factor, frequency capped at 0.49, higher modes given lower Q [VERIFIED S30].

Mode ratios [MEMORY]: free-free bar 1 : 2.756 : 5.404 : 8.933; ideal membrane 1 : 1.594 : 2.136 : 2.296 : 2.653; stiff string f_k = k f0 sqrt(1 + B k^2).

**TEST K1.** f0 within 1 cent, E2 to C8, at 44.1/48/96 kHz.
**TEST K2.** T60 at f0 within 5 % of set value.
**TEST MO1.** Each mode within 0.1 % in frequency and 2 % in T60; 64 modes under the CPU budget.

---

## 22. FM operators

    y = A sin(phase + I m(t))   (this is phase modulation);  sidebands fc +/- n fm with amplitudes |J_n(I)|

Measured for fc 1000, fm 200, I = 2 [VERIFIED (measured)]: 0.223891, 0.576725, 0.352834, 0.128943, matching J0..J3 to 6 digits. Bandwidth about 2(I+1) fm (Carson).

DX7-type behaviour from google/music-synthesizer-for-android (Apache-2.0) [VERIFIED S37]: log-domain levels in about 0.0235 dB steps; total = 64*level + 32*outlevel; output level at or above 20 maps to 28 + l; decay rate 0.2819 * 2^(floor(qrate/4)) * (1 + 0.25 (qrate mod 4)) dB/s with qrate = (rate*41) >> 6; attack is exponential-like and starts by jumping to a floor. Feedback uses the average of the last two outputs, which prevents hunting.

**Pitfalls.** High I at high notes aliases: 2x-4x OS plus key-scaling of I. Keep phase in a u32 accumulator: free wrap and exact long-term tuning. Smooth A and I per sample.
**TEST FM1.** Sidebands match Bessel within 0.05 dB for n <= I+2.
**TEST FM2.** Feedback at maximum: no oscillation at fs/2 (energy there < -60 dB).
**TEST FM3.** 1 h of a 440 Hz note: phase error < 1e-6 cycles at f64, or the exact u32 prediction.

---

## 23. 808 and 909 drums

Primary literature: Werner, Abel, Smith, "A Physically-Informed, Circuit-Bendable, Digital Model of the Roland TR-808 Bass Drum Circuit", DAFx-14; "The TR-808 Cymbal", ICMC/SMC 2014 [REPORTED, existence and abstracts only; PDFs unreachable].

**808 kick topology** [REPORTED]: trigger/accent logic, pulse shaper, **bridged-T network in an op-amp feedback path** (decaying resonator, decay set by a feedback buffer), an envelope that briefly retunes the network, a retriggering pulse, tone low-pass, level. Hats and cymbal: six Schmitt-trigger square oscillators on one HD14584, then band-pass and envelopes. Published oscillator frequencies conflict between secondary summaries (205-1150 Hz against 254-627 Hz): UNKNOWN, read the paper.

**Permissive parameter set** (Plaits/DaisySP, MIT, an interpretation, not a circuit measurement) [VERIFIED S6, S30]:

- *Kick*: 1 ms trigger pulse, height 3 + 7*accent; pulse decay 0.2 ms; pulse LP 0.1 ms; FM pulse 6 ms; retrigger pulse 50 ms; attack FM 1.7x, self FM 0.08x; resonator Q = 1500 * 2^(decay*80/12) (their units); diode shaping 0.7 * 2x/(1+|2x|) for x < 0; tone LP at 4 f0 * 2^(tone*108/12).
- *Snare*: five modes at 1.00, 2.00, 3.18, 4.16, 5.62; filtered noise with its own envelope.
- *Hat*: six squares at ratios 1, 1.304, 1.466, 1.787, 1.932, 2.536 from a nominal 414 Hz; band-pass, VCA, high-pass.

**909 kick** [REPORTED S38]: VCO + VCA + envelopes, triangle core, *separate* attack and body circuits. Build: triangle, soft shaper (tanh or a diode curve) to near-sine, pitch envelope (about 2-5x, 20-60 ms), VCA decay, plus a click path of short pulse and filtered noise. 909 snare (two VCOs plus LFSR noise through high- and low-pass) is MEMORY. No open circuit paper on the 909 was found. 909 hats and cymbals are ROM samples: **do not ship Roland samples**; synthesise or record our own.

**Pitfalls.** Six naive squares alias heavily: polyBLEP at 2x. Never reset the hat oscillators on trigger (free running is the character). Kick phase must be deterministic for layering: offer "reset" and "free".
**TEST DR1.** Kick: settled pitch within 1 % of f0; T60 monotonic in decay.
**TEST DR2.** Two identical triggers with reset on: bit-exact.
**TEST DR3.** Retrigger during the tail: no sample step above 0.1 FS other than the designed click.

---

## 24. Vocoder, PSOLA, pitch detection

**Channel vocoder** [MEMORY]: 16-40 bands, log or Bark spaced 80 Hz-12 kHz, 4th-order band-pass (two cascaded SVFs) on modulator and carrier; envelope attack 1-5 ms, release 10-30 ms, proportional to 1/bandwidth; add noise or high-passed modulator above 6 kHz for sibilance. Formant shift = offset the band mapping. TEST V1: pink modulator with white carrier follows the modulator spectrum within 2 dB per band. TEST V2: silent modulator gives < -90 dBFS.

**YIN** [VERIFIED S39 code, MIT; measured]:

    d(tau)  = sum_{j<W} (x[j] - x[j+tau])^2
    d'(tau) = d(tau) * tau / sum_{i=1..tau} d(i),   d'(0) = 1
    pick the first tau with d' < 0.1-0.15, walk down to the local minimum, refine with a parabola on d (not d')

The sevagh/pitch-detection port uses r[0] + r[1] - 2 r[tau], a shortcut for the energy terms: do not copy it; compute the windowed energies by running sums, and the correlation by FFT.

Measured, W = 2048, harmonic tones [VERIFIED (measured)]: at most 0.13 cents from 55 to 988 Hz, but **1.9-3.1 cents sharp at 1975 Hz**; with 20 dB SNR about 1 cent up to 1 kHz. Upsample 2x, or use better interpolation, above 1 kHz. Minimum latency is about two periods of the lowest note: 25 ms at 80 Hz.

**PSOLA** [MEMORY]: pitch marks one per period (energy peaks near the YIN period), Hann grains two periods long centred on marks, re-placed at period/ratio, repeating or dropping grains to keep duration. Formants stay put; resample each grain to move them. Works for about +/-7 semitones on clean monophonic input; needs a voiced/unvoiced switch. WORLD (BSD-style) is a heavier vocoder option [licence partly read S40]; TarsosDSP is GPL-3.

**TEST Y1.** 55-1000 Hz harmonic tones: within 1 cent; white noise reported as unvoiced at least 95 % of frames.
**TEST Y2.** Missing-fundamental tone (harmonics 2-6 of 110 Hz): reads 110 Hz.
**TEST PS1.** Synthetic vowel +5 st: f0 within 3 cents, first two formants moved by less than 3 %.

---

## 25. Licence register

Read from LICENSE files or file headers in shallow clones, 2026-12-27 [VERIFIED].

### Safe to port, with attribution in NOTICE

| Project | Licence | Use for |
|---|---|---|
| sdroege/ebur128 (Rust), jiixyj/libebur128 | MIT | loudness, test signals |
| twwalsh/loudness (twl, Rust) | MIT | independent BS.1770, true-peak table |
| electro-smith/DaisySP | MIT | drums, ladder, general |
| pichenettes/eurorack, **STM32 code only** | MIT | Plaits, Rings, Clouds. "Mutable Instruments" is a trademark: do not use the name |
| Signalsmith dsp, stretch, basics | MIT | matched biquads, windows, delay, stretch |
| Signalsmith hilbert-iir | 0BSD | frequency shifter |
| jatinchowdhury18/ADAA | BSD-3 | waveshaping |
| cycfi/q | MIT | Hilbert, pitch |
| martinfinke/PolyBLEP | zlib-style | oscillators |
| avaneev/r8brain-free-src; HEnquist/rubato | MIT; MIT/Apache-2.0 | resampling |
| SamiPerttu/fundsp | MIT/Apache-2.0 | Rust DSP reference |
| thestk/stk | MIT-style | physical models |
| unevens/hiir | WTFPL | halfband design |
| google msfa | Apache-2.0 | FM |
| jpcima/bbd-delay-experimental | BSL-1.0 | BBD |
| el-visio/dattorro-verb; khoin/DattorroReverbNode | MIT; public domain | plate |
| airwindows | MIT | console and tape ideas |
| pendragon-andyh/Juno60 | MIT | chorus measurements |
| pyloudnorm | MIT | cross-check |
| ddiakopoulos/MoogLadders | Unlicense, collection: check each file | ladder comparison |
| sevagh/pitch-detection | MIT | pitch comparison |
| JoepVanlier/JSFX | MIT | effect ideas |
| xiph/rnnoise | BSD-style | speech denoise |

### Mixed: check the function or module, not the repo

- **faustlibraries**: per-function `declare ... license`. MIT: matched biquads, svfDecramped, lowpassLadder4, mxrPhase90, jpverb, greyhole, sinarctan. STK-4.3: moogLadder, diodeLadder, korg35, oberheim, dattorro_rev, compressor_mono, limiter_1176_R4. **GPL-3**: peak_compression_gain_*, RMS_*, FFcompressor_*, limiter_lad_*, expander_*, vital_rev, kb_rom_rev1. **LGPL-2.1**: hysteresis.lib.
- **chowdsp_utils**: BSD-3 for core, buffers, math, simd. **GPL-3** for compressor, eq, filters, reverb, modal_dsp, sources, waveshapers, dsp_utils (which holds the BBD).
- **pichenettes/eurorack**: AVR projects are GPL-3; hardware is CC BY-SA.

### Read-only, do NOT copy (GPL/LGPL or no licence)

fdnToolbox; AnalogTapeModel (CHOW Tape); Surge sst-filters, sst-basic-blocks; magnetophon/faustCompressors; pendragon-andyh/junox (its sibling Juno60 repo is MIT); TarsosDSP; Spotify pedalboard; OwlProgram DSP; ltfat/phaseret; SuperCollider sc3-plugins (GPL-2); Csound (LGPL-2.1); Signalsmith reverb-example-code (no licence file found).

**Hygiene rule.** Whoever writes a module should not have the GPL counterpart open. Record in each module header: equation source, coefficient source, licence. Constants and equations are generally treated as facts, but code structure and comments are not (not legal advice).

---

## 26. CI thresholds, one table

| ID | Check | Pass |
|---|---|---|
| O1 | saw 4999.31 Hz alias | < -80 dB |
| W1 | ADAA1 tanh 4x, 5 kHz, +20 dB | total < -75 dB |
| F1 | SVF cutoff | within 1 % (expect 0.01 %) |
| F2 | SVF random modulation, Q 20 | finite, < 100 |
| L1 | ladder resonance | within 0.5 % |
| H1/H2 | halfband round trip / stopband | 0.01 dB / < -95 dB |
| X1 | LR4 multiband sum, octave spacing | 0.01 dB |
| E1 | matched bell 10 kHz | within 0.7 dB of analog |
| R1/R2 | FDN lossless / T60 | 1e-9 / 3 % |
| C1/C2 | static curve / ballistics | 0.1 dB / 5 % attack, 15 % release |
| TP1 | limiter on a 16x meter | ceiling + 0.05 dB |
| M1 | 997 Hz -23 dBFS stereo | -23.0 +/- 0.1 LUFS |
| HI1 | frequency-shift image | < -70 dB |
| K1 | string tuning | 1 cent |
| FM1 | Bessel sidebands | 0.05 dB |
| Y1 | YIN, 55-1000 Hz | 1 cent |

Suite-wide for every plugin: no NaN/Inf/denormal output for silence, DC, impulse, full-scale noise, 1e6 and NaN input; identical output for block sizes 1, 32, 511, 2048 (within 1e-6 where smoothing is per block); correct after a 44.1 to 192 kHz change; no allocation or lock on the audio thread; reported latency equals measured latency; bypass null.

---

## 27. Open questions

1. Read the unreachable PDFs from an unrestricted machine: Zavalishin, Dattorro (defaults table), EBU 3341/3342, BS.1770-5 annex 2, Giannoulis et al., Vicanek, Werner (808 kick and cymbal), Holters & Parker.
2. LA-2A release: 0.5-5 s or 1-15 s. Needs the manual itself.
3. 808 cymbal oscillator frequencies.
4. Patent status: SPL differential envelope; US 7,831,645.
5. No open 909 circuit analysis found.
6. EBU redistribution terms (assumed not redistributable).
7. pyFDN (arXiv 2610.27217) not read: licence and usefulness unknown.
8. gen~ cost of 16 allpass sections and 32-sample BLEP on Push 3 standalone: must be measured on hardware.

---

## Sources

Code was read in shallow clones; commit in brackets where recorded.

- S1 https://github.com/martinfinke/PolyBLEP [442aacb]
- S2 https://arxiv.org/abs/2608.27648 (additive hard sync, DAFx26; via alphaXiv)
- S3 https://github.com/jatinchowdhury18/ADAA [f61b46f]
- S4 https://github.com/grame-cncm/faustlibraries [d501ba4]; docs https://faustlibraries.grame.fr/libs/vaeffects/
- S5 Zavalishin rev 2.1.2, search excerpt only: https://www.discodsp.net/VAFilterDesign_2.1.2.pdf
- S6 https://github.com/electro-smith/DaisySP [2c72eaf]
- S7 https://github.com/unevens/hiir [4589fed]
- S8 https://github.com/HEnquist/rubato [5ca83ff]
- S9 https://github.com/avaneev/r8brain-free-src [5792291]
- S10 https://github.com/Signalsmith-Audio/dsp [ca390d2]; paper it cites, not read: https://vicanek.de/articles/BiquadFits.pdf
- S11 https://aes.org/publications/elibrary-page/?id=7418 (Orfanidis, abstract via search); https://patents.justia.com/patent/7831645 (search excerpt)
- S12 https://arxiv.org/abs/1606.07729 (Schlecht & Habets, lossless FDN)
- S13 https://arxiv.org/abs/2511.20380 (attenuation filters)
- S14 https://arxiv.org/abs/2402.11216 (colorless FDN)
- S15 https://arxiv.org/abs/2007.07337 (allpass FDN)
- S16 https://github.com/Signalsmith-Audio/reverb-example-code [2798498] (no licence file)
- S17 https://github.com/el-visio/dattorro-verb [41e976a]
- S18 https://github.com/khoin/DattorroReverbNode [d65d0da]
- S19 https://raw.githubusercontent.com/Frieve-A/effetune/main/docs/plugins/reverb.md; https://valleyaudio.github.io/rack/plateau (search excerpts)
- S20 https://arxiv.org/abs/2606.18573 (SSL bus compressor dataset, DAFx26)
- S21 https://github.com/Chowdhury-DSP/chowdsp_utils [e97b826]
- S22 LA-2A manual excerpt, images.thomann.de file 206701_manual.pdf (search excerpt)
- S23 https://github.com/twwalsh/loudness [c5af808]
- S24 https://github.com/jiixyj/libebur128 [1f3fc73]
- S25 https://github.com/sdroege/ebur128 [241d390]
- S26 https://www.soundonsound.com/reviews/spl-transient-designer; https://audio.manualsonline.com/manuals/mfg/spl/9842.html?p=7; https://www.kvraudio.com/forum/viewtopic.php?p=6509844 (search excerpts)
- S27 https://arxiv.org/abs/2202.07382 (Phase Vocoder Done Right)
- S28 https://github.com/Signalsmith-Audio/signalsmith-stretch [88061fd]
- S29 https://github.com/xiph/rnnoise [70f1d25]
- S30 https://github.com/pichenettes/eurorack [f4cfa76]
- S31 https://github.com/jatinchowdhury18/AnalogTapeModel [604372e] (GPL-3, read-only; Paper/420_paper.tex)
- S32 https://github.com/jpcima/bbd-delay-experimental [580c89b]; paper, not read: https://dafx.de/paper-archive/2018/papers/DAFx2018_paper_12.pdf
- S33 https://github.com/pendragon-andyh/Juno60 [beab865]
- S34 https://github.com/cycfi/q [b813c79] (cites Olli Niemitalo, yehar.com/blog/?p=368)
- S35 https://github.com/Signalsmith-Audio/hilbert-iir [9e42e09]
- S36 https://github.com/thestk/stk [6aacd35]
- S37 https://github.com/google/music-synthesizer-for-android [f67d41d]
- S38 https://www.pressreader.com/australia/computer-music/20190220/282432760417112; https://www.ericasynths.lv/media/FM_DRUM_MANUAL.pdf; 808 papers: https://dafx.de/paper-archive/details/hwkd1Lfe8vmtOxCEjsNY-g and https://pure.qub.ac.uk/files/125044847/tr_808_cymbal_a_physically_informed_circuit_bendable_digital.pdf (search excerpts, not read)
- S39 https://github.com/sevagh/pitch-detection [8055f50]
- S40 https://github.com/mmorise/World [c794856]
