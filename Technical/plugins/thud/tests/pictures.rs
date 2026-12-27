//! Not a test: draws the Movement panel for documentation. `cargo test -p ct-thud -- --ignored panel`.
use ct_core::Source;
use ct_test::movement_shot;

#[test]
#[ignore = "draws pictures"]
fn panel() {
    let all = [Source::Lfo(0), Source::Steps, Source::Loop, Source::Follow, Source::Pressure, Source::Camera(0)];
    for (k, s) in all.into_iter().enumerate() {
        println!("{}", movement_shot(&ct_thud::PLUGIN, None, s, k % 2 == 0, &format!("movement_{}.png", s.id())).display());
    }
}
