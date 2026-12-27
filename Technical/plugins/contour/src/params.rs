//! The parameter table. Order matters: the first eight are the macros and Push's first bank, the next
//! eight (width and dynamics of the same four bands) are its second.

use ct_core::*;

pub const TYPES: &[&str] =
    &["Off", "Bell", "Low shelf", "High shelf", "Low cut 12", "Low cut 24", "High cut 12", "High cut 24", "Notch", "Tilt"];
pub const PLACES: &[&str] = &["Stereo", "Mid", "Side", "Left", "Right"];
pub const LISTENS: &[&str] = &["Off", "Low", "Low mid", "High mid", "High", "Band 5", "Band 6", "Band 7", "Band 8"];

params! {
    LOW_F = P::hz("low_freq", "Low freq", 20.0, 20_000.0, 100.0).desc("Where the low band works. Bass weight and rumble.");
    LOW_G = P::db("low_gain", "Low gain", -18.0, 18.0, 0.0).desc("How much the low band is raised or lowered; 2 to 4 dB is a normal move. On a cut it sharpens the corner.");
    LM_F = P::hz("lowmid_freq", "Low mid freq", 20.0, 20_000.0, 350.0).desc("Where the low mid band works. Boxiness and warmth live around 200 to 500 Hz.");
    LM_G = P::db("lowmid_gain", "Low mid gain", -18.0, 18.0, 0.0).desc("How much the low mid band is raised or lowered; 2 to 4 dB is a normal move. On a cut it sharpens the corner.");
    HM_F = P::hz("highmid_freq", "High mid freq", 20.0, 20_000.0, 2500.0).desc("Where the high mid band works. Presence and harshness live around 2 to 5 kHz.");
    HM_G = P::db("highmid_gain", "High mid gain", -18.0, 18.0, 0.0).desc("How much the high mid band is raised or lowered; 2 to 4 dB is a normal move. On a cut it sharpens the corner.");
    HIGH_F = P::hz("high_freq", "High freq", 20.0, 20_000.0, 8000.0).desc("Where the high band works. Air above 8 kHz, sibilance around 6 kHz.");
    HIGH_G = P::db("high_gain", "High gain", -18.0, 18.0, 0.0).desc("How much the high band is raised or lowered; 2 to 4 dB is a normal move. On a cut it sharpens the corner.");
    LOW_Q = P::log("low_q", "Low Q", 0.25, 16.0, 0.71).group("Width").desc("Width of the low band. Low is broad and natural, high is narrow and surgical.");
    LM_Q = P::log("lowmid_q", "Low mid Q", 0.25, 16.0, 1.0).group("Width").desc("Width of the low mid band. Low is broad and natural, high is narrow and surgical.");
    HM_Q = P::log("highmid_q", "High mid Q", 0.25, 16.0, 1.0).group("Width").desc("Width of the high mid band. Low is broad and natural, high is narrow and surgical.");
    HIGH_Q = P::log("high_q", "High Q", 0.25, 16.0, 0.71).group("Width").desc("Width of the high band. Low is broad and natural, high is narrow and surgical.");
    LOW_D = P::db("low_dyn", "Low dyn", -18.0, 18.0, 0.0).group("Dynamics").desc("How far the low band moves when it gets loud. Minus tames only the loud moments; 0 is a normal, still EQ.");
    LM_D = P::db("lowmid_dyn", "Low mid dyn", -18.0, 18.0, 0.0).group("Dynamics").desc("How far the low mid band moves when it gets loud. Minus tames only the loud moments; 0 is a normal, still EQ.");
    HM_D = P::db("highmid_dyn", "High mid dyn", -18.0, 18.0, 0.0).group("Dynamics").desc("How far the high mid band moves when it gets loud. Minus tames only the loud moments; 0 is a normal, still EQ.");
    HIGH_D = P::db("high_dyn", "High dyn", -18.0, 18.0, 0.0).group("Dynamics").desc("How far the high band moves when it gets loud. Minus tames only the loud moments; 0 is a normal, still EQ.");
    ATTACK = P::ms("attack", "Attack", 0.5, 200.0, 10.0).group("Movement").desc("How fast dynamic bands react. Slow lets hits through, fast catches them.");
    RELEASE = P::ms("release", "Release", 10.0, 1500.0, 140.0).group("Movement").desc("How fast dynamic bands return. Short is lively, long is smooth.");
    KEY = P::choice("key", "Reacts to", &["Input", "Sidechain"], 0).group("Movement").desc("What dynamic bands listen to. Sidechain ducks a band only while another track is loud there.");
    SCALE = P::lin("scale", "Amount", 0.0, 2.0, 1.0).unit(Unit::Percent).group("Output").desc("Scales every gain and dynamic range at once. 0 % is flat, 200 % doubles the moves. Cuts and notches stay.");
    MATCH = P::toggle("match", "Match level", false).group("Output").desc("Cancels the loudness the curve adds or removes, so you judge tone and not volume.");
    LISTEN = P::choice("listen", "Listen", LISTENS, 0).group("Output").desc("Solo what one band hears, to find a problem by ear. Set back to Off before you export.");
    OUTPUT = P::db("output", "Output", -12.0, 12.0, 0.0).group("Output").desc("Level after the EQ, for matching the track to its neighbours.");
    LOW_T = P::choice("low_type", "Low type", TYPES, 2).group("Low detail").desc("Shape of the low band.");
    LOW_TH = P::db("low_thresh", "Low thresh", -60.0, 0.0, -30.0).group("Low detail").desc("Level inside the low band where its dynamic movement starts.");
    LOW_P = P::choice("low_place", "Low place", PLACES, 0).group("Low detail").desc("Which part of the stereo image the low band touches.");
    LM_T = P::choice("lowmid_type", "Low mid type", TYPES, 1).group("Low mid detail").desc("Shape of the low mid band.");
    LM_TH = P::db("lowmid_thresh", "Low mid thresh", -60.0, 0.0, -30.0).group("Low mid detail").desc("Level inside the low mid band where its dynamic movement starts.");
    LM_P = P::choice("lowmid_place", "Low mid place", PLACES, 0).group("Low mid detail").desc("Which part of the stereo image the low mid band touches.");
    HM_T = P::choice("highmid_type", "High mid type", TYPES, 1).group("High mid detail").desc("Shape of the high mid band.");
    HM_TH = P::db("highmid_thresh", "High mid thresh", -60.0, 0.0, -30.0).group("High mid detail").desc("Level inside the high mid band where its dynamic movement starts.");
    HM_P = P::choice("highmid_place", "High mid place", PLACES, 0).group("High mid detail").desc("Which part of the stereo image the high mid band touches.");
    HIGH_T = P::choice("high_type", "High type", TYPES, 3).group("High detail").desc("Shape of the high band.");
    HIGH_TH = P::db("high_thresh", "High thresh", -60.0, 0.0, -30.0).group("High detail").desc("Level inside the high band where its dynamic movement starts.");
    HIGH_P = P::choice("high_place", "High place", PLACES, 0).group("High detail").desc("Which part of the stereo image the high band touches.");
    B5_F = P::hz("b5_freq", "Band 5 freq", 20.0, 20_000.0, 60.0).group("Band 5").desc("Where band 5 works. Choose its type first; it is off by default.");
    B5_G = P::db("b5_gain", "Band 5 gain", -18.0, 18.0, 0.0).group("Band 5").desc("How much band 5 is raised or lowered.");
    B5_Q = P::log("b5_q", "Band 5 Q", 0.25, 16.0, 1.0).group("Band 5").desc("Width of band 5. Low is broad, high is narrow.");
    B5_D = P::db("b5_dyn", "Band 5 dyn", -18.0, 18.0, 0.0).group("Band 5").desc("How far band 5 moves when it gets loud. 0 is a normal, still EQ.");
    B5_T = P::choice("b5_type", "Band 5 type", TYPES, 0).group("Band 5").desc("Shape of this band. Off removes it from the signal.");
    B5_TH = P::db("b5_thresh", "Band 5 thresh", -60.0, 0.0, -30.0).group("Band 5").desc("Level inside this band where its dynamic movement starts.");
    B5_P = P::choice("b5_place", "Band 5 place", PLACES, 0).group("Band 5").desc("Which part of the stereo image this band touches.");
    B6_F = P::hz("b6_freq", "Band 6 freq", 20.0, 20_000.0, 700.0).group("Band 6").desc("Where band 6 works. Choose its type first; it is off by default.");
    B6_G = P::db("b6_gain", "Band 6 gain", -18.0, 18.0, 0.0).group("Band 6").desc("How much band 6 is raised or lowered.");
    B6_Q = P::log("b6_q", "Band 6 Q", 0.25, 16.0, 1.0).group("Band 6").desc("Width of band 6. Low is broad, high is narrow.");
    B6_D = P::db("b6_dyn", "Band 6 dyn", -18.0, 18.0, 0.0).group("Band 6").desc("How far band 6 moves when it gets loud. 0 is a normal, still EQ.");
    B6_T = P::choice("b6_type", "Band 6 type", TYPES, 0).group("Band 6").desc("Shape of this band. Off removes it from the signal.");
    B6_TH = P::db("b6_thresh", "Band 6 thresh", -60.0, 0.0, -30.0).group("Band 6").desc("Level inside this band where its dynamic movement starts.");
    B6_P = P::choice("b6_place", "Band 6 place", PLACES, 0).group("Band 6").desc("Which part of the stereo image this band touches.");
    B7_F = P::hz("b7_freq", "Band 7 freq", 20.0, 20_000.0, 4500.0).group("Band 7").desc("Where band 7 works. Choose its type first; it is off by default.");
    B7_G = P::db("b7_gain", "Band 7 gain", -18.0, 18.0, 0.0).group("Band 7").desc("How much band 7 is raised or lowered.");
    B7_Q = P::log("b7_q", "Band 7 Q", 0.25, 16.0, 1.0).group("Band 7").desc("Width of band 7. Low is broad, high is narrow.");
    B7_D = P::db("b7_dyn", "Band 7 dyn", -18.0, 18.0, 0.0).group("Band 7").desc("How far band 7 moves when it gets loud. 0 is a normal, still EQ.");
    B7_T = P::choice("b7_type", "Band 7 type", TYPES, 0).group("Band 7").desc("Shape of this band. Off removes it from the signal.");
    B7_TH = P::db("b7_thresh", "Band 7 thresh", -60.0, 0.0, -30.0).group("Band 7").desc("Level inside this band where its dynamic movement starts.");
    B7_P = P::choice("b7_place", "Band 7 place", PLACES, 0).group("Band 7").desc("Which part of the stereo image this band touches.");
    B8_F = P::hz("b8_freq", "Band 8 freq", 20.0, 20_000.0, 12000.0).group("Band 8").desc("Where band 8 works. Choose its type first; it is off by default.");
    B8_G = P::db("b8_gain", "Band 8 gain", -18.0, 18.0, 0.0).group("Band 8").desc("How much band 8 is raised or lowered.");
    B8_Q = P::log("b8_q", "Band 8 Q", 0.25, 16.0, 1.0).group("Band 8").desc("Width of band 8. Low is broad, high is narrow.");
    B8_D = P::db("b8_dyn", "Band 8 dyn", -18.0, 18.0, 0.0).group("Band 8").desc("How far band 8 moves when it gets loud. 0 is a normal, still EQ.");
    B8_T = P::choice("b8_type", "Band 8 type", TYPES, 0).group("Band 8").desc("Shape of this band. Off removes it from the signal.");
    B8_TH = P::db("b8_thresh", "Band 8 thresh", -60.0, 0.0, -30.0).group("Band 8").desc("Level inside this band where its dynamic movement starts.");
    B8_P = P::choice("b8_place", "Band 8 place", PLACES, 0).group("Band 8").desc("Which part of the stereo image this band touches.");
}

