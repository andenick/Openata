//! Parameter specifications.
//!
//! One static table per plugin drives everything: host automation, the GUI, presets, the docs and
//! the schema that agents see. Values live in two domains:
//! * **plain**: real units (Hz, dB, ms, choice index);
//! * **norm**: 0..=1, used for storage, automation and smoothing.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Range {
    Lin { min: f32, max: f32 },
    /// Logarithmic; both ends must be > 0.
    Log { min: f32, max: f32 },
    /// Power curve that puts `mid` at the centre of the knob.
    Skew { min: f32, max: f32, exp: f32 },
    Int { min: i32, max: i32 },
    Choice(&'static [&'static str]),
    Toggle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    None,
    Db,
    Hz,
    Ms,
    Sec,
    /// Plain value is 0..=1 (or -1..=1), displayed as a percentage.
    Percent,
    Semi,
    Cents,
    Ratio,
    Degrees,
    /// Plain value is -1..=1, displayed as L/C/R.
    Pan,
    Bpm,
}

#[derive(Clone, Copy, Debug)]
pub struct ParamSpec {
    /// Stable identifier. Never rename one after release: sessions and agents depend on it.
    pub id: &'static str,
    pub name: &'static str,
    pub range: Range,
    pub unit: Unit,
    pub default: f32,
    /// One plain-language sentence: what it does and what turning it up sounds like.
    pub desc: &'static str,
    pub group: &'static str,
    pub smooth_ms: f32,
}

/// Why [`ParamSpec::parse_strict`] refused a value. The text says what would be accepted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    OutOfRange(String),
    WrongUnit(String),
    /// Not a number, not a whole number where one is needed, or not one of the choices.
    NotAValue(String),
}
impl Refusal {
    pub fn text(&self) -> &str {
        match self {
            Self::OutOfRange(s) | Self::WrongUnit(s) | Self::NotAValue(s) => s,
        }
    }
}

/// `2^x` is not const, so skewed ranges take their exponent from this const-safe approximation of
/// `log2`, computed bit by bit.
const fn const_log2(x: f64) -> f64 {
    let mut x = x;
    let mut int = 0.0;
    while x >= 2.0 {
        x /= 2.0;
        int += 1.0;
    }
    while x < 1.0 {
        x *= 2.0;
        int -= 1.0;
    }
    let mut frac = 0.0;
    let mut bit = 0.5;
    let mut i = 0;
    while i < 30 {
        x *= x;
        if x >= 2.0 {
            x /= 2.0;
            frac += bit;
        }
        bit /= 2.0;
        i += 1;
    }
    int + frac
}

