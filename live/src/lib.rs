//! The instrument, without any I/O. A MIDI key picks the root; commands from the computer keyboard
//! pick the chord kind, the number of notes, the spread, the inversion and the register. Each
//! chord is placed in the current key (or in the smallest change of context that holds it:
//! borrowing, an applied chord or a modulation), voiced smoothly from the previous chord without
//! looking ahead, and returned as MIDI messages. main.rs connects this to real ports.

use theory_engine::prelude::*;
use theory_engine::vocab::note_names::{
    chords, modes, roman_numeral_text, spell_midi_note, spellings_of_midi_note,
    standard_context_policy, standard_low_interval_limits, step_shapes, tertian_role_weights,
    twelve_tone_midi,
};

/// A MIDI message for the output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MidiMessage {
    /// Start a note.
    NoteOn {
        /// Channel, 0 to 15.
        channel: u8,
        /// Note number.
        note: u8,
        /// Velocity, 1 to 127.
        velocity: u8,
    },
    /// Stop a note.
    NoteOff {
        /// Channel, 0 to 15.
        channel: u8,
        /// Note number.
        note: u8,
    },
}

/// What kind of chord a root key plays.
#[derive(Clone, Debug)]
pub enum ChordKind {
    /// The chord the key builds on the root's degree (its quality comes from the key).
    Diatonic(&'static str, ScaleStepShape),
    /// A fixed quality on the root (the key only decides spelling and context).
    Quality(&'static str, ChordShape<NoteNames>),
}

impl ChordKind {
    /// The short name shown in the status line.
    pub fn name(&self) -> &'static str {
        match self {
            ChordKind::Diatonic(name, _) | ChordKind::Quality(name, _) => name,
        }
    }

    fn request(&self) -> ChordRequest<NoteNames> {
        match self {
            ChordKind::Diatonic(_, steps) => ChordRequest::OnDegree(steps.clone()),
            ChordKind::Quality(_, shape) => ChordRequest::WithShape(shape.clone()),
        }
    }
}

/// The chord kinds, in the order the keyboard selects them.
pub fn chord_kinds() -> Vec<ChordKind> {
    use ChordKind::{Diatonic, Quality};
    vec![
        Diatonic("triad in key", step_shapes::triad()),
        Diatonic("seventh in key", step_shapes::seventh_chord()),
        Diatonic("ninth in key", step_shapes::ninth_chord()),
        Diatonic("quartal in key", step_shapes::quartal_triad()),
        Quality("maj", chords::major_triad()),
        Quality("min", chords::minor_triad()),
        Quality("7", chords::dominant_seventh()),
        Quality("maj7", chords::major_seventh()),
        Quality("m7", chords::minor_seventh()),
        Quality("ø7", chords::half_diminished_seventh()),
        Quality("dim", chords::diminished_triad()),
        Quality("o7", chords::diminished_seventh()),
        Quality("sus4", chords::suspended_fourth()),
        Quality("sus2", chords::suspended_second()),
        Quality("aug", chords::augmented_triad()),
        Quality("6", chords::major_sixth()),
        Quality("m6", chords::minor_sixth()),
        Quality("9", chords::dominant_ninth()),
        Quality("add9", chords::added_ninth()),
    ]
}

/// The modes the key cycles through.
pub fn key_modes() -> Vec<(&'static str, Mode<NoteNames>)> {
    modes::all()
}

/// A command from the computer keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// Select a chord kind by its index in `chord_kinds()`.
    Kind(usize),
    /// One more note in each chord.
    MoreNotes,
    /// One fewer note.
    FewerNotes,
    /// Spread chords wider (by a semitone of span).
    WiderSpread,
    /// Spread chords narrower.
    NarrowerSpread,
    /// Cycle the inversion: free, root position, first, second, third, back to free.
    NextInversion,
    /// Move the register up an octave.
    RegisterUp,
    /// Move the register down an octave.
    RegisterDown,
    /// Cycle the key's mode.
    NextMode,
    /// The next MIDI key sets the key's tonic.
    ArmTonic,
    /// Toggle adopting a modulation as the new key.
    ToggleFollow,
    /// Toggle keeping chords sounding after their key is released.
    ToggleLatch,
    /// Stop everything that is sounding.
    AllNotesOff,
    /// Toggle bypass: every note passes through unchanged.
    ToggleBypass,
    /// The next MIDI key sets the split point: from it up, notes pass through (a melody hand).
    ArmSplit,
    /// Remove the split: every key picks a root again.
    ClearSplit,
}

