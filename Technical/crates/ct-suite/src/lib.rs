//! The library a DAW loads. See `Technical/scripts/bundle.py` for packaging.

ct_plugin::export!(include!(concat!(env!("OUT_DIR"), "/plugins.rs")));
