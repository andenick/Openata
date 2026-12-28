//! Handing files to other programs: by dragging, and by showing them in the system's file window.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Whether files can be dragged out of our window. Live exists only on these two systems.
pub const CAN: bool = cfg!(any(windows, target_os = "macos"));

/// Starts dragging. On Windows this returns when the files were dropped, or the drag was given up;
/// on macOS at once.
#[cfg(any(windows, target_os = "macos"))]
pub fn start(window: &eframe::Frame, files: Vec<PathBuf>) -> Result<(), String> {
    // Absolute paths only; on Windows without the \\?\ that Explorer and Live do not understand.
    let files: Vec<PathBuf> = files.into_iter().map(|f| std::path::absolute(&f).unwrap_or(f)).collect();
    if let Some(f) = files.iter().find(|f| !f.is_file()) {
        return Err(format!("{} is not there any more", f.display()));
    }
    drag::start_drag(window, drag::DragItem::Files(files), drag::Image::Raw(picture()), |_, _| (), drag::Options::default())
        .map_err(|e| format!("Dragging did not start ({e}). Add it to the User Library instead, and take it from there in Live."))
}
#[cfg(not(any(windows, target_os = "macos")))]
pub fn start(_: &eframe::Frame, _: Vec<PathBuf>) -> Result<(), String> {
    Err("Dragging into other programs works on Windows and macOS".into())
}

/// A small sheet with two bars, like two devices in a Rack, as pixels: the program's own sign.
pub fn sign(size: usize) -> Vec<u8> {
    let unit = |k: usize| k * 36 / size;
    (0..size * size)
        .flat_map(|k| {
            let (x, y) = (unit(k % size), unit(k / size));
            let edge = x < 2 || y < 2 || x >= 34 || y >= 34;
            let bar = (8..28).contains(&x) && ((9..15).contains(&y) || (21..27).contains(&y));
            if edge || bar { [0x12, 0x1C, 0x1A, 0xFF] } else { [0x9C, 0xF9, 0xD9, 0xFF] }
        })
        .collect()
}
/// What hangs on the pointer while dragging.
#[cfg(any(windows, target_os = "macos", test))]
fn picture() -> Vec<u8> {
    const S: usize = 36;
    let mut out = vec![];
    let mut e = png::Encoder::new(&mut out, S as u32, S as u32);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    if let Ok(mut w) = e.write_header() {
        let _ = w.write_image_data(&sign(S));
    }
    out
}

/// Opens Explorer, Finder or the desktop's file window at a file or folder.
pub fn show(p: &Path) -> Result<(), String> {
    let p = std::path::absolute(p).unwrap_or(p.into());
    if !p.exists() {
        return Err(format!("{} is not there any more", p.display()));
    }
    #[cfg(windows)]
    let mut c = {
        use std::os::windows::process::CommandExt;
        let mut c = Command::new("explorer.exe");
        // Explorer wants its quotes in this place and no other. A path cannot hold a quote.
        c.raw_arg(if p.is_dir() { format!("\"{}\"", p.display()) } else { format!("/select,\"{}\"", p.display()) });
        c
    };
    #[cfg(target_os = "macos")]
    let mut c = {
        let mut c = Command::new("open");
        c.args(if p.is_dir() { &[][..] } else { &["-R"] }).arg(&p);
        c
    };
    #[cfg(not(any(windows, target_os = "macos")))]
    let mut c = {
        let mut c = Command::new("xdg-open");
        c.arg(if p.is_dir() { &p } else { p.parent().unwrap_or(&p) });
        c
    };
    c.spawn().map(|_| ()).map_err(|e| format!("cannot open the folder {}: {e}", p.display()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_drag_picture_is_a_picture() {
        let p = super::picture();
        let r = png::Decoder::new(std::io::Cursor::new(p)).read_info().unwrap();
        assert_eq!((r.info().width, r.info().height), (36, 36));
    }
}
