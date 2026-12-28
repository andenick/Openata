//! What a drag brings to our window. The window library hands such events on, but its egui part
//! throws them away and answers "no", so the probe puts a listener of its own in place.

use crate::record::{N, Record};
use std::{ffi::c_void, ptr::null_mut, sync::Arc};
use windows::{
    Win32::{
        Foundation::{HWND, POINTL},
        System::{
            Com::{DATADIR_GET, DVASPECT_CONTENT, FORMATETC, IDataObject, TYMED_HGLOBAL},
            DataExchange::GetClipboardFormatNameW,
            Ole::*,
            SystemServices::MODIFIERKEYS_FLAGS,
        },
        UI::{
            Shell::{DragQueryFileW, HDROP},
            WindowsAndMessaging::{GW_CHILD, GW_HWNDNEXT, GetClassNameW, GetWindow},
        },
    },
    core::{Ref, Result, implement},
};

#[implement(IDropTarget)]
struct Target(Arc<Record>);

/// Listen on our own window inside `parent`. Call on the main thread, which owns both.
pub fn watch(parent: *mut c_void, record: &Arc<Record>) {
    let target: IDropTarget = Target(record.clone()).into();
    let ready = ours(HWND(parent)).is_some_and(|w| {
        // SAFETY: `w` is a window of this thread. The window library revokes the target when it closes it.
        unsafe {
            let _ = RevokeDragDrop(w);
            RegisterDragDrop(w, &target).is_ok()
        }
    });
    record.set(N::DropOwner, if ready { 1 } else { 2 });
}
fn ours(parent: HWND) -> Option<HWND> {
    // SAFETY: these only look at windows, and fail for handles that are none.
    unsafe {
        let mut w = GetWindow(parent, GW_CHILD).ok()?;
        loop {
            let mut class = [0; 64];
            let n = GetClassNameW(w, &mut class) as usize;
            if String::from_utf16_lossy(&class[..n]).starts_with("Baseview") {
                return Some(w);
            }
            w = GetWindow(w, GW_HWNDNEXT).ok()?;
        }
    }
}

fn formats(data: &IDataObject) -> Vec<String> {
    let mut out = vec![];
    // SAFETY: plain calls on a live object, with buffers of the length they are told.
    unsafe {
        let Ok(all) = data.EnumFormatEtc(DATADIR_GET.0 as u32) else { return out };
        let mut one = [FORMATETC::default()];
        while out.len() < 50 && all.Next(&mut one, None).0 == 0 {
            let mut name = [0; 128];
            let n = GetClipboardFormatNameW(one[0].cfFormat.into(), &mut name) as usize;
            // The system's own formats have a number and no name.
            out.push(if n > 0 { String::from_utf16_lossy(&name[..n]) } else { format!("system {}", one[0].cfFormat) });
        }
    }
    out
}
fn files(data: &IDataObject) -> Vec<String> {
    let want = FORMATETC { cfFormat: CF_HDROP.0, ptd: null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 };
    // SAFETY: the medium holds a list of files because that is what was asked for, and is released once.
    unsafe {
        let Ok(mut medium) = data.GetData(&want) else { return vec![] };
        let list = HDROP(medium.u.hGlobal.0);
        let name = |i| {
            let mut buf = vec![0; DragQueryFileW(list, i, None) as usize + 1];
            let n = DragQueryFileW(list, i, Some(&mut buf)) as usize;
            String::from_utf16_lossy(&buf[..n])
        };
        let out = (0..DragQueryFileW(list, u32::MAX, None)).map(name).collect();
        ReleaseStgMedium(&mut medium);
        out
    }
}