/// Voicing settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Pitches per chord.
    pub note_count: usize,
    /// Widest span of a chord, in semitones.
    pub spread: i64,
    /// Which role goes in the bass; None lets smooth motion choose.
    pub inversion: Option<usize>,
    /// Octaves above or below the pressed key.
    pub register: i64,
    /// Adopt modulations as the new key.
    pub follow: bool,
    /// Keep chords sounding after release.
    pub latch: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            note_count: 4,
            spread: 12,
            inversion: None,
            register: 0,
            follow: false,
            latch: false,
        }
    }
}

/// The instrument's state.
pub struct Instrument {
    key: Scale<NoteNames>,
    mode_index: usize,
    modes: Vec<(&'static str, Mode<NoteNames>)>,
    kinds: Vec<ChordKind>,
    kind: usize,
    settings: Settings,
    policy: ContextPolicy<NoteNames>,
    tuning: LinearTuning<NoteNames>,
    midi: MidiMapping<NoteNames, LinearTuning<NoteNames>>,
    previous: Option<Voicing<NoteNames>>,
    sounding: Vec<u8>,
    held: Option<(u8, u8)>,
    channel: u8,
    tonic_armed: bool,
    split: Option<u8>,
    split_armed: bool,
    bypass: bool,
    last: String,
}

impl Default for Instrument {
    fn default() -> Self {
        Self::new()
    }
}

impl Instrument {
    /// C ionian, triads in the key, four notes within an octave.
    pub fn new() -> Self {
        let modes = key_modes();
        Instrument {
            key: notes_c() + &modes[0].1,
            mode_index: 0,
            modes,
            kinds: chord_kinds(),
            kind: 0,
            settings: Settings::default(),
            policy: standard_context_policy(),
            tuning: LinearTuning::twelve_tone_equal_temperament(),
            midi: twelve_tone_midi(),
            previous: None,
            sounding: Vec::new(),
            held: None,
            channel: 0,
            tonic_armed: false,
            split: None,
            split_armed: false,
            bypass: false,
            last: String::from("press a key"),
        }
    }

    /// The current key.
    pub fn key(&self) -> &Scale<NoteNames> {
        &self.key
    }

    /// The current settings.
    pub fn settings(&self) -> Settings {
        self.settings
    }

    /// The notes sounding now.
    pub fn sounding(&self) -> &[u8] {
        &self.sounding
    }

    /// True when this note should pass through untouched (bypass, or above the split).
    fn passes_through(&self, note: u8) -> bool {
        self.bypass || self.split.is_some_and(|split| note >= split)
    }

    /// A MIDI key went down on a channel. Chords go out on the same channel.
    pub fn note_on(&mut self, note: u8, velocity: u8, channel: u8) -> Vec<MidiMessage> {
        if self.split_armed {
            self.split_armed = false;
            self.split = Some(note);
            self.last = format!("split at note {note}: chords below, melody from here up");
            return Vec::new();
        }
        if self.tonic_armed {
            self.tonic_armed = false;
            let tonic = spell_midi_note(note, &self.key).pitch_class();
            self.key = tonic + &self.modes[self.mode_index].1;
            self.last = format!("key set to {}", self.key);
            return Vec::new();
        }
        if self.passes_through(note) {
            return vec![MidiMessage::NoteOn {
                channel,
                note,
                velocity,
            }];
        }
        self.held = Some((note, velocity));
        self.channel = channel;
        self.sound(note, velocity)
    }

    /// A MIDI key came up.
    pub fn note_off(&mut self, note: u8, channel: u8) -> Vec<MidiMessage> {
        if self.passes_through(note) && self.held.is_none_or(|(held, _)| held != note) {
            return vec![MidiMessage::NoteOff { channel, note }];
        }
        match self.held {
            Some((held, _)) if held == note => {
                self.held = None;
                if self.settings.latch {
                    Vec::new()
                } else {
                    self.release()
                }
            }
            _ => Vec::new(),
        }
    }

