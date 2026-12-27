//! Runs the two hand networks with `tract`, a Rust inference library, so nothing has to be
//! installed. The networks are part of the program; see `assets/README.md` for their origin.

use crate::hand::{self, POINTS, Raw};
use crate::palm;
use std::sync::Arc;
use tract_tflite::prelude::*;

/// What the tracker needs from the networks. Tests put known hands behind it.
pub trait Nets: Send + Sync {
    /// Takes a 192 by 192 RGB picture, returns box and point fields and the scores, per anchor.
    fn palms(&self, input: Vec<f32>) -> Result<(Vec<f32>, Vec<f32>), String>;
    /// Takes a 224 by 224 RGB crop.
    fn hand(&self, input: Vec<f32>) -> Result<Raw, String>;
}

type Plan = Arc<TypedRunnableModel>;

pub struct MediaPipe {
    palm: Plan,
    hand: Plan,
}

static PALM: &[u8] = include_bytes!("../assets/hand_detector.tflite");
static HAND: &[u8] = include_bytes!("../assets/hand_landmarks_detector.tflite");

fn plan(name: &str, mut bytes: &[u8], side: usize, outputs: &[usize]) -> Result<Plan, String> {
    let fail = |e: TractError| format!("the {name} network does not load: {e:#}");
    let model = tract_tflite::tflite().model_for_read(&mut bytes).map_err(fail)?;
    let input = model.input_fact(0).map_err(fail)?.shape.as_concrete().map(<[usize]>::to_vec);
    if input != Some(vec![1, side, side, 3]) {
        return Err(format!("the {name} network expects {input:?}, not a picture of {side} by {side}"));
    }
    let found: Vec<usize> = (0..model.outputs.len())
        .map(|i| model.output_fact(i).ok().and_then(|f| f.shape.as_concrete().map(|s| s.iter().product())).unwrap_or(0))
        .collect();
    if found != outputs {
        return Err(format!("the {name} network answers with {found:?} numbers, not {outputs:?}"));
    }
    model.into_optimized().map_err(fail)?.into_runnable().map_err(fail)
}

fn run(p: &Plan, side: usize, input: Vec<f32>) -> Result<Vec<Vec<f32>>, String> {
    let fail = |e: TractError| format!("hand tracking failed: {e:#}");
    let t = Tensor::from_shape(&[1, side, side, 3], &input).map_err(fail)?;
    let out = p.run(tvec!(t.into())).map_err(fail)?;
    out.iter().map(|v| Ok(v.to_plain_array_view::<f32>().map_err(fail)?.iter().copied().collect())).collect()
}

impl MediaPipe {
    /// Takes a moment: call it from a background thread.
    pub fn load() -> Result<Self, String> {
        const A: usize = palm::ANCHORS;
        const P: usize = POINTS * 3;
        Ok(Self {
            palm: plan("palm", PALM, palm::INPUT, &[A * palm::FIELDS, A])?,
            hand: plan("hand", HAND, hand::INPUT, &[P, 1, 1, P])?,
        })
    }
}

fn points(v: &[f32]) -> hand::Points {
    std::array::from_fn(|i| std::array::from_fn(|k| v[i * 3 + k]))
}

impl Nets for MediaPipe {
    fn palms(&self, input: Vec<f32>) -> Result<(Vec<f32>, Vec<f32>), String> {
        let mut o = run(&self.palm, palm::INPUT, input)?;
        let scores = o.swap_remove(1);
        Ok((o.swap_remove(0), scores))
    }
    fn hand(&self, input: Vec<f32>) -> Result<Raw, String> {
        // Landmarks, "is there a hand", "is it a right one", metric landmarks. The middle two
        // are already between 0 and 1.
        let o = run(&self.hand, hand::INPUT, input)?;
        Ok(Raw { points: points(&o[0]), metric: points(&o[3]), confidence: o[1][0], right: o[2][0] })
    }
}
