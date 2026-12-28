//! Runs the two hand networks with `tract`, a Rust inference library, so nothing has to be
//! installed. The networks are part of the program; see `assets/README.md` for their origin.

use crate::hand::{self, POINTS, Raw};
use crate::palm;
use std::sync::Arc;
use tract_tflite::internal::*;
use tract_tflite::prelude::*;
use tract_tflite::internal::tract_core::ops::logic::Iff;

/// What the tracker needs from the networks. Tests put known hands behind it.
pub trait Nets: Send + Sync {
    /// Takes a 192 by 192 RGB picture, returns box and point fields and the scores, per anchor.
    fn palms(&self, input: Vec<f32>) -> Result<(Vec<f32>, Vec<f32>), String>;
    /// Takes a 224 by 224 RGB crop.
    fn hand(&self, input: Vec<f32>) -> Result<Raw, String>;
}

/// `x` where it is positive, `x` times a factor per channel where it is not.
///
/// The library builds this from a comparison, a product and a selection, which took four fifths
/// of the palm detector's time. One loop over the last axis does the same.
#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct PRelu;

impl Op for PRelu {
    fn name(&self) -> StaticName {
        "PRelu".into()
    }
    op_as_typed_op!();
}
impl EvalOp for PRelu {
    op_out_of_plan!();
    fn eval(&self, _: &EvalContext, inputs: TVec<TValue>) -> TractResult<TVec<TValue>> {
        let (x, factor) = args_2!(inputs);
        let mut x = x.into_tensor();
        let factor = factor.to_plain_array_view::<f32>()?;
        let factor = factor.as_slice().context("factors lie in one piece")?;
        let mut view = x.to_plain_array_view_mut::<f32>()?;
        let values = view.as_slice_mut().context("values lie in one piece")?;
        ensure!(!factor.is_empty() && values.len() % factor.len() == 0);
        for row in values.chunks_exact_mut(factor.len()) {
            for (v, f) in row.iter_mut().zip(factor) {
                *v *= if *v >= 0.0 { 1.0 } else { *f };
            }
        }
        Ok(tvec!(x.into()))
    }
}
impl TypedOp for PRelu {
    fn output_facts(&self, inputs: &[&TypedFact]) -> TractResult<TVec<TypedFact>> {
        let (x, factor) = (inputs[0], inputs[1]);
        ensure!(x.datum_type == f32::datum_type() && factor.datum_type == f32::datum_type());
        // One factor per channel, channels last.
        ensure!(factor.shape.last() == x.shape.last() && factor.shape.volume() == *x.shape.last().context("a scalar")?);
        Ok(tvec!(x.datum_type.fact(x.shape.clone())))
    }
    as_op!();
}

/// Puts [`PRelu`] in place of the three steps. Returns how many it found.
fn fuse(model: &mut TypedModel) -> TractResult<usize> {
    let mut found = 0;
    for id in 0..model.nodes.len() {
        let node = &model.nodes[id];
        if !node.op_is::<Iff>() {
            continue;
        }
        let [test, x, scaled] = node.inputs[..] else { continue };
        let (test, scaled) = (model.node(test.node), model.node(scaled.node));
        let same = test.op.name() == "GTE" && test.inputs[0] == x && scaled.op.name() == "Mul" && scaled.inputs[0] == x;
        if same {
            let patch = TypedModelPatch::replace_single_op(model, node, &[x, scaled.inputs[1]], PRelu)?;
            patch.apply(model)?;
            found += 1;
        }
    }
    Ok(found)
}

type Plan = Arc<TypedRunnableModel>;

pub struct MediaPipe {
    palm: Plan,
    hand: Plan,
}

static PALM: &[u8] = include_bytes!("../assets/hand_detector.tflite");
static HAND: &[u8] = include_bytes!("../assets/hand_landmarks_detector.tflite");

fn plan(name: &str, mut bytes: &[u8], side: usize, outputs: &[usize], fused: bool) -> Result<Plan, String> {
    let fail = |e: TractError| format!("the {name} network does not load: {e:#}");
    let mut model = tract_tflite::tflite().model_for_read(&mut bytes).map_err(fail)?;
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
    if fused {
        fuse(&mut model).map_err(fail)?;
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
            palm: plan("palm", PALM, palm::INPUT, &[A * palm::FIELDS, A], true)?,
            hand: plan("hand", HAND, hand::INPUT, &[P, 1, 1, P], true)?,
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
        Ok(Raw { points: points(&o[0]), metric: points(&o[3]), confidence: o[1][0], looks_right: o[2][0] })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_faster_graph_gives_the_same_answers() {
        let mut m = tract_tflite::tflite().model_for_read(&mut &*PALM).unwrap();
        assert_eq!(fuse(&mut m).unwrap(), 31, "every PReLU of the palm detector");
        let sizes = [palm::ANCHORS * palm::FIELDS, palm::ANCHORS];
        let [a, b] = [false, true].map(|fused| plan("palm", PALM, palm::INPUT, &sizes, fused).unwrap());
        // Drawn hands with fine structure, so that both signs occur everywhere.
        let f = crate::synth::draw(&crate::synth::demo(2.0), 2.0);
        let mut input = crate::geometry::Letterbox::new(f.w, f.h, palm::INPUT).fit(&f, palm::INPUT);
        input.iter_mut().enumerate().for_each(|(k, v)| *v = (*v + 0.1 * ((k * 7919 % 101) as f32 / 101.0 - 0.5)).clamp(0.0, 1.0));
        let (a, b) = (run(&a, palm::INPUT, input.clone()).unwrap(), run(&b, palm::INPUT, input).unwrap());
        let worst = a.iter().flatten().zip(b.iter().flatten()).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        let largest = a.iter().flatten().map(|v| v.abs()).fold(0.0, f32::max);
        println!("fused against original graph: largest difference {worst:.1e} on values up to {largest:.0}");
        assert!(worst < 1e-2 && largest > 1.0);
    }
}
