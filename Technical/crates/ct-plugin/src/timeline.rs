//! Keep the host's musical position alive even during local clock use. The
//! latest host position is immediately available when Follow is turned on.
use clack_plugin::events::event_types::{TransportEvent, TransportFlags as Flags};
use ct_core::{Transport, clock::Clock};

#[derive(Default)]
pub(crate) struct Timeline {
    pub now: Transport,
    increment: f64,
    seconds: Option<f64>,
}

impl Timeline {
    pub fn new(clock: &Clock) -> Self {
        let mut time = Self::default();
        if let Some(bpm) = clock.host_bpm() {
            time.now.bpm = bpm as f64;
        }
        if let Some((n, d)) = clock.host_meter() {
            time.now.beats_per_bar = n as f64 * 4. / d as f64;
        }
        time
    }

    pub fn update(&mut self, t: &TransportEvent, clock: &Clock, rate: f64) {
        let has = |flag| t.flags.contains(flag);
        self.now.playing = has(Flags::IS_PLAYING);
        let tempo = (has(Flags::HAS_TEMPO) && valid(t.tempo)).then_some(t.tempo);
        self.increment = 0.;
        if let Some(bpm) = tempo {
            self.now.bpm = bpm;
            if t.tempo_inc.is_finite() {
                self.increment = t.tempo_inc;
            }
        }
        let (n, d) = (t.time_signature_numerator, t.time_signature_denominator);
        let meter = (has(Flags::HAS_TIME_SIGNATURE) && n > 0 && d > 0).then_some((n, d));
        if let Some((n, d)) = meter {
            self.now.beats_per_bar = n as f64 * 4. / d as f64;
        }
        clock.report(tempo, meter);
        let seconds = has(Flags::HAS_SECONDS_TIMELINE).then(|| t.song_pos_seconds.to_float());
        if has(Flags::HAS_BEATS_TIMELINE) {
            self.now.beat = t.song_pos_beats.to_float();
        } else if let Some(s) = seconds {
            // Use absolute seconds only on initial lock or seek. Multiplying
            // all elapsed seconds by a new tempo jumps on every tempo edit.
            if self
                .seconds
                .is_none_or(|expected| (expected - s).abs() > 1.5 / rate)
            {
                self.now.beat = s * self.now.bpm / 60.;
            }
        }
        self.seconds = seconds;
    }

    pub fn ramping(&self) -> bool {
        self.increment != 0.
    }

    // The DSP works in chunks of at most 32 frames. Send each the exact
    // mean tempo of its ramp so the next chunk begins on the correct beat.
    pub fn span(&mut self, frames: u32, rate: f64) -> Transport {
        let n = frames as f64;
        let mut current = self.now;
        if self.ramping() {
            let end = self.now.bpm + self.increment * n;
            if valid(end) {
                current.bpm += self.increment * (n - 1.) * 0.5;
                self.now.bpm = end;
            } else {
                self.increment = 0.;
            }
        }
        if self.now.playing {
            self.now.beat += n * current.bpm / (60. * rate);
            if let Some(s) = self.seconds.as_mut() {
                *s += n / rate;
            }
        }
        current
    }
}

fn valid(bpm: f64) -> bool {
    bpm.is_finite() && bpm > 0. && bpm <= 10000.
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap_sys::{events::*, fixedpoint::*};
    fn packet() -> clap_event_transport {
        clap_event_transport {
            header: clap_event_header {
                size: size_of::<clap_event_transport>() as u32,
                type_: CLAP_EVENT_TRANSPORT,
                space_id: CLAP_CORE_EVENT_SPACE_ID,
                time: 0,
                flags: 0,
            },
            flags: (Flags::IS_PLAYING | Flags::HAS_TIME_SIGNATURE | Flags::HAS_TEMPO).bits(),
            tempo: 128.,
            tempo_inc: 0.,
            tsig_num: 7,
            tsig_denom: 8,
            bar_start: 0,
            bar_number: 0,
            song_pos_beats: 0,
            song_pos_seconds: 0,
            loop_start_beats: 0,
            loop_end_beats: 0,
            loop_start_seconds: 0,
            loop_end_seconds: 0,
        }
    }

    #[test]
    fn sparse_and_invalid_packets_keep_the_last_good_clock() {
        let clock = Clock::default();
        let mut t = Timeline::new(&clock);
        let mut e = packet();
        t.update(&TransportEvent::from_raw(&e), &clock, 48000.);
        t.span(48000, 48000.);
        e.tempo = f64::NAN;
        e.tsig_denom = 0;
        t.update(&TransportEvent::from_raw(&e), &clock, 48000.);
        assert_eq!(t.now.bpm, 128.);
        assert_eq!(t.now.beats_per_bar, 3.5);
        assert_eq!(t.now.beat, 128. / 60.);
        assert_eq!(clock.host_meter(), Some((7, 8)));
        e.flags = Flags::IS_PLAYING.bits();
        t.update(&TransportEvent::from_raw(&e), &clock, 48000.);
        let next = Timeline::new(&clock);
        assert_eq!(next.now.bpm, 128.);
        assert_eq!(next.now.beats_per_bar, 3.5);
    }

    #[test]
    fn ramp_accumulates_the_same_beats_across_uneven_blocks() {
        let clock = Clock::default();
        let mut t = Timeline::new(&clock);
        let mut e = packet();
        e.tempo_inc = 0.001;
        e.flags |= CLAP_TRANSPORT_HAS_BEATS_TIMELINE;
        e.song_pos_beats = -2 * CLAP_BEATTIME_FACTOR;
        t.update(&TransportEvent::from_raw(&e), &clock, 44100.);
        for frames in [32, 8, 1, 32, 27] {
            t.span(frames, 44100.);
        }
        let expected = -2. + (12800. + 0.001 * 4950.) / (60. * 44100.);
        assert!((t.now.beat - expected).abs() < 1e-12);
        assert!((t.now.bpm - 128.1).abs() < 1e-12);
        e.song_pos_beats = 8 * CLAP_BEATTIME_FACTOR;
        t.update(&TransportEvent::from_raw(&e), &clock, 44100.);
        assert_eq!(t.now.beat, 8.);
    }

    #[test]
    fn seconds_only_tempo_changes_preserve_phase_but_seeks_reanchor() {
        let clock = Clock::default();
        let mut t = Timeline::new(&clock);
        let mut e = packet();
        e.flags |= CLAP_TRANSPORT_HAS_SECONDS_TIMELINE;
        e.tempo = 120.;
        e.song_pos_seconds = 10 * CLAP_SECTIME_FACTOR;
        t.update(&TransportEvent::from_raw(&e), &clock, 96000.);
        t.span(96000, 96000.);
        e.tempo = 90.;
        e.song_pos_seconds = 11 * CLAP_SECTIME_FACTOR;
        t.update(&TransportEvent::from_raw(&e), &clock, 96000.);
        assert_eq!(t.now.beat, 22.);
        e.song_pos_seconds = 2 * CLAP_SECTIME_FACTOR;
        t.update(&TransportEvent::from_raw(&e), &clock, 96000.);
        assert_eq!(t.now.beat, 3.);
    }
}
