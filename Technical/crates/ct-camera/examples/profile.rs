use std::collections::BTreeMap;
use tract_tflite::prelude::*;
fn main() -> TractResult<()> {
    for (f, n) in [("hand_detector", 192), ("hand_landmarks_detector", 224)] {
        let m = tract_tflite::tflite().model_for_path(format!("Technical/crates/ct-camera/assets/{f}.tflite"))?;
        let mut raw = BTreeMap::new();
        for x in &m.nodes { *raw.entry(x.op.name().to_string()).or_insert(0) += 1; }
        println!("{f} before: {raw:?}");
        let m = m.into_optimized()?.into_runnable()?;
        let input = || -> TValue { Tensor::from_shape(&[1, n, n, 3], &vec![0.4f32; n * n * 3]).unwrap().into() };
        let mut t: BTreeMap<String, (usize, f64)> = BTreeMap::new();
        let mut slow = vec![];
        for k in 0..6 {
            let mut s = m.spawn()?;
            s.run_plan_with_eval(tvec!(input()), |sess, st, node, input| {
                let i = std::time::Instant::now();
                let r = tract_tflite::internal::tract_core::plan::eval(sess, st, node, input);
                let e = i.elapsed().as_secs_f64() * 1000.0;
                if k > 0 { let x = t.entry(node.op.name().to_string()).or_default(); x.0 += 1; x.1 += e; }
                if k == 5 { slow.push((e, format!("{} {} {:?}", node.name, node.op.name(), node.outputs[0].fact.shape))); }
                r
            })?;
        }
        let mut v: Vec<_> = t.into_iter().collect(); v.sort_by(|a, b| b.1.1.total_cmp(&a.1.1));
        for (k, (c, ms)) in v { println!("{:>8.2} ms {:>4} {k}", ms / 5.0, c / 5); }
        slow.sort_by(|a, b| b.0.total_cmp(&a.0));
        for x in slow.iter().take(8) { println!("   {:.2} {}", x.0, x.1.chars().take(170).collect::<String>()); }
    }
    Ok(())
}
