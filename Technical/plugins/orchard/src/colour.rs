//! What each pass through the loop does to the sound: tone, bandwidth, saturation.

use ct_dsp::filter::{Svf, SvfMode};
use ct_dsp::shape::{Adaa1, Bitcrush, OversamplePhase, Oversampler, Tanh, Tube};
use ct_dsp::util::{DcBlock, db_to_lin, fast_tanh, lerp};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Clean,
    Tape,
    Analog,
    Digital,
    Radio,
}
pub const KINDS: [Kind; 5] = [Kind::Clean, Kind::Tape, Kind::Analog, Kind::Digital, Kind::Radio];

/// Low-end lift of the tape head. The pass is turned down by as much, or feedback under 100 % could sing at 95 Hz.
const BUMP_DB: f32 = 0.7;

/// Word length and size of the last bit of the Digital character.
const BITS: f32 = 10.0;
const LAST_BIT: f32 = 1.0 / 512.0;

/// Filters of one character: mode, frequency, Q, gain in dB.
type Eq = [(SvfMode, f32, f32, f32); 2];

impl Kind {
    fn eq(self) -> Eq {
        const OPEN: (SvfMode, f32, f32, f32) = (SvfMode::Peak, 1000.0, 0.7, 0.0);
        match self {
            Kind::Clean => [OPEN, OPEN],
            Kind::Tape => [(SvfMode::Peak, 95.0, 0.8, BUMP_DB), (SvfMode::Lowpass, 8200.0, 0.55, 0.0)],
            Kind::Analog => [(SvfMode::Lowpass, 4600.0, 0.54, 0.0), (SvfMode::Lowpass, 4600.0, 1.0, 0.0)],
            Kind::Digital => [(SvfMode::Lowpass, 9500.0, 0.54, 0.0), (SvfMode::Lowpass, 9500.0, 1.2, 0.0)],
            Kind::Radio => [(SvfMode::Highpass, 420.0, 0.7, 0.0), (SvfMode::Lowpass, 3400.0, 0.7, 0.0)],
        }
    }
    /// Drive added to the knob, so that each character is itself at Drive 0.
    fn drive_db(self) -> f32 {
        match self {
            Kind::Clean | Kind::Digital => 0.0,
            Kind::Tape => 4.0,
            Kind::Analog => 3.0,
            Kind::Radio => 12.0,
        }
    }
    /// Extra samples this character needs; taken off the delay so that echoes stay on time.
    pub fn latency(self) -> f32 {
        match self {
            Kind::Clean | Kind::Digital => 0.0,
            _ => 4.0,
        }
    }
    /// Speed instability that belongs to the machine, on top of Wobble.
    pub fn wobble(self) -> f32 {
        match self {
            Kind::Tape => 0.16,
            Kind::Analog => 0.06,
            _ => 0.0,
        }
    }
}

/// Settings of one pass.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pass {
    pub kind: Kind,
    /// -1 dark, 0 open, 1 thin.
    pub tone: f32,
    pub low_cut: f32,
    pub drive_db: f32,
}
impl Pass {
    pub fn low_pass_hz(&self) -> f32 {
        20_000.0 * 0.022f32.powf((-self.tone).max(0.0))
    }
    pub fn high_pass_hz(&self) -> f32 {
        self.low_cut.max(20.0 * 100f32.powf(self.tone.max(0.0)))
    }
    /// Level change of one pass at `hz` for quiet sound. The picture draws this.
    pub fn response_db(&self, hz: f32) -> f32 {
        let two = |r: f32, q: f32| (r.powi(4) + r * r * (1.0 / (q * q) - 2.0) + 1.0).max(1e-9);
        let lp = |f: f32, q: f32| -10.0 * two(hz / f, q).log10();
        let hp = |f: f32, q: f32| -10.0 * two(f / hz, q).log10();
        let one = |(mode, f, q, g): (SvfMode, f32, f32, f32)| match mode {
            SvfMode::Lowpass => lp(f, q),
            SvfMode::Highpass => hp(f, q),
            _ => g / (1.0 + ((hz / f - f / hz) * q).powi(2)),
        };
        let own = self.kind.eq().into_iter().map(one).sum::<f32>() - if self.kind == Kind::Tape { BUMP_DB } else { 0.0 };
        let tone = if self.tone < 0.0 { lp(self.low_pass_hz(), 0.707) * (-20.0 * self.tone).min(1.0) } else { 0.0 };
        own + tone + hp(self.high_pass_hz(), 0.707)
    }
}

/// One channel of one character.
pub struct Colour {
    kind: Kind,
    eq: [Svf; 2],
    over: Oversampler,
    tape: Adaa1<Tanh>,
    tube: Adaa1<Tube>,
    crush: Bitcrush,
    dc: DcBlock,
    drive: f32,
}