    /// A command from the computer keyboard. Changes to the chord re-sound a held chord at once.
    pub fn command(&mut self, command: Command) -> Vec<MidiMessage> {
        let s = &mut self.settings;
        match command {
            Command::Kind(k) if k < self.kinds.len() => self.kind = k,
            Command::Kind(_) => return Vec::new(),
            Command::MoreNotes => s.note_count = (s.note_count + 1).min(8),
            Command::FewerNotes => s.note_count = s.note_count.saturating_sub(1).max(1),
            Command::WiderSpread => s.spread = (s.spread + 1).min(48),
            Command::NarrowerSpread => s.spread = (s.spread - 1).max(4),
            Command::NextInversion => {
                s.inversion = match s.inversion {
                    None => Some(0),
                    Some(k) if k < 3 => Some(k + 1),
                    Some(_) => None,
                }
            }
            Command::RegisterUp => s.register = (s.register + 1).min(3),
            Command::RegisterDown => s.register = (s.register - 1).max(-3),
            Command::NextMode => {
                self.mode_index = (self.mode_index + 1) % self.modes.len();
                self.key = self.key.tonic() + &self.modes[self.mode_index].1;
            }
            Command::ArmTonic => {
                self.tonic_armed = true;
                self.last = String::from("press the new tonic");
                return Vec::new();
            }
            Command::ToggleFollow => s.follow = !s.follow,
            Command::ToggleLatch => {
                s.latch = !s.latch;
                if !s.latch && self.held.is_none() {
                    return self.release();
                }
                return Vec::new();
            }
            Command::AllNotesOff => {
                self.held = None;
                return self.release();
            }
            Command::ToggleBypass => {
                self.bypass = !self.bypass;
                self.last = String::from(if self.bypass {
                    "bypass: notes pass through"
                } else {
                    "bypass off"
                });
                return Vec::new();
            }
            Command::ArmSplit => {
                self.split_armed = true;
                self.last = String::from("press the lowest melody key");
                return Vec::new();
            }
            Command::ClearSplit => {
                self.split = None;
                self.last = String::from("no split");
                return Vec::new();
            }
        }
        match self.held {
            Some((note, velocity)) => self.sound(note, velocity),
            None => Vec::new(),
        }
    }

    /// One line describing the state and the last chord.
    pub fn status(&self) -> String {
        let s = &self.settings;
        let inversion = match s.inversion {
            None => String::from("free"),
            Some(0) => String::from("root"),
            Some(k) => format!("{k}"),
        };
        let split = self
            .split
            .map_or_else(|| String::from("none"), |n| n.to_string());
        format!(
            "{} | {} | {} notes, spread {}, bass {}, octave {:+} | follow {}, latch {}, split {}{} || {}",
            self.key,
            self.kinds[self.kind].name(),
            s.note_count,
            s.spread,
            inversion,
            s.register,
            if s.follow { "on" } else { "off" },
            if s.latch { "on" } else { "off" },
            split,
            if self.bypass { ", BYPASS" } else { "" },
            self.last
        )
    }

    fn release(&mut self) -> Vec<MidiMessage> {
        let channel = self.channel;
        self.sounding
            .drain(..)
            .map(|note| MidiMessage::NoteOff { channel, note })
            .collect()
    }