pub const BANDS: usize = 8;
/// Parameter indices of one band.
#[derive(Clone, Copy)]
pub struct Ids {
    pub f: usize,
    pub g: usize,
    pub q: usize,
    pub dyn_: usize,
    pub kind: usize,
    pub thresh: usize,
    pub place: usize,
}
macro_rules! ids {
    ($f:ident $g:ident $q:ident $d:ident $t:ident $th:ident $p:ident) => {
        Ids { f: $f, g: $g, q: $q, dyn_: $d, kind: $t, thresh: $th, place: $p }
    };
}
pub const IDS: [Ids; BANDS] = [
    ids!(LOW_F LOW_G LOW_Q LOW_D LOW_T LOW_TH LOW_P),
    ids!(LM_F LM_G LM_Q LM_D LM_T LM_TH LM_P),
    ids!(HM_F HM_G HM_Q HM_D HM_T HM_TH HM_P),
    ids!(HIGH_F HIGH_G HIGH_Q HIGH_D HIGH_T HIGH_TH HIGH_P),
    ids!(B5_F B5_G B5_Q B5_D B5_T B5_TH B5_P),
    ids!(B6_F B6_G B6_Q B6_D B6_T B6_TH B6_P),
    ids!(B7_F B7_G B7_Q B7_D B7_T B7_TH B7_P),
    ids!(B8_F B8_G B8_Q B8_D B8_T B8_TH B8_P),
];
pub const NAMES: [&str; BANDS] = ["Low", "Low mid", "High mid", "High", "Band 5", "Band 6", "Band 7", "Band 8"];
/// Edited in the picture, so they get no knob of their own.
pub const IN_PICTURE: std::ops::Range<usize> = LOW_T..B8_P + 1;
