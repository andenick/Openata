//! Musical sync lives with the device. Host audio settings are read-only.
use crate::{
    controls::button,
    theme::{Theme, bold},
};
use ct_core::{Shared, clock::LocalTime};
use egui::{DragValue, Popup, Rect, RichText, Ui};
use std::sync::atomic::Ordering::Relaxed;

pub fn show(ui: &mut Ui, rect: Rect, sh: &Shared, th: &Theme) {
    let clock = &sh.clock;
    let local = clock.local();
    let host = clock.host_bpm();
    let meter = clock.host_meter();
    let (num, den) = meter.unwrap_or((4, 4));
    let mut value = local.unwrap_or(LocalTime {
        bpm: host.unwrap_or(120.).clamp(1., 999.),
        numerator: num.clamp(1, 99),
        denominator: if den.is_power_of_two() && den <= 64 {
            den
        } else {
            4
        },
    });
    let mut follow = local.is_none();
    let status = if !follow {
        format!(
            "Local  ·  {:.2} BPM  ·  {}/{}",
            value.bpm, value.numerator, value.denominator
        )
    } else if let Some(bpm) = host {
        format!("Host  ·  {bpm:.2} BPM  ·  {num}/{den}")
    } else {
        "Clock  ·  Follow host".into()
    };
    let resp = if rect.height()>35. {
        let resp = button(ui,rect,"Clock and host settings","",th,false,true);
        let p = ui.painter();
        let a = rect.left_center()+egui::vec2(11.,0.);
        p.text(a-egui::vec2(0.,8.),egui::Align2::LEFT_CENTER,
            if follow { "FOLLOW HOST" } else { "LOCAL CLOCK" }, bold(10.5), th.text);
        let info = format!("{:.2} BPM   ·   {}/{}",value.bpm,value.numerator,value.denominator);
        p.text(a+egui::vec2(0.,8.),egui::Align2::LEFT_CENTER,&info,crate::theme::mono(12.),if th.dark {th.field} else {th.text});
        for dx in [-3.5,3.5] {
            let c = rect.right_center()-egui::vec2(14.,8.);
            p.line_segment([c+egui::vec2(dx,-1.5),c+egui::vec2(0.,1.5)],(1.3,th.text));
        }
        resp.widget_info(||egui::WidgetInfo::labeled(egui::Role::Button,true,&status));
        resp
    } else { button(
        ui,
        rect,
        "Clock and host settings",
        &status,
        th,
        !follow,
        true,
    )};
    Popup::menu(&resp).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.set_width(272.);
        ui.label(RichText::new("Device clock").font(bold(14.)));
        let mut changed = ui.checkbox(&mut follow, "Follow host tempo and meter").changed();
        let tempo = host.map_or_else(|| "120 BPM fallback".into(), |b| format!("{b:.2} BPM"));
        let signature = meter.map_or_else(|| "4/4 fallback".into(), |(a,b)| format!("{a}/{b}"));
        ui.label(format!("Host   {tempo}   ·   {signature}"));
        if !follow {
            ui.horizontal(|ui| {
                changed |= ui.add(DragValue::new(&mut value.bpm).range(1.0..=999.).speed(0.1).fixed_decimals(2).suffix(" BPM")).changed();
                changed |= ui.add(DragValue::new(&mut value.numerator).range(1..=99)).changed();
                ui.label("/");
                egui::ComboBox::from_id_salt("clock-denominator")
                    .width(50.).selected_text(value.denominator.to_string()).show_ui(ui, |ui| {
                        for d in [1,2,4,8,16,32,64] {
                            changed |= ui.selectable_value(&mut value.denominator,d,d.to_string()).changed();
                        }
                    });
            });
            ui.small("This device keeps its own beat. Playback still starts and stops with the host.");
        }
        if changed {
            sh.set_clock((!follow).then_some(value));
        }
        ui.separator();
        ui.label(RichText::new("Host audio").font(bold(13.)));
        let max = clock.maximum.load(Relaxed);
        let n = clock.frames.load(Relaxed);
        if max > 0 {
            ui.label(format!("{} Hz   ·   {max} frames maximum", sh.viz.sample_rate.get()));
            if n > 0 { ui.label(format!("Last audio block   {n} frames")); }
        } else {
            ui.label("Waiting for audio activation");
        }
        ui.small("Change the sample rate and hardware buffer in the host’s audio settings. Block sizes can vary during playback.");
    });
    resp.on_hover_text("Clock settings and host audio format");
}
