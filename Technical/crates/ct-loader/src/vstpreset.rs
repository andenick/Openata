//! `.vstpreset`: one sound for one plugin, in Steinberg's format. For programs other than Live, and
//! the second route if Racks should not work. A small table at the end says where each part lies.

use crate::rack::{hex, state, vst3_id};
use ct_core::{PluginDef, Sound, serde_json};

const HEAD: usize = 48;

pub fn write(def: &PluginDef, s: &Sound) -> Vec<u8> {
    let kind = if def.kind == ct_core::Kind::Instrument { "Instrument" } else { "Fx" };
    // The same few facts that Steinberg's own writer puts here.
    let facts = [("MediaType", "VstPreset"), ("PlugInName", def.name), ("PlugInVendor", "Common Tone"), ("PlugInCategory", kind)];
    let rows: String = facts.iter().map(|(k, v)| format!("\t<Attribute id=\"{k}\" value=\"{v}\" type=\"string\" flags=\"writeProtected\"/>\n")).collect();
    let info = format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<MetaInfo>\n{rows}</MetaInfo>\n");
    let sound = state(def, s);

    let list = HEAD + sound.len() + info.len();
    let mut out = b"VST3".to_vec();
    out.extend(1i32.to_le_bytes());
    out.extend(hex(&vst3_id(def)).bytes());
    out.extend((list as i64).to_le_bytes());
    out.extend(sound.bytes());
    out.extend(info.bytes());
    out.extend(b"List");
    out.extend(2i32.to_le_bytes());
    for (name, at, size) in [(b"Comp", HEAD, sound.len()), (b"Info", HEAD + sound.len(), info.len())] {
        out.extend(name);
        out.extend((at as i64).to_le_bytes());
        out.extend((size as i64).to_le_bytes());
    }
    out
}

pub fn read(b: &[u8]) -> Result<(&'static PluginDef, Sound), String> {
    let part = |at: usize, n: usize| at.checked_add(n).and_then(|e| b.get(at..e)).ok_or("ends too early");
    if part(0, 8)? != b"VST3\x01\0\0\0" {
        return Err("not a VST3 preset".into());
    }
    let id = String::from_utf8_lossy(part(8, 32)?).to_uppercase();
    let def = ct_registry::all().iter().map(|p| &p.def).find(|d| hex(&vst3_id(d)) == id).ok_or(format!("plugin {id} is not one of ours"))?;
    let list = i64::from_le_bytes(part(40, 8)?.try_into().expect("eight bytes")) as usize;
    if part(list, 4)? != b"List" {
        return Err("has no table of parts".into());
    }
    let count = i32::from_le_bytes(part(list + 4, 4)?.try_into().expect("four bytes"));
    let rows = part(list + 8, count.clamp(0, 128) as usize * 20)?;
    for row in rows.chunks(20) {
        if &row[..4] == b"Comp" {
            let long = |at: usize| i64::from_le_bytes(row[at..at + 8].try_into().expect("eight bytes")) as usize;
            let v: serde_json::Value = serde_json::from_slice(part(long(4), long(12))?).map_err(|e| format!("the sound is damaged: {e}"))?;
            return Ok((def, def.load_sound(&v)?));
        }
    }
    Err("holds no sound".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_every_sound() {
        for p in ct_registry::all() {
            for e in p.def.library() {
                let (def, s) = read(&write(&p.def, &e.sound)).unwrap();
                assert_eq!(def.slug, p.def.slug);
                assert!(s.knobs.iter().zip(&e.sound.knobs).all(|(a, b)| (a - b).abs() < 1e-3), "{} {}", def.slug, e.name);
            }
        }
    }
    #[test]
    fn refuses_nonsense() {
        let p = ct_registry::find("thud").unwrap();
        let good = write(&p.def, &p.def.library()[0].sound);
        for n in [0, 7, 47, 60, good.len() - 1] {
            assert!(read(&good[..n]).is_err(), "{n}");
        }
        let mut far = good.clone();
        far[40..48].copy_from_slice(&i64::MAX.to_le_bytes());
        assert!(read(&far).is_err());
        let mut other = good;
        other[8] = b'0' + (other[8] == b'0') as u8;
        assert!(read(&other).err().unwrap().contains("not one of ours"));
    }
}