impl ParamSpec {
    const fn base(id: &'static str, name: &'static str, range: Range, default: f32) -> Self {
        Self { id, name, range, unit: Unit::None, default, desc: "", group: "", smooth_ms: 12.0 }
    }
    pub const fn lin(id: &'static str, name: &'static str, min: f32, max: f32, default: f32) -> Self {
        Self::base(id, name, Range::Lin { min, max }, default)
    }
    pub const fn log(id: &'static str, name: &'static str, min: f32, max: f32, default: f32) -> Self {
        assert!(min > 0.0 && max > min);
        Self::base(id, name, Range::Log { min, max }, default)
    }
    /// `mid` sits at 12 o'clock.
    pub const fn skew(id: &'static str, name: &'static str, min: f32, max: f32, mid: f32, default: f32) -> Self {
        assert!(mid > min && mid < max);
        let frac = ((mid - min) / (max - min)) as f64;
        let exp = -const_log2(frac) as f32;
        Self::base(id, name, Range::Skew { min, max, exp }, default)
    }
    pub const fn int(id: &'static str, name: &'static str, min: i32, max: i32, default: i32) -> Self {
        let mut s = Self::base(id, name, Range::Int { min, max }, default as f32);
        s.smooth_ms = 0.0;
        s
    }
    pub const fn choice(id: &'static str, name: &'static str, opts: &'static [&'static str], default: usize) -> Self {
        assert!(default < opts.len());
        let mut s = Self::base(id, name, Range::Choice(opts), default as f32);
        s.smooth_ms = 0.0;
        s
    }
    pub const fn toggle(id: &'static str, name: &'static str, default: bool) -> Self {
        let mut s = Self::base(id, name, Range::Toggle, if default { 1.0 } else { 0.0 });
        s.smooth_ms = 0.0;
        s
    }
    /// 0..=100 % stored as 0..=1.
    pub const fn pct(id: &'static str, name: &'static str, default: f32) -> Self {
        Self::lin(id, name, 0.0, 1.0, default).unit(Unit::Percent)
    }
    /// -100..=100 % stored as -1..=1.
    pub const fn bipolar(id: &'static str, name: &'static str, default: f32) -> Self {
        Self::lin(id, name, -1.0, 1.0, default).unit(Unit::Percent)
    }
    pub const fn db(id: &'static str, name: &'static str, min: f32, max: f32, default: f32) -> Self {
        Self::lin(id, name, min, max, default).unit(Unit::Db)
    }
    pub const fn hz(id: &'static str, name: &'static str, min: f32, max: f32, default: f32) -> Self {
        Self::log(id, name, min, max, default).unit(Unit::Hz)
    }
    pub const fn ms(id: &'static str, name: &'static str, min: f32, max: f32, default: f32) -> Self {
        Self::log(id, name, min, max, default).unit(Unit::Ms)
    }
    /// Tempo-synced note length, using [`crate::sync::NAMES`].
    pub const fn sync(id: &'static str, name: &'static str, default: usize) -> Self {
        Self::choice(id, name, crate::sync::NAMES, default)
    }
    pub const fn unit(mut self, u: Unit) -> Self {
        self.unit = u;
        self
    }
    pub const fn group(mut self, g: &'static str) -> Self {
        self.group = g;
        self
    }
    pub const fn desc(mut self, d: &'static str) -> Self {
        self.desc = d;
        self
    }
    /// Smoothing time constant in milliseconds; 0 disables smoothing.
    pub const fn smooth(mut self, ms: f32) -> Self {
        self.smooth_ms = ms;
        self
    }

    pub fn min(&self) -> f32 {
        match self.range {
            Range::Lin { min, .. } | Range::Log { min, .. } | Range::Skew { min, .. } => min,
            Range::Int { min, .. } => min as f32,
            Range::Choice(_) | Range::Toggle => 0.0,
        }
    }
    pub fn max(&self) -> f32 {
        match self.range {
            Range::Lin { max, .. } | Range::Log { max, .. } | Range::Skew { max, .. } => max,
            Range::Int { max, .. } => max as f32,
            Range::Choice(o) => (o.len() - 1) as f32,
            Range::Toggle => 1.0,
        }
    }
    /// Number of steps between values for discrete parameters, `None` for continuous ones.
    pub fn steps(&self) -> Option<u32> {
        match self.range {
            Range::Int { min, max } => Some((max - min) as u32),
            Range::Choice(o) => Some(o.len() as u32 - 1),
            Range::Toggle => Some(1),
            _ => None,
        }
    }
    pub fn is_bipolar(&self) -> bool {
        self.min() < 0.0 && self.max() > 0.0 && (self.min() + self.max()).abs() < 1e-3
    }

    pub fn to_plain(&self, norm: f32) -> f32 {
        let n = if norm.is_finite() { norm.clamp(0.0, 1.0) } else { self.to_norm(self.default) };
        match self.range {
            Range::Lin { min, max } => min + (max - min) * n,
            Range::Log { min, max } => min * (max / min).powf(n),
            Range::Skew { min, max, exp } => min + (max - min) * n.powf(exp),
            Range::Int { min, max } => (min as f32 + (max - min) as f32 * n).round(),
            Range::Choice(o) => ((o.len() - 1) as f32 * n).round(),
            Range::Toggle => (n >= 0.5) as u8 as f32,
        }
    }
    pub fn to_norm(&self, plain: f32) -> f32 {
        let plain = if plain.is_finite() { plain } else { self.default };
        let p = plain.clamp(self.min(), self.max());
        match self.range {
            Range::Lin { min, max } => (p - min) / (max - min),
            Range::Log { min, max } => (p / min).ln() / (max / min).ln(),
            Range::Skew { min, max, exp } => ((p - min) / (max - min)).powf(1.0 / exp),
            Range::Int { min, max } => (p.round() - min as f32) / (max - min).max(1) as f32,
            Range::Choice(o) => p.round() / (o.len() - 1).max(1) as f32,
            Range::Toggle => (p >= 0.5) as u8 as f32,
        }
        .clamp(0.0, 1.0)
    }

    pub fn format(&self, plain: f32) -> String {
        let s = self.format_signed(plain);
        // Rounding can leave "-0.0 dB", which would not survive being typed back in.
        match s.strip_prefix('-') {
            Some(t) if !t.contains(|c: char| ('1'..='9').contains(&c)) => t.to_string(),
            _ => s,
        }
    }
    fn format_signed(&self, plain: f32) -> String {
        match self.range {
            Range::Choice(o) => return o[(plain.round().max(0.0) as usize).min(o.len() - 1)].to_string(),
            Range::Toggle => return if plain >= 0.5 { "On" } else { "Off" }.to_string(),
            _ => {}
        }
        let int = matches!(self.range, Range::Int { .. });
        let sig = |v: f32| {
            let a = v.abs();
            if int || a >= 100.0 {
                format!("{v:.0}")
            } else if a >= 10.0 {
                format!("{v:.1}")
            } else {
                format!("{v:.2}")
            }
        };
        match self.unit {
            Unit::None => sig(plain),
            Unit::Db => format!("{plain:.1} dB"),
            Unit::Hz if plain >= 1000.0 => format!("{:.2} kHz", plain / 1000.0),
            Unit::Hz => format!("{} Hz", sig(plain)),
            Unit::Ms if plain >= 1000.0 => format!("{:.2} s", plain / 1000.0),
            Unit::Ms => format!("{} ms", sig(plain)),
            Unit::Sec if plain < 1.0 => format!("{:.0} ms", plain * 1000.0),
            Unit::Sec => format!("{} s", sig(plain)),
            Unit::Percent => format!("{:.0} %", plain * 100.0),
            Unit::Semi => {
                if int || (plain - plain.round()).abs() < 5e-3 {
                    format!("{plain:.0} st")
                } else {
                    format!("{plain:.2} st")
                }
            }
            Unit::Cents => format!("{plain:.0} ct"),
            Unit::Ratio => format!("{}:1", sig(plain)),
            Unit::Degrees => format!("{plain:.0}°"),
            Unit::Pan => {
                let v = (plain * 50.0).round();
                if v == 0.0 { "C".into() } else if v < 0.0 { format!("{:.0} L", -v) } else { format!("{v:.0} R") }
            }
            Unit::Bpm => format!("{plain:.1} bpm"),
        }
    }

    /// Accepts what [`Self::format`] prints, plus bare numbers, "2k", "1.5 s", choice names, on/off.
    pub fn parse(&self, text: &str) -> Option<f32> {
        let t = text.trim();
        let low = t.to_lowercase();
        match self.range {
            Range::Choice(o) => {
                if let Some(i) = o.iter().position(|s| s.to_lowercase() == low) {
                    return Some(i as f32);
                }
            }
            Range::Toggle => match low.as_str() {
                "on" | "true" | "yes" => return Some(1.0),
                "off" | "false" | "no" => return Some(0.0),
                _ => {}
            },
            _ => {}
        }
        if self.unit == Unit::Pan {
            if low == "c" {
                return Some(0.0);
            }
            for (suffix, sign) in [("l", -1.0), ("r", 1.0)] {
                if let Some(v) = low.strip_suffix(suffix) {
                    return v.trim().parse::<f32>().ok().map(|v| sign * v / 50.0);
                }
            }
        }
        let end = low
            .char_indices()
            .find(|(_, c)| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+')))
            .map_or(low.len(), |(i, _)| i);
        let v: f32 = low[..end].parse().ok()?;
        let suffix = low[end..].trim();
        let v = match (self.unit, suffix) {
            (Unit::Percent, _) => v / 100.0,
            (Unit::Hz, "k" | "khz") => v * 1000.0,
            (Unit::Ms, "s") => v * 1000.0,
            (Unit::Sec, "ms") => v / 1000.0,
            _ => v,
        };
        v.is_finite().then(|| v.clamp(self.min(), self.max()))
    }

    /// Factor from the plain value to the number people read: 100 for percentages, 50 for pan.
    pub fn read_scale(&self) -> f32 {
        match self.unit {
            Unit::Percent => 100.0,
            Unit::Pan => 50.0,
            _ => 1.0,
        }
    }

    /// For callers that cannot see the knob. Never clamps, rounds or guesses: a bare number is in
    /// the unit people read (so 50 on a percentage is 50 %), and anything else must carry a unit
    /// this parameter understands. Returns the plain value.
    pub fn parse_strict(&self, text: &str) -> Result<f32, Refusal> {
        let t = text.trim().replace('\u{2212}', "-");
        let low = t.to_lowercase();
        let (id, unit) = (self.id, self.unit);
        match self.range {
            Range::Choice(o) => {
                let exact = o.iter().position(|s| *s == t);
                return exact
                    .or_else(|| o.iter().position(|s| s.to_lowercase() == low))
                    .map(|i| i as f32)
                    .ok_or_else(|| Refusal::NotAValue(format!("{id} has no choice \"{t}\". Choices: {}.", o.join(", "))));
            }
            Range::Toggle => {
                return match low.as_str() {
                    "on" | "true" | "yes" | "1" => Ok(1.0),
                    "off" | "false" | "no" | "0" => Ok(0.0),
                    _ => Err(Refusal::NotAValue(format!("{id} is a switch. Use on or off, not \"{t}\"."))),
                };
            }
            _ => {}
        }
        if unit == Unit::Pan && matches!(low.as_str(), "c" | "center" | "centre") {
            return Ok(0.0);
        }
        let end = low.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+'))).unwrap_or(low.len());
        let suffix = low[end..].trim();
        let range = || format!("{} to {}", self.format(self.min()), self.format(self.max()));
        let number: f64 = low[..end]
            .parse()
            .map_err(|_| Refusal::NotAValue(format!("{id} needs a number from {}, not \"{t}\".", range())))?;
        let (accepts, factor): (&str, Option<f64>) = match unit {
            Unit::None => ("a bare number", (suffix.is_empty()).then_some(1.0)),
            Unit::Db => ("dB", matches!(suffix, "" | "db").then_some(1.0)),
            Unit::Hz => (
                "Hz or kHz",
                match suffix {
                    "" | "hz" => Some(1.0),
                    "k" | "khz" => Some(1000.0),
                    _ => None,
                },
            ),
            Unit::Ms | Unit::Sec => {
                let ms = match suffix {
                    "" => Some(if unit == Unit::Ms { 1.0 } else { 1000.0 }),
                    "ms" => Some(1.0),
                    "s" | "sec" => Some(1000.0),
                    _ => None,
                };
                ("ms or s", ms.map(|f| if unit == Unit::Ms { f } else { f / 1000.0 }))
            }
            Unit::Percent => ("%", matches!(suffix, "" | "%" | "percent").then_some(0.01)),
            Unit::Semi => ("st (semitones)", matches!(suffix, "" | "st" | "semitone" | "semitones").then_some(1.0)),
            Unit::Cents => ("ct (cents)", matches!(suffix, "" | "ct" | "cent" | "cents").then_some(1.0)),
            Unit::Ratio => ("a ratio such as 4:1", matches!(suffix, "" | ":1").then_some(1.0)),
            Unit::Degrees => ("degrees", matches!(suffix, "" | "°" | "deg" | "degrees").then_some(1.0)),
            Unit::Pan => (
                "50 L to 50 R, or -50 to 50",
                match suffix {
                    "" | "r" => Some(0.02),
                    "l" => Some(-0.02),
                    _ => None,
                },
            ),
            Unit::Bpm => ("bpm", matches!(suffix, "" | "bpm").then_some(1.0)),
        };
        let factor =
            factor.ok_or_else(|| Refusal::WrongUnit(format!("{id} takes {accepts}, not \"{suffix}\". Range {}.", range())))?;
        let v = number * factor;
        let (min, max) = (self.min() as f64, self.max() as f64);
        // The ends are f32, so 0.05 typed exactly may land just outside.
        let slack = 1e-6 * min.abs().max(max.abs());
        if v < min - slack || v > max + slack {
            let (side, end) = if v < min { ("below the minimum", self.min()) } else { ("above the maximum", self.max()) };
            return Err(Refusal::OutOfRange(format!("{id} = {t} is {side} {}. Range {}.", self.format(end), range())));
        }
        if matches!(self.range, Range::Int { .. }) && v.fract() != 0.0 {
            return Err(Refusal::NotAValue(format!("{id} needs a whole number from {}, not {t}.", range())));
        }
        Ok((v as f32).clamp(self.min(), self.max()))
    }
}

/// Declares the parameter table and one `usize` constant per parameter.
///
/// ```
/// use ct_core::{params, P};
/// params! {
///     DRIVE = P::db("drive", "Drive", 0.0, 36.0, 6.0).desc("Input gain into the shaper.");
///     MIX = P::pct("mix", "Mix", 1.0).desc("Dry/wet balance.");
/// }
/// assert_eq!(PARAMS[MIX].id, "mix");
/// ```
#[macro_export]
macro_rules! params {
    ($($name:ident = $spec:expr;)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms, dead_code)]
        #[repr(usize)]
        enum __ParamIndex { $($name),* }
        $(#[allow(dead_code)] pub const $name: usize = __ParamIndex::$name as usize;)*
        pub static PARAMS: &[$crate::ParamSpec] = &[$($spec),*];
    };
}
