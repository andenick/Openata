//! Measures plugins for quality, consistency, usefulness, accuracy of simulation and accuracy of
//! modulation. `Technical/docs/EVALUATION.md` says what each number means and what it cannot tell.
//!
//! The method is `Inputs/research/22_evaluation_method.md`. What must be true of every plugin is
//! checked by `ct_test::standard`; this crate measures what that battery does not.

pub mod case;
pub mod consistency;
pub mod engine;
pub mod limits;
pub mod listen;
pub mod measure;
pub mod modulation;
pub mod quality;
pub mod reference;
pub mod report;
pub mod stage;
pub mod travel;
pub mod useful;
pub mod words;

use report::Card;
use stage::Stage;

/// Everything about one plugin. `thorough` takes several times as long: 256 random settings instead
/// of 64, and knobs in 20 moves even if the plugin is heavy.
pub fn evaluate(plugin: &'static ct_ui::Plugin, threads: usize, thorough: bool, when: &str) -> Card {
    let t = std::time::Instant::now();
    let stage = Stage::new(plugin, threads);
    let case = case::Case::new(&stage);
    let mut rows = quality::run(&case);
    let (knobs, table) = travel::run(&case, thorough);
    rows.extend(consistency::run(&case));
    rows.extend(knobs);
    rows.extend(useful::run(&case, thorough));
    rows.extend(modulation::run(&case));
    rows.extend(reference::run(&stage));
    rows.push(quality::faults(&case));
    rows.sort_by_key(|r| r.theme);
    let d = &plugin.def;
    Card {
        slug: d.slug.into(),
        name: d.name.into(),
        kind: if d.kind == ct_core::Kind::Effect { "effect" } else { "instrument" }.into(),
        when: when.into(),
        rows,
        more: format!("Sound for the click tests: {}{}\n\n{table}", case.calm.setting.name, if case.calm.holds { ", held" } else { ", struck before every jump" }),
        cost: format!("{:.0} s of sound, {:.0} s of processor time, {:.0} s on the clock with {threads} threads", stage.seconds_rendered(), stage.cpu_used(), t.elapsed().as_secs_f32()),
    }
}
