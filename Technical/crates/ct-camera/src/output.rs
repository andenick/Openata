//! Where the numbers go: the shared-memory bus, OSC on this computer, and MIDI controllers.

use crate::COUNT;
use crate::settings::Settings;
use ct_core::camera::{Bus, CHANNELS};
use midir::{MidiOutput, MidiOutputConnection};
use std::net::{Ipv4Addr, UdpSocket};
use std::time::{Duration, Instant};

/// Controller number per channel: the ones the MIDI standard leaves undefined.
pub const CC: [u8; COUNT] = [20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 102, 103, 104, 105, 106, 107];
/// Offered on macOS and Linux, where a program can open a MIDI port of its own.
pub const OWN_PORT: &str = "Common Tone Camera";
const CLIENT: &str = "Common Tone Camera";

/// One OSC message: `/ct/<id>` with one float.
pub fn osc_message(id: &str, v: f32) -> Vec<u8> {
    let mut m = format!("/ct/{id}").into_bytes();
    // Strings end with one to four zeros, up to a multiple of four.
    m.resize((m.len() / 4 + 1) * 4, 0);
    m.extend(b",f\0\0");
    m.extend(v.to_be_bytes());
    m
}

pub fn midi_message(channel: u8, i: usize, v: f32) -> [u8; 3] {
    [0xB0 | (channel.clamp(1, 16) - 1), CC[i], (v.clamp(0.0, 1.0) * 127.0).round() as u8]
}

/// Ports to choose from. Empty on Windows without a loopback driver or a MIDI device.
pub fn midi_ports() -> Vec<String> {
    let mut v: Vec<String> = if cfg!(unix) { vec![OWN_PORT.into()] } else { vec![] };
    if let Ok(o) = MidiOutput::new(CLIENT) {
        v.extend(o.ports().iter().filter_map(|p| o.port_name(p).ok()).filter(|n| !n.contains(CLIENT)));
    }
    v
}

fn midi_open(name: &str) -> Result<MidiOutputConnection, String> {
    let o = MidiOutput::new(CLIENT).map_err(|e| format!("MIDI is not available: {e}"))?;
    #[cfg(unix)]
    if name == OWN_PORT {
        use midir::os::unix::VirtualOutput;
        return o.create_virtual("Out").map_err(|e| format!("cannot create the MIDI port: {e}"));
    }
    if name.is_empty() {
        return Err("choose a MIDI port".into());
    }
    let port = o.ports().into_iter().find(|p| o.port_name(p).is_ok_and(|n| n == name)).ok_or(format!("the MIDI port \"{name}\" is not there"))?;
    o.connect(&port, "camera").map_err(|e| format!("cannot open \"{name}\": {e}. Another program may be using it"))
}

struct Midi {
    port: String,
    connection: Option<MidiOutputConnection>,
    last: [u8; COUNT],
    retry: Instant,
}

/// Messages for the user; empty when all is well.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Troubles {
    pub bus: Option<String>,
    pub osc: Option<String>,
    pub midi: Option<String>,
}

pub struct Outputs {
    bus: Option<Bus>,
    osc: Option<UdpSocket>,
    midi: Option<Midi>,
    pub troubles: Troubles,
    /// The last picture's numbers went out by OSC. Whether anyone listens cannot be known.
    pub osc_sending: bool,
}

impl Outputs {
    pub fn new(bus: std::io::Result<Bus>) -> Self {
        let mut troubles = Troubles::default();
        let bus = bus.map_err(|e| troubles.bus = Some(format!("the plugins cannot be reached: {e}"))).ok();
        Self { bus, osc: None, midi: None, troubles, osc_sending: false }
    }
    /// True if another copy of this program is feeding the plugins. Takes a moment.
    pub fn taken(&self) -> bool {
        let Some(b) = &self.bus else { return false };
        let was = b.sequence();
        std::thread::sleep(Duration::from_millis(150));
        b.is_live() && b.sequence() != was
    }
    /// `only` limits MIDI to one channel, so that a host's "learn" hears just that one.
    pub fn send(&mut self, v: &[f32; COUNT], s: &Settings, only: Option<usize>) {
        if let Some(b) = &self.bus {
            b.write(v);
        }
        self.send_osc(v, s);
        self.send_midi(v, s, only);
    }
    fn send_osc(&mut self, v: &[f32; COUNT], s: &Settings) {
        self.osc_sending = false;
        if !s.osc {
            (self.osc, self.troubles.osc) = (None, None);
            return;
        }
        if self.osc.is_none() {
            // Bound to this computer: nothing can leave it, whatever the port.
            match UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)) {
                Ok(u) => (self.osc, self.troubles.osc) = (Some(u), None),
                Err(e) => self.troubles.osc = Some(format!("OSC is not available: {e}")),
            }
        }
        if let Some(u) = &self.osc {
            let to = (Ipv4Addr::LOCALHOST, s.osc_port);
            let sent = CHANNELS.iter().zip(v).map(|(c, v)| u.send_to(&osc_message(c.0, *v), to)).filter(Result::is_ok).count();
            // Windows reports a port without a listener now and then; that alone is no fault.
            self.osc_sending = sent > 0;
        }
    }
    fn send_midi(&mut self, v: &[f32; COUNT], s: &Settings, only: Option<usize>) {
        if !s.midi {
            (self.midi, self.troubles.midi) = (None, None);
            return;
        }
        let now = Instant::now();
        let m = match &mut self.midi {
            Some(m) if m.port == s.midi_port => m,
            // Drops the old connection first: Windows gives a port to one program at a time.
            slot => {
                *slot = None;
                slot.insert(Midi { port: s.midi_port.clone(), connection: None, last: [255; COUNT], retry: now })
            }
        };
        if m.connection.is_none() && now >= m.retry {
            match midi_open(&m.port) {
                Ok(c) => (m.connection, m.last, self.troubles.midi) = (Some(c), [255; COUNT], None),
                Err(e) => {
                    self.troubles.midi = Some(e);
                    m.retry = now + Duration::from_secs(2);
                }
            }
        }
        let Some(c) = &mut m.connection else { return };
        for (i, v) in v.iter().enumerate() {
            let msg = midi_message(s.midi_channel, i, *v);
            if msg[2] == m.last[i] || only.is_some_and(|k| k != i) {
                continue;
            }
            if let Err(e) = c.send(&msg) {
                self.troubles.midi = Some(format!("the MIDI port stopped working: {e}"));
                (m.connection, m.retry) = (None, now + Duration::from_secs(2));
                return;
            }
            m.last[i] = msg[2];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn osc_is_understood_by_an_independent_reader() {
        for (i, c) in CHANNELS.iter().enumerate() {
            let v = i as f32 / 17.0;
            let m = osc_message(c.0, v);
            assert_eq!(m.len() % 4, 0);
            let (rest, p) = rosc::decoder::decode_udp(&m).unwrap();
            assert!(rest.is_empty());
            let rosc::OscPacket::Message(m) = p else { panic!() };
            assert_eq!((m.addr, m.args), (format!("/ct/{}", c.0), vec![rosc::OscType::Float(v)]));
        }
    }

    #[test]
    fn midi_messages() {
        assert_eq!(midi_message(16, 0, 1.0), [0xBF, 20, 127]);
        assert_eq!(midi_message(1, 12, 0.5), [0xB0, 102, 64]);
        assert_eq!(midi_message(0, 17, -3.0), [0xB0, 107, 0]);
        let mut c = CC.to_vec();
        c.sort();
        c.dedup();
        assert_eq!(c.len(), COUNT);
    }
}
