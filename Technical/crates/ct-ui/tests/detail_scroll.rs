//! Exercise the editor through egui, without a window, host, audio device or preferences file.
use ct_core::{Family, HostParam, Kind, P, PluginDef, Shared};
use ct_ui::egui::{Event, Id, MouseWheelSource, MouseWheelUnit, TouchPhase};
use ct_ui::{Headless, Plugin, Pos2, editor::layout, pos2, vec2};
use std::sync::Arc;

// Five 76-point cells force each group onto its own row. The last knob
// deliberately has no host ID, as with Openata's editor-only controls.
fn fixture(rows: usize, mapped: bool) -> &'static Plugin {
    let count = 8 + 5 * rows;
    let mut params = Vec::new();
    for i in 0..count {
        let id = format!("knob_{i}").leak();
        let group = format!("Group {}", i.saturating_sub(8) / 5).leak();
        let mut p = P::pct(id, id, 0.5).group(group);
        if mapped {
            p.host = Some(Box::leak(Box::new(HostParam {
                number: (i + 1 != count).then_some(1000 + i as u32 * 10),
                automatable: true,
                modes: 0,
                defaults: &[],
                targets: &[],
            })));
        }
        params.push(p);
    }
    Box::leak(Box::new(Plugin {
        def: PluginDef {
            slug: "grid",
            name: "Grid",
            kind: Kind::Effect,
            family: Family::Utility,
            tagline: "",
            guide: "",
            params: params.leak(),
            presets: &[],
            bank: "",
            meters: &[],
            sidechain: false,
            new: || unreachable!(),
        },
        hero: |_| {},
        hero_params: &[],
    }))
}

fn wheel(ui: &mut Headless, at: Pos2, amount: f32) {
    ui.frame(vec![Event::PointerMoved(at)]);
    ui.frame(vec![Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        source: MouseWheelSource::Unknown,
        phase: TouchPhase::Move,
        delta: vec2(0., amount),
        modifiers: Default::default(),
    }]);
    for _ in 0..60 {
        ui.frame(vec![]);
    }
}

fn center(ui: &Headless, i: usize) -> Pos2 {
    ui.ctx
        .read_response(Id::unique(("ctl", i)))
        .unwrap()
        .rect
        .center()
}

#[test]
fn only_tall_openata_grids_scroll() {
    for rows in 1..=11 {
        let old = layout(fixture(rows, false));
        let new = layout(fixture(rows, true));
        assert_eq!(old.size.y, 558. + (rows - 1) as f32 * 122.);
        assert_eq!(new.size, vec2(old.size.x, old.size.y.min(884.)));
        assert_eq!(new.macros, old.macros);
        assert_eq!(new.groups.len(), old.groups.len());
        for (a, b) in old.groups.iter().zip(&new.groups) {
            assert_eq!(a.rect, b.rect);
            assert_eq!(a.cells, b.cells);
        }
    }
}

#[test]
fn small_grids_and_pinned_macros_keep_wheel_edits() {
    for (rows, index) in [(1, 8), (11, 0)] {
        let p = fixture(rows, true);
        let state = Arc::new(Shared::new(p.def.params));
        let mut ui = Headless::new(p, state.clone(), false, 1.);
        ui.frame(vec![]);
        let knob = center(&ui, index);
        wheel(&mut ui, knob, -100.);
        assert!(state.norm(index) < 0.5);
        assert_eq!(center(&ui, index), knob);
        assert!(state.undo().is_some());
        assert_eq!(state.norm(index), 0.5);
    }
}

#[test]
fn scrolling_over_a_knob_reaches_the_last_row_without_editing() {
    let p = fixture(11, true);
    let state = Arc::new(Shared::new(p.def.params));
    let mut ui = Headless::new(p, state.clone(), true, 1.);
    ui.frame(vec![]);
    let first = center(&ui, 8);
    let pinned = center(&ui, 0);
    let last = p.def.params.len() - 1;
    assert!(center(&ui, last).y > ui.editor.size().y);
    wheel(&mut ui, first, -1600.);
    assert_eq!(center(&ui, 0), pinned);
    let bottom = center(&ui, last);
    assert!(bottom.y < ui.editor.size().y - 30. && bottom.y > first.y);
    wheel(&mut ui, bottom, -100.);
    assert!(state.edits.is_empty());
    assert!((0..=last).all(|k| state.norm(k) == 0.5));
    ui.drag(bottom, bottom - vec2(0., 35.), Default::default());
    assert!(state.norm(last) > 0.6);
    assert!((0..last).all(|k| state.norm(k) == 0.5));
    ui.drag(pinned, pinned - vec2(0., 35.), Default::default());
    assert!(state.norm(0) > 0.6);
    assert!(state.undo().is_some());
    assert_eq!(state.norm(0), 0.5);
    assert!(state.norm(last) > 0.6);
}

#[test]
fn tab_brings_the_next_partly_clipped_row_into_view() {
    let p = fixture(9, true);
    let state = Arc::new(Shared::new(p.def.params));
    let mut ui = Headless::new(p, state.clone(), true, 1.);
    ui.frame(vec![]);
    let next = 8 + 3 * 5usize;
    let previous_value = Id::unique(("val", next - 1));
    let bottom = ui.editor.size().y - 30.;
    assert!(
        ui.ctx
            .read_response(Id::unique(("val", next)))
            .unwrap()
            .rect
            .bottom()
            > bottom
    );
    ui.ctx.memory_mut(|m| m.request_focus(previous_value));
    ui.frame(vec![Event::Key {
        key: ct_ui::egui::Key::Tab,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    }]);
    for _ in 0..30 {
        ui.frame(vec![]);
    }
    assert!(ui.ctx.memory(|m| m.has_focus(Id::unique(("ctl", next)))));
    assert!(
        ui.ctx
            .read_response(Id::unique(("val", next)))
            .unwrap()
            .rect
            .bottom()
            < bottom
    );
    assert!(state.edits.is_empty());
}

#[test]
fn dragging_the_scrollbar_preserves_controls_and_declined_zoom_keeps_bounds() {
    let p = fixture(9, true);
    let state = Arc::new(Shared::new(p.def.params));
    let mut ui = Headless::new(p, state.clone(), false, 1.25);
    ui.frame(vec![]);
    ui.frame(vec![]);
    let size = ui.editor.size();
    ui.editor.request_size(1.25, false);
    assert_eq!(ui.editor.resize_to, Some(size * 1.25));
    ui.editor.acknowledge_resize(false);
    assert_eq!(ui.editor.size(), size);
    assert_eq!(ui.editor.prefs.zoom, 1.);
    ui.drag(
        pos2(size.x - 5., 430.),
        pos2(size.x - 5., 836.),
        Default::default(),
    );
    assert!(center(&ui, p.def.params.len() - 1).y < size.y - 30.);
    assert!(state.edits.is_empty());
}
