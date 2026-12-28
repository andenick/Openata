#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use ct_camera::capture::{Source, cameras};
use ct_camera::engine::{Engine, HandState};
use ct_camera::settings::Settings;
use ct_camera::ui;
use ct_core::camera::CHANNELS;
use std::time::{Duration, Instant};

const HELP: &str = "\
common-tone-camera: your hands and your room as modulation for Common Tone plugins

  (no options)         open the window; the camera stays off until you press Start
  --headless           run without a window, with the settings saved by the window.
                       This switches the camera on. Stop with Ctrl+C
  --camera <name>      use this camera (default: the saved one, else the first)
  --source <path>      use a picture, or a folder of pictures played in name order,
                       instead of the camera
  --demo               use drawn hands that move by themselves, instead of the camera
  --seconds <n>        with --headless: stop after n seconds
  --list               list the cameras
  --help               this text

Pictures are never stored or sent. Only the numbers leave this program: to the
plugins, and if you switch it on, to OSC on this computer and to a MIDI port.";

/// A windowed program has no console on Windows. Borrow the one it was started from, if any.
#[cfg(all(windows, not(debug_assertions)))]
fn console() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn AttachConsole(process: u32) -> i32;
    }
    // SAFETY: no pointers; failure means that there is no console, which is fine.
    unsafe { AttachConsole(u32::MAX) };
}
#[cfg(not(all(windows, not(debug_assertions))))]
fn console() {}

struct Args {
    headless: bool,
    source: Option<Source>,
    seconds: Option<f32>,
}

fn args() -> Result<Option<Args>, String> {
    let mut a = Args { headless: false, source: None, seconds: None };
    let mut it = std::env::args().skip(1);
    while let Some(x) = it.next() {
        let mut value = || it.next().ok_or(format!("{x} needs a value"));
        match x.as_str() {
            "--headless" => a.headless = true,
            "--demo" => a.source = Some(Source::Demo),
            "--source" => a.source = Some(Source::Files(value()?.into())),
            "--camera" => a.source = Some(Source::Camera(value()?)),
            "--seconds" => a.seconds = Some(value()?.parse().map_err(|_| "--seconds needs a number")?),
            "--list" => {
                let c = cameras()?;
                println!("{}", if c.is_empty() { "No camera found".into() } else { c.iter().map(|c| c.name.clone()).collect::<Vec<_>>().join("\n") });
                return Ok(None);
            }
            "--help" | "-h" => {
                println!("{HELP}");
                return Ok(None);
            }
            _ => return Err(format!("unknown option {x}; try --help")),
        }
    }
    Ok(Some(a))
}

fn headless(a: Args) -> Result<(), String> {
    let settings = Settings::load(&Settings::path());
    let source = a.source.unwrap_or(Source::Camera(settings.camera.clone()));
    let mut e = Engine::new(settings);
    e.start(source);
    let begin = Instant::now();
    let mut told = false;
    loop {
        std::thread::sleep(Duration::from_millis(100));
        let v = e.view();
        if let Some(e) = v.error {
            return Err(e);
        }
        if !told && v.count > 0 {
            told = true;
            println!("{}", v.source);
            if let HandState::Unavailable(e) = &v.hands {
                println!("Hand tracking is unavailable: {e}");
            }
        }
        if a.seconds.is_some_and(|s| begin.elapsed().as_secs_f32() >= s) {
            println!("{} pictures, {:.1} a second, {:.1} ms each (palm search {:.1} ms, landmarks {:.1} ms)", v.count, v.per_second, v.total_ms, v.palm_ms, v.hand_ms);
            for (c, x) in CHANNELS.iter().zip(v.values) {
                println!("{:<14} {x:.3}", c.0);
            }
            e.finish();
            return Ok(());
        }
    }
}

fn window(source: Option<Source>) -> Result<(), String> {
    let viewport = egui::ViewportBuilder::default().with_title("Common Tone Camera").with_app_id("common-tone-camera").with_inner_size(ui::SIZE).with_min_inner_size(ui::SIZE);
    let options = eframe::NativeOptions { viewport, renderer: eframe::Renderer::Glow, ..Default::default() };
    let open = move || eframe::run_native("common-tone-camera", options, Box::new(move |cc| Ok(Box::new(ui::App::new(&cc.egui_ctx, Settings::path(), source)))))
        .map_err(|e| format!("the window does not open: {e}"));
    // The window library panics when a system library is missing, which happens on small Linux
    // installations. Its message goes out first; this says what to do.
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(open)).unwrap_or(Err(if cfg!(target_os = "linux") {
        "the window stopped. If a library is named above, install it (often libxkbcommon-x11-0). --headless works without a window".into()
    } else {
        "the window stopped unexpectedly".into()
    }))
}

fn main() {
    console();
    let result = args().and_then(|a| match a {
        None => Ok(()),
        Some(a) if a.headless => headless(a),
        Some(a) => window(a.source),
    });
    if let Err(e) = result {
        eprintln!("common-tone-camera: {e}");
        std::process::exit(1);
    }
}
