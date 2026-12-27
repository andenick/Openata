//! Which voices play which key. Voices work in groups of equal size ("stack"); a free group is
//! chosen in rotation, so consecutive notes land on different voices, each with its own character.
//! A stolen voice is not faded out: its oscillators keep running and its envelopes rise again from
//! where they are, as on the hardware this method comes from, so stealing neither clicks nor waits.

pub const VOICES: usize = 12;

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Free,
    Held,
    /// Key is up, the sustain pedal holds it.
    Pedal,
    Released,
}
#[derive(Clone, Copy, Debug)]
struct Group {
    state: State,
    key: u8,
    age: u64,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Start { group: usize, key: u8, vel: f32 },
    /// New pitch only.
    Move { group: usize, key: u8 },
    Release { group: usize },
}

pub struct Keys {
    groups: [Group; VOICES],
    /// Voices per note.
    stack: usize,
    solo: bool,
    clock: u64,
    next: usize,
    pedal: bool,
    held: [(u8, f32); 32],
    count: usize,
}

impl Keys {
    pub fn new() -> Self {
        Self {
            groups: [Group { state: State::Free, key: 0, age: 0 }; VOICES],
            stack: 1,
            solo: false,
            clock: 0,
            next: 0,
            pedal: false,
            held: [(0, 0.0); 32],
            count: 0,
        }
    }
    pub fn stack(&self) -> usize {
        self.stack
    }
    pub fn groups(&self) -> usize {
        if self.solo { 1 } else { VOICES / self.stack }
    }
    pub fn key(&self, group: usize) -> u8 {
        self.groups[group].key
    }
    /// Is the finger still on it?
    pub fn is_held(&self, group: usize) -> bool {
        self.groups[group].state == State::Held
    }
    pub fn finished(&mut self, group: usize) {
        self.groups[group].state = State::Free;
    }
    /// Change how voices are shared. Returns true if it did; the caller releases all voices.
    pub fn arrange(&mut self, stack: usize, solo: bool) -> bool {
        if (stack, solo) == (self.stack, self.solo) {
            return false;
        }
        let pedal = self.pedal;
        *self = Self { stack, solo, pedal, clock: self.clock, ..Self::new() };
        true
    }
    pub fn on(&mut self, key: u8, vel: f32) -> Act {
        self.clock += 1;
        if self.solo {
            self.forget(key);
            if self.count == self.held.len() {
                self.held.copy_within(1.., 0);
                self.count -= 1;
            }
            self.held[self.count] = (key, vel);
            self.count += 1;
            let legato = self.count > 1 && self.groups[0].state == State::Held;
            self.groups[0] = Group { state: State::Held, key, age: self.clock };
            return if legato { Act::Move { group: 0, key } } else { Act::Start { group: 0, key, vel } };
        }
        let n = self.groups();
        let find = |want: &dyn Fn(&Group) -> bool| (0..n).filter(|&g| want(&self.groups[g])).min_by_key(|&g| self.groups[g].age);
        let group = find(&|g| g.state != State::Free && g.key == key)
            .or_else(|| (0..n).map(|k| (self.next + k) % n).find(|&g| self.groups[g].state == State::Free))
            .or_else(|| find(&|g| g.state == State::Released))
            .or_else(|| find(&|g| g.state == State::Pedal))
            .or_else(|| find(&|_| true))
            .unwrap_or(0);
        self.next = (group + 1) % n;
        self.groups[group] = Group { state: State::Held, key, age: self.clock };
        Act::Start { group, key, vel }
    }
    fn forget(&mut self, key: u8) {
        if let Some(i) = self.held[..self.count].iter().position(|h| h.0 == key) {
            self.held.copy_within(i + 1..self.count, i);
            self.count -= 1;
        }
    }
    fn let_go(&mut self, group: usize) -> Option<Act> {
        if self.pedal {
            self.groups[group].state = State::Pedal;
            return None;
        }
        self.groups[group].state = State::Released;
        Some(Act::Release { group })
    }
    pub fn off(&mut self, key: u8) -> Option<Act> {
        if self.solo {
            self.forget(key);
            if self.groups[0].state != State::Held || self.groups[0].key != key {
                return None;
            }
            if self.count > 0 {
                let key = self.held[self.count - 1].0;
                self.groups[0].key = key;
                return Some(Act::Move { group: 0, key });
            }
            return self.let_go(0);
        }
        let group = (0..self.groups()).find(|&g| self.groups[g].state == State::Held && self.groups[g].key == key)?;
        self.let_go(group)
    }
    /// Sustain pedal. `release` is called for every group that ends.
    pub fn pedal(&mut self, down: bool, mut release: impl FnMut(usize)) {
        self.pedal = down;
        if !down {
            for g in 0..VOICES {
                if self.groups[g].state == State::Pedal {
                    self.groups[g].state = State::Released;
                    release(g);
                }
            }
        }
    }
    pub fn all_off(&mut self, mut release: impl FnMut(usize)) {
        self.pedal = false;
        self.count = 0;
        for g in 0..VOICES {
            if matches!(self.groups[g].state, State::Held | State::Pedal) {
                self.groups[g].state = State::Released;
                release(g);
            }
        }
    }
}
