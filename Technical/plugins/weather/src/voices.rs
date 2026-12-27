//! Which key plays on which voice, worked out once per chunk. A voice that has to be taken from an
//! older note fades for 4 ms first.

use ct_core::Note;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Free,
    Held,
    /// Released, but the pedal keeps it.
    Pedal,
    Released,
}
#[derive(Clone, Copy, Debug)]
pub struct Slot {
    pub key: u8,
    pub vel: f32,
    pub state: State,
    age: u64,
    start: Option<bool>,
    next: Option<(u8, f32, bool)>,
    /// Fade before and after this chunk.
    pub from: f32,
    pub to: f32,
}
impl Slot {
    /// The player still wants this note.
    pub fn down(&self) -> bool {
        matches!(self.state, State::Held | State::Pedal)
    }
    /// `Some(fresh)` once per note. Not fresh means that the same key was struck again.
    pub fn started(&mut self) -> Option<bool> {
        self.start.take()
    }
}
pub struct Voices<const N: usize> {
    pub slot: [Slot; N],
    clock: u64,
    pedal: bool,
}
impl<const N: usize> Voices<N> {
    pub fn new() -> Self {
        let s = Slot { key: 60, vel: 0.0, state: State::Free, age: 0, start: None, next: None, from: 1.0, to: 1.0 };
        Self { slot: [s; N], clock: 0, pedal: false }
    }
    pub fn note(&mut self, n: &Note) {
        match *n {
            Note::On { key, vel, .. } => self.on(key, vel),
            Note::Off { key, .. } => {
                for s in &mut self.slot {
                    match &mut s.next {
                        Some(n) if n.0 == key => n.2 = false,
                        _ if s.state == State::Held && s.key == key => s.state = if self.pedal { State::Pedal } else { State::Released },
                        _ => {}
                    }
                }
            }
            Note::Cc { cc: 64, v, .. } => {
                self.pedal = v >= 0.5;
                for s in self.slot.iter_mut().filter(|s| !self.pedal && s.state == State::Pedal) {
                    s.state = State::Released;
                }
            }
            Note::AllOff => {
                self.pedal = false;
                for s in &mut self.slot {
                    s.next = None;
                    if s.down() {
                        s.state = State::Released;
                    }
                }
            }
            _ => {}
        }
    }
    fn on(&mut self, key: u8, vel: f32) {
        self.clock += 1;
        let clock = self.clock;
        let oldest = |slot: &[Slot; N], want: &dyn Fn(&Slot) -> bool| (0..N).filter(|&i| want(&slot[i])).min_by_key(|&i| slot[i].age);
        let same = self.slot.iter().position(|s| s.state != State::Free && s.key == key && s.next.is_none());
        if let Some(i) = same.or_else(|| oldest(&self.slot, &|s| s.state == State::Free)) {
            let s = &mut self.slot[i];
            // A second strike before the first was heard is still a fresh one.
            let fresh = s.state == State::Free || s.start == Some(true);
            *s = Slot { key, vel, state: State::Held, age: clock, start: Some(fresh), next: None, from: s.to, to: 1.0 };
            if fresh {
                s.from = 1.0;
            }
        } else if let Some(i) = oldest(&self.slot, &|s| s.state == State::Released && s.next.is_none()).or_else(|| oldest(&self.slot, &|_| true)) {
            self.slot[i].next = Some((key, vel, true));
            self.slot[i].age = clock;
        }
    }
    /// Call once per chunk, after the notes and before rendering.
    pub fn advance(&mut self, n: usize, sr: f32) {
        for s in &mut self.slot {
            s.from = s.to;
            let Some((key, vel, held)) = s.next else {
                s.to = 1.0;
                continue;
            };
            if s.from <= 0.0 {
                *s = Slot { key, vel, state: if held { State::Held } else { State::Released }, age: s.age, start: Some(true), next: None, from: 1.0, to: 1.0 };
            } else {
                s.to = (s.from - n as f32 / (0.004 * sr)).max(0.0);
            }
        }
    }
}
