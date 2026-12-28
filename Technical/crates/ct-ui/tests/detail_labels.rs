//! Inspect the text actually painted in a 76-point detail cell.
use ct_core::{Family, HostParam, P, Shared};
use ct_ui::controls::{ControlMem, control};
use ct_ui::egui::{Context, Event, RawInput, Shape};
use ct_ui::{Rect, Theme, pos2, theme, vec2};

static HOST: HostParam = HostParam {
    number: Some(1000),
    automatable: true,
    modes: 0,
    defaults: &[],
    targets: &[],
};
static WINDOW_ONLY: HostParam = HostParam {
    number: None,
    ..HOST
};
static INACTIVE: HostParam = HostParam {
    targets: &[None],
    ..HOST
};

fn paint(spec: P, big: bool, hover: bool) -> Vec<String> {
    let ctx = Context::default();
    theme::install(&ctx);
    let th = Theme::new(Family::Tone, true);
    let mut mem = ControlMem::new(false);
    let sh = Shared::new(Box::leak(Box::new([spec])));
    let cell = Rect::from_min_size(
        pos2(16., 16.),
        if big { vec2(92., 108.) } else { vec2(76., 84.) },
    );
    let mut texts = Vec::new();
    for frame in 0..if hover { 8 } else { 1 } {
        let input = RawInput {
            time: Some(frame as f64 * 0.25),
            screen_rect: Some(Rect::from_min_size(pos2(0., 0.), vec2(450., 300.))),
            events: if hover && frame == 0 {
                vec![Event::PointerMoved(pos2(54., 76.))]
            } else {
                vec![]
            },
            ..Default::default()
        };
        let output = ctx.run_ui(input, |ui| control(ui, cell, &sh, 0, &th, &mut mem, big));
        for shape in &output.shapes {
            if let Shape::Text(t) = &shape.shape {
                texts.push(t.galley.job.text.clone());
            }
        }
        output.drop_without_applying_deltas();
    }
    assert_eq!(sh.specs[0].name, spec.name);
    assert_eq!(sh.specs[0].host_id(0), spec.host_id(0));
    assert_eq!(sh.plain(0), spec.default);
    assert!(sh.edits.is_empty());
    texts
}

#[test]
fn repeated_headings_leave_the_number_and_role_visible() {
    for (group, full, caption) in [
        ("Bands", "Bands · Band 5 dyn", "Band 5 dyn"),
        ("Bands", "Bands · Band 5 thresh", "Band 5 thresh"),
        ("Bands", "Bands · Band 8 place", "Band 8 place"),
        ("Resonances", "Resonances · Match level", "Match level"),
        ("Moving string", "Moving string · Scan path", "Scan path"),
        ("Multi", "Multi · Structure", "Structure"),
        (
            "Additive Synth",
            "Additive Synth · Partial 16",
            "Partial 16",
        ),
    ] {
        let mut p = P::pct("amount", full, 0.5).group(group);
        p.host = Some(&WINDOW_ONLY);
        let labels = paint(p, false, false);
        assert!(labels.contains(&caption.to_owned()), "{labels:?}");
        assert!(labels.contains(&p.format(p.default)), "{labels:?}");
    }
}

#[test]
fn touch_distinguishes_axes_and_roles_without_renaming_host_controls() {
    for (target, depth, axis) in [
        ("Press to", "Press", "Press"),
        ("Slide to", "Slide", "Y Slide"),
        ("Side to", "Side", "X Side"),
    ] {
        let mut choice = P::choice("target", target, &["Tone", "Motion"], 0).group("Touch");
        choice.host = Some(&HOST);
        let labels = paint(choice, false, false);
        assert!(labels.contains(&format!("{axis} target")));
        assert!(labels.contains(&"Tone".to_owned()));
        let mut knob = P::pct("depth", depth, 0.5).group("Touch");
        knob.host = Some(&HOST);
        assert!(paint(knob, false, false).contains(&format!("{axis} depth")));
        assert!(paint(knob, true, false).contains(&depth.to_owned()));
        knob.host = Some(&INACTIVE);
        let labels = paint(knob, false, false);
        assert!(labels.contains(&format!("{axis} depth")));
        assert!(labels.contains(&"Inactive".to_owned()));
    }
}

#[test]
fn full_name_is_available_on_hover_and_unrelated_prefixes_are_kept() {
    let mut p = P::toggle("take", "One take per key", true).group("Takes");
    p.host = Some(&HOST);
    let labels = paint(p, false, true);
    for text in ["1 take per key", "One take per key", "On"] {
        assert!(labels.iter().any(|s| s == text), "{labels:?}");
    }
    let mut other = P::pct("cut", "A · Cut", 0.5).group("B");
    other.host = Some(&HOST);
    assert!(paint(other, false, false).contains(&other.name.to_owned()));
    other.group = "A";
    other.host = None;
    assert!(paint(other, false, false).contains(&other.name.to_owned()));
}