impl Colour {
    pub fn new() -> Self {
        Self {
            kind: Kind::Clean,
            eq: [Svf::new(), Svf::new()],
            over: Oversampler::new(),
            tape: Adaa1::new(Tanh),
            tube: Adaa1::new(Tube::new(0.0)),
            crush: Bitcrush::new(),
            dc: DcBlock::new(),
            drive: 1.0,
        }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.eq.iter_mut().for_each(|f| f.prepare(sr));
        self.over.prepare(sr, 2, OversamplePhase::LowLatency);
        self.crush.prepare(sr);
        self.dc.prepare(sr);
        self.set_kind(self.kind);
        self.reset();
    }
    pub fn reset(&mut self) {
        self.eq.iter_mut().for_each(Svf::reset);
        self.over.reset();
        self.tape.reset();
        self.tube.reset();
        self.crush.reset();
        self.dc.reset();
    }
    pub fn set_kind(&mut self, kind: Kind) {
        self.kind = kind;
        for (f, (mode, hz, q, g)) in self.eq.iter_mut().zip(kind.eq()) {
            f.set(mode, hz, q, g);
        }
        self.tube.set_shape(Tube::new(if kind == Kind::Radio { 0.6 } else { 0.35 }));
        self.crush.set(BITS, 24_000.0, false);
    }
    pub fn set_drive(&mut self, db: f32) {
        self.drive = db_to_lin(db + self.kind.drive_db());
    }
    /// Quiet sound passes at unity gain whatever the drive, so the loop never gains energy.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let d = self.drive;
        if self.kind == Kind::Clean {
            return soft(x * d) / d;
        }
        // One filter before the saturation, one after: the second takes the edge off new harmonics.
        let y = self.eq[0].tick(x);
        let y = match self.kind {
            Kind::Clean | Kind::Digital => {
                // Rounding towards zero lets the repeats fall silent instead of sticking at the last bit.
                let y = (y.abs() - 0.5 * LAST_BIT).max(0.0).copysign(y);
                soft(self.crush.tick(y) * d) / d
            }
            Kind::Tape => {
                let s = &mut self.tape;
                self.over.tick(y * d, |v| s.tick(v)) / d * db_to_lin(-BUMP_DB)
            }
            Kind::Analog | Kind::Radio => {
                let s = &mut self.tube;
                let y = self.over.tick(y * d, |v| s.tick(v)) / d;
                self.dc.tick(y)
            }
        };
        self.eq[1].tick(y)
    }
    /// Gain after the loop that gives back what the saturation takes from sound around -14 dBFS.
    pub fn makeup(&self) -> f32 {
        let x = 0.28 * self.drive;
        let y = match self.kind {
            Kind::Clean | Kind::Digital => soft(x),
            _ => x.tanh(),
        };
        (x / y).min(4.0)
    }
}

/// Untouched below 0.7, then bends towards 1.3.
#[inline]
fn soft(x: f32) -> f32 {
    let a = x.abs();
    if a <= 0.7 { x } else { (0.7 + 0.6 * fast_tanh((a - 0.7) / 0.6)).copysign(x) }
}

/// Low cut, tone and character for a stereo pair, with a crossfade when the character changes.
pub struct Chain {
    sr: f32,
    pass: Option<Pass>,
    low: [Svf; 2],
    high: [Svf; 2],
    now: [Colour; 2],
    old: [Colour; 2],
    fade: f32,
    open: f32,
}
impl Chain {
    pub fn new() -> Self {
        let pair = || [Svf::new(), Svf::new()];
        let colour = || [Colour::new(), Colour::new()];
        Self { sr: 48_000.0, pass: None, low: pair(), high: pair(), now: colour(), old: colour(), fade: 1.0, open: 0.0 }
    }
    pub fn prepare(&mut self, sr: f32) {
        self.sr = sr;
        self.low.iter_mut().chain(&mut self.high).for_each(|f| f.prepare(sr));
        self.now.iter_mut().chain(&mut self.old).for_each(|c| c.prepare(sr));
        self.reset();
    }
    pub fn reset(&mut self) {
        self.low.iter_mut().chain(&mut self.high).for_each(Svf::reset);
        self.now.iter_mut().chain(&mut self.old).for_each(Colour::reset);
        self.pass = None;
        self.fade = 1.0;
    }
    pub fn set(&mut self, p: Pass) {
        if self.pass.is_none_or(|q| q.kind != p.kind) && self.fade >= 1.0 {
            std::mem::swap(&mut self.now, &mut self.old);
            for c in &mut self.now {
                c.reset();
                c.set_kind(p.kind);
            }
            self.fade = if self.pass.is_none() { 1.0 } else { 0.0 };
        } else if self.fade < 1.0 {
            // Finish one change of character before starting the next.
            let kind = self.now[0].kind;
            return self.aim(Pass { kind, ..p });
        }
        self.aim(p);
    }
    fn aim(&mut self, p: Pass) {
        self.pass = Some(p);
        for k in 0..2 {
            self.high[k].set(SvfMode::Lowpass, p.low_pass_hz().min(0.45 * self.sr), 0.707, 0.0);
            self.low[k].set(SvfMode::Highpass, p.high_pass_hz(), 0.707, 0.0);
            self.now[k].set_drive(p.drive_db);
            self.old[k].set_drive(p.drive_db);
        }
        self.open = (-20.0 * p.tone).clamp(0.0, 1.0);
    }
    pub fn kind(&self) -> Kind {
        self.now[0].kind
    }
    pub fn makeup(&self) -> f32 {
        self.now[0].makeup()
    }
    #[inline]
    pub fn tick(&mut self, x: [f32; 2]) -> [f32; 2] {
        let mut y = x;
        for (k, y) in y.iter_mut().enumerate() {
            let v = self.low[k].tick(*y);
            let v = lerp(v, self.high[k].tick(v), self.open);
            *y = self.now[k].tick(v);
            if self.fade < 1.0 {
                *y = lerp(self.old[k].tick(v), *y, self.fade);
            }
        }
        if self.fade < 1.0 {
            self.fade = (self.fade + 1.0 / (0.04 * self.sr)).min(1.0);
        }
        y
    }
}