/// Never "move": the source would then delete what it gave.
fn answer(effect: *mut DROPEFFECT) {
    // SAFETY: the caller gives a pointer to what it allows, and reads our choice from it.
    unsafe {
        let allowed = *effect;
        *effect = [DROPEFFECT_COPY, DROPEFFECT_LINK].into_iter().find(|e| allowed.contains(*e)).unwrap_or(DROPEFFECT_NONE);
    }
}
impl IDropTarget_Impl for Target_Impl {
    fn DragEnter(&self, data: Ref<IDataObject>, _keys: MODIFIERKEYS_FLAGS, _at: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        self.0.add(N::DragsIn);
        if let Ok(data) = data.ok() {
            // SAFETY: see `answer`.
            let allowed = unsafe { *effect }.0;
            let ends = files(data).iter().map(|f| f.rsplit_once('.').map_or(String::new(), |(_, e)| e.chars().take(8).collect())).collect::<Vec<_>>();
            let text = format!("{}; allowed effects {allowed}; file endings: {}", formats(data).join(", "), ends.join(", "));
            *self.0.formats.lock().unwrap_or_else(|e| e.into_inner()) = text;
        }
        answer(effect);
        Ok(())
    }
    fn DragOver(&self, _keys: MODIFIERKEYS_FLAGS, _at: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        answer(effect);
        Ok(())
    }
    fn DragLeave(&self) -> Result<()> {
        Ok(())
    }
    fn Drop(&self, data: Ref<IDataObject>, _keys: MODIFIERKEYS_FLAGS, _at: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        self.0.add(N::Drops);
        let all = data.ok().map(files).unwrap_or_default();
        self.0.set(N::DroppedFiles, all.len() as u64);
        *self.0.dropped.lock().unwrap_or_else(|e| e.into_inner()) = match all.first() {
            Some(f) => format!("Dropped, {} files: {f}", all.len()),
            None => "Dropped, but no file in it".into(),
        };
        answer(effect);
        Ok(())
    }
}

/// A list of files from the clipboard is the same kind of object that a drag brings.
#[test]
fn a_dropped_file_arrives() {
    use windows::Win32::{
        Foundation::HANDLE,
        System::{
            DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData},
            Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock},
        },
    };
    let record = Record::new("drop", Arc::new(ct_core::Shared::new(&[])));
    let target: IDropTarget = Target(record.clone()).into();
    // DROPFILES: 20 bytes, of which the first is where the names begin and the last says that they are wide.
    let mut list: Vec<u8> = [20u32, 0, 0, 0, 1].iter().flat_map(|x| x.to_le_bytes()).collect();
    list.extend("C:\\a\\Kick one.wav\0\0".encode_utf16().flat_map(|c| c.to_le_bytes()));
    unsafe {
        OleInitialize(None).unwrap();
        OpenClipboard(None).unwrap();
        EmptyClipboard().unwrap();
        let mem = GlobalAlloc(GMEM_MOVEABLE, list.len()).unwrap();
        GlobalLock(mem).cast::<u8>().copy_from(list.as_ptr(), list.len());
        let _ = GlobalUnlock(mem);
        SetClipboardData(CF_HDROP.0.into(), Some(HANDLE(mem.0))).unwrap();
        CloseClipboard().unwrap();
        let data = OleGetClipboard().unwrap();
        let mut effect = DROPEFFECT(DROPEFFECT_COPY.0 | DROPEFFECT_MOVE.0);
        target.DragEnter(&data, MODIFIERKEYS_FLAGS(1), POINTL::default(), &mut effect).unwrap();
        assert_eq!(effect, DROPEFFECT_COPY);
        target.Drop(&data, MODIFIERKEYS_FLAGS(0), POINTL::default(), &mut effect).unwrap();
        let mut only_move = DROPEFFECT_MOVE;
        target.DragOver(MODIFIERKEYS_FLAGS(1), POINTL::default(), &mut only_move).unwrap();
        assert_eq!(only_move, DROPEFFECT_NONE);
    }
    assert_eq!((record.get(N::DragsIn), record.get(N::Drops), record.get(N::DroppedFiles)), (1, 1, 1));
    assert_eq!(*record.dropped.lock().unwrap(), "Dropped, 1 files: C:\\a\\Kick one.wav");
    let formats = record.formats.lock().unwrap().clone();
    assert!(formats.contains("system 15") && formats.contains("wav"), "{formats}");
    assert!(!crate::record::report().contains("Kick"), "the report must not hold a path");
}