    fn sound(&mut self, note: u8, velocity: u8) -> Vec<MidiMessage> {
        let roots: Vec<PitchClass<NoteNames>> = spellings_of_midi_note(note, &self.key)
            .iter()
            .map(|p| p.pitch_class())
            .collect();
        let request = self.kinds[self.kind].request();
        let Some(placement) = place_chord(&self.key, &roots, &request, &self.policy)
            .into_iter()
            .next()
        else {
            self.last = String::from("no chord fits");
            return Vec::new();
        };
        let s = self.settings;
        let base = note as i64 + 12 * s.register;
        let bass_role = s.inversion.filter(|&k| k < placement.chord.shape().len());
        // Try the requested spread first; if the notes do not fit, widen by an octave at a time
        // rather than fall silent.
        let mut voiced = Err(Error::NoVoicing(String::from("not tried")));
        for extra in [0, 12, 24] {
            let spread = s.spread + extra;
            let to_pitch = |n: i64| spell_midi_note(n.clamp(0, 127) as u8, &self.key);
            let request = VoicingRequest {
                role_weights: tertian_role_weights(),
                low_interval_limits: standard_low_interval_limits(),
                preferred_span_cents: Some(100.0 * s.spread as f64),
                ..VoicingRequest::new(
                    s.note_count,
                    to_pitch(base - 2),
                    to_pitch(base + spread + 2),
                    100.0 * spread as f64,
                )
            };
            voiced = voice_chord(
                &placement.chord,
                bass_role,
                &request,
                self.previous.as_ref(),
                &self.tuning,
            );
            if voiced.is_ok() {
                break;
            }
        }
        let voicing = match voiced {
            Ok(v) => v,
            Err(e) => {
                self.last = format!("{}: {e}", placement.chord);
                return Vec::new();
            }
        };
        let Ok(numbers) = self.midi.notes(&voicing) else {
            self.last = format!("{} is out of MIDI range", placement.chord);
            return Vec::new();
        };
        let mut out = self.release();
        for n in &numbers {
            out.push(MidiMessage::NoteOn {
                channel: self.channel,
                note: n.number,
                velocity,
            });
        }
        self.sounding = numbers.iter().map(|n| n.number).collect();
        self.last = describe(&placement, &voicing, &self.key);
        if s.follow && placement.change == ContextChange::Modulated {
            self.key = placement.context.clone();
        }
        self.previous = Some(voicing);
        out
    }
}

fn notes_c() -> PitchClass<NoteNames> {
    theory_engine::vocab::note_names::notes::C
}

fn describe(
    placement: &Placement<NoteNames>,
    voicing: &Voicing<NoteNames>,
    key: &Scale<NoteNames>,
) -> String {
    let shown = voicing
        .as_slash_chord(&placement.chord)
        .map_or_else(|| placement.chord.to_string(), |s| s.to_string());
    let numeral = roman_numeral_text(&placement.chord.in_key(key));
    let context = match placement.change {
        ContextChange::None => String::from("in key"),
        ContextChange::Borrowed => format!("borrowed from {}", placement.context),
        ContextChange::Tonicized(d) => {
            format!("applied: dominant of {d} ({})", placement.context)
        }
        ContextChange::Modulated => format!("modulates to {}", placement.context),
    };
    format!("{shown} ({numeral}) {voicing} {context}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notes_on(messages: &[MidiMessage]) -> Vec<u8> {
        messages
            .iter()
            .filter_map(|m| match m {
                MidiMessage::NoteOn { note, .. } => Some(*note),
                MidiMessage::NoteOff { .. } => None,
            })
            .collect()
    }

    fn kind(name: &str) -> Command {
        Command::Kind(chord_kinds().iter().position(|k| k.name() == name).unwrap())
    }

    #[test]
    fn a_key_in_the_key_plays_its_chord() {
        let mut inst = Instrument::new();
        let out = inst.note_on(62, 100, 0);
        assert_eq!(notes_on(&out).len(), 4);
        assert!(inst.status().contains("Dm"), "{}", inst.status());
        assert!(inst.status().contains("(ii)"), "{}", inst.status());
        assert!(inst.status().contains("in key"), "{}", inst.status());
        // Every note is D, F or A.
        assert!(notes_on(&out).iter().all(|n| [2, 5, 9].contains(&(n % 12))));
    }

    #[test]
    fn a_key_outside_the_key_borrows() {
        let mut inst = Instrument::new();
        let out = inst.note_on(63, 100, 0);
        assert!(inst.status().contains("(♭III)"), "{}", inst.status());
        assert!(
            inst.status().contains("borrowed from C aeolian"),
            "{}",
            inst.status()
        );
        assert!(
            notes_on(&out)
                .iter()
                .all(|n| [3, 7, 10].contains(&(n % 12)))
        );
    }

    #[test]
    fn a_fixed_quality_finds_an_applied_reading() {
        let mut inst = Instrument::new();
        inst.command(kind("maj"));
        inst.note_on(64, 100, 0);
        assert!(
            inst.status().contains("applied: dominant of VI"),
            "{}",
            inst.status()
        );
    }

    #[test]
    fn release_latch_and_retrigger() {
        let mut inst = Instrument::new();
        let first = inst.note_on(60, 90, 0);
        let sounding = notes_on(&first);
        let off = inst.note_off(60, 0);
        assert_eq!(off.len(), sounding.len());
        assert!(inst.sounding().is_empty());
        inst.command(Command::ToggleLatch);
        inst.note_on(65, 90, 0);
        assert!(inst.note_off(65, 0).is_empty());
        assert_eq!(inst.sounding().len(), 4);
        let off = inst.command(Command::AllNotesOff);
        assert_eq!(off.len(), 4);
    }

    #[test]
    fn changing_the_kind_while_holding_resounds() {
        let mut inst = Instrument::new();
        inst.note_on(67, 100, 0);
        let out = inst.command(Command::Kind(1));
        assert!(inst.status().contains("G7"), "{}", inst.status());
        assert_eq!(notes_on(&out).len(), 4);
        assert!(out.iter().any(|m| matches!(m, MidiMessage::NoteOff { .. })));
    }

    #[test]
    fn setting_the_tonic_and_mode() {
        let mut inst = Instrument::new();
        inst.command(Command::ArmTonic);
        assert!(inst.note_on(67, 100, 0).is_empty());
        assert_eq!(inst.key().to_string(), "G ionian");
        inst.note_on(66, 100, 0);
        assert!(inst.status().contains("F♯dim"), "{}", inst.status());
        inst.command(Command::NextMode);
        assert_eq!(inst.key().to_string(), "G dorian");
    }

    #[test]
    fn inversion_and_count_shape_the_voicing() {
        let mut inst = Instrument::new();
        inst.command(Command::NextInversion);
        inst.command(Command::NextInversion);
        let out = inst.note_on(60, 100, 0);
        let lowest = *notes_on(&out).iter().min().unwrap();
        assert_eq!(lowest % 12, 4, "E in the bass for the first inversion");
        assert!(inst.status().contains("C/E"), "{}", inst.status());
        let out = inst.command(Command::MoreNotes);
        assert_eq!(notes_on(&out).len(), 5);
        // Six notes of a triad do not fit in 19 semitones: the spread widens instead of failing.
        let out = inst.command(Command::MoreNotes);
        assert_eq!(notes_on(&out).len(), 6);
    }

    #[test]
    fn follow_adopts_a_modulation() {
        let mut inst = Instrument::new();
        inst.command(Command::ToggleFollow);
        inst.command(kind("maj7"));
        // Dmaj7 needs F♯ and C♯: the nearest key that holds it is D major, and it is adopted.
        inst.note_on(62, 100, 0);
        assert!(
            inst.status().contains("modulates to D ionian"),
            "{}",
            inst.status()
        );
        assert_eq!(inst.key().to_string(), "D ionian");
    }

    #[test]
    fn the_split_passes_the_melody_through() {
        let mut inst = Instrument::new();
        inst.command(Command::ArmSplit);
        assert!(inst.note_on(72, 100, 0).is_empty());
        let melody = MidiMessage::NoteOn {
            channel: 3,
            note: 76,
            velocity: 80,
        };
        assert_eq!(inst.note_on(76, 80, 3), vec![melody]);
        let release = MidiMessage::NoteOff {
            channel: 3,
            note: 76,
        };
        assert_eq!(inst.note_off(76, 3), vec![release]);
        // Below the split a key is still a chord root, and the chord keeps its channel.
        let chord = inst.note_on(60, 100, 2);
        assert_eq!(notes_on(&chord).len(), 4);
        assert!(
            chord
                .iter()
                .all(|m| matches!(m, MidiMessage::NoteOn { channel: 2, .. }))
        );
        inst.command(Command::ClearSplit);
        assert!(notes_on(&inst.note_on(76, 100, 0)).len() > 1);
    }

    #[test]
    fn bypass_passes_everything_through() {
        let mut inst = Instrument::new();
        inst.command(Command::ToggleBypass);
        let on = MidiMessage::NoteOn {
            channel: 0,
            note: 60,
            velocity: 100,
        };
        assert_eq!(inst.note_on(60, 100, 0), vec![on]);
        let off = MidiMessage::NoteOff {
            channel: 0,
            note: 60,
        };
        assert_eq!(inst.note_off(60, 0), vec![off]);
        assert!(inst.status().contains("BYPASS"));
    }
}
