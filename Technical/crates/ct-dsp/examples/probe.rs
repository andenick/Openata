use ct_dsp::{filter::*, measure::*};
fn main() {
    for sr in [48000.0f32, 96000.0] { for f in [100.0f32, 1000.0, 5000.0] { for r in [1.0f32, 1.005, 1.01, 1.02, 1.05, 1.1, 1.15, 1.2] {
        let mut l = Ladder::new(); l.prepare(sr); l.set(f, r); l.tick(0.1);
        let y: Vec<f32> = (0..(sr*3.0) as usize).map(|_| l.tick(0.0)).collect();
        let y=&y[(sr*2.0) as usize..];
        println!("{sr} {f} r={r} cents {:.2} peak {:.3}", cents(partial_hz(y,f,1.0,sr), f), peak(y));
    }}}
}
