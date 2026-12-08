//! theory-live: play chords from a MIDI keyboard. A key on the keyboard picks the root; keys on the
//! computer keyboard pick the chord kind and voicing. Chords go to a virtual MIDI port named
//! "theory-engine" (or to a named port), so any synth or DAW can play them. It sits in the middle of
//! a session: every other message from the controller (pedals, wheels, knobs, clock, SysEx) passes
//! through unchanged, chords keep the channel they were played on, and with a split the keys from
//! the split up pass through as a melody.
//!
//! Usage:
//!   theory-live --list                         list MIDI ports
//!   theory-live [--input NAME] [--output NAME] NAME matches part of a port name
//!   theory-live --virtual-input                take input from a virtual port "theory-engine in"
//!   theory-live --headless                     no keyboard commands; print each chord on a line
//!                                              (also used when stdin is not a terminal)
//!
//! Connect the controller before starting: a MIDI client sees the ports that existed when it
//! started.

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::terminal::{self, ClearType};
use crossterm::{cursor, execute, style::Print};
use midir::{Ignore, MidiInput, MidiOutput, MidiOutputConnection};
use std::error::Error;
use std::io::{IsTerminal, Write, stdout};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;
use theory_live::{Command, Instrument, MidiMessage, chord_kinds};

/// Computer keys that select chord kinds, in the order of `chord_kinds()`.
const KIND_KEYS: [char; 19] = [
    '1', '2', '3', '4', 'q', 'w', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p', 'a', 's', 'd', 'f', 'g',
];

fn main() {
    if let Err(e) = run() {
        eprintln!("theory-live: {e}");
        std::process::exit(1);
    }
}

fn arg_value(args: &[String], flag: &str) -> Option<String> {
    let i = args.iter().position(|a| a == flag)?;
    args.get(i + 1).cloned()
}

fn matches(name: &str, wanted: &str) -> bool {
    name.to_lowercase().contains(&wanted.to_lowercase())
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    let mut midi_in = MidiInput::new("theory-engine")?;
    midi_in.ignore(Ignore::None);
    let midi_out = MidiOutput::new("theory-engine")?;

    if args.iter().any(|a| a == "--list") {
        println!("MIDI inputs:");
        for p in midi_in.ports() {
            println!("  {}", midi_in.port_name(&p)?);
        }
        println!("MIDI outputs:");
        for p in midi_out.ports() {
            println!("  {}", midi_out.port_name(&p)?);
        }
        return Ok(());
    }

    let (output, output_name) = match arg_value(&args, "--output") {
        Some(wanted) => {
            let port = midi_out
                .ports()
                .into_iter()
                .find(|p| {
                    midi_out
                        .port_name(p)
                        .is_ok_and(|name| matches(&name, &wanted))
                })
                .ok_or("no matching MIDI output: see --list")?;
            let name = midi_out.port_name(&port)?;
            let connection = midi_out
                .connect(&port, "theory-engine")
                .map_err(|e| e.to_string())?;
            (connection, name)
        }
        None => (
            virtual_output(midi_out)?,
            String::from("virtual port \"theory-engine\""),
        ),
    };

    let output = Arc::new(Mutex::new(output));
    let instrument = Arc::new(Mutex::new(Instrument::new()));
    let (status_tx, status_rx) = mpsc::channel::<String>();

    let on_message = midi_handler(instrument.clone(), output.clone(), status_tx.clone());
    let (_input_connection, input_name) = if args.iter().any(|a| a == "--virtual-input") {
        (
            Connected::Virtual(connect_virtual_input(midi_in, on_message)?),
            String::from("virtual port \"theory-engine in\""),
        )
    } else {
        let wanted = arg_value(&args, "--input");
        let port = midi_in
            .ports()
            .into_iter()
            .find(|p| {
                let name = midi_in.port_name(p).unwrap_or_default();
                match &wanted {
                    Some(w) => matches(&name, w),
                    None => !matches(&name, "theory-engine"),
                }
            })
            .ok_or("no matching MIDI input: connect the controller, see --list, or use --virtual-input")?;
        let name = midi_in.port_name(&port)?;
        let connection = midi_in
            .connect(&port, "theory-engine", on_message, ())
            .map_err(|e| e.to_string())?;
        (Connected::Port(connection), name)
    };

    if args.iter().any(|a| a == "--headless") || !std::io::stdin().is_terminal() {
        println!("theory-live (headless): input {input_name}, output {output_name}");
        let _ = stdout().flush();
        while let Ok(status) = status_rx.recv() {
            println!("{status}");
            let _ = stdout().flush();
        }
        return Ok(());
    }

    let _terminal = RawTerminal::enter()?;
    print_help(&input_name, &output_name)?;
    let _ = status_tx.send(instrument.lock().expect("instrument lock").status());
    loop {
        if event::poll(Duration::from_millis(20))?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            let quit = key.code == KeyCode::Esc
                || (key.code == KeyCode::Char('c')
                    && key.modifiers.contains(KeyModifiers::CONTROL));
            if quit {
                let messages = instrument
                    .lock()
                    .expect("instrument lock")
                    .command(Command::AllNotesOff);
                send(&output, &messages);
                break;
            }
            if let KeyCode::Char(c) = key.code
                && let Some(command) = command_for(c)
            {
                let messages = {
                    let mut inst = instrument.lock().expect("instrument lock");
                    let messages = inst.command(command);
                    let _ = status_tx.send(inst.status());
                    messages
                };
                send(&output, &messages);
            }
        }
        let mut latest = None;
        while let Ok(status) = status_rx.try_recv() {
            latest = Some(status);
        }
        if let Some(status) = latest {
            draw_status(&status)?;
        }
    }
    Ok(())
}

/// Keeps an input connection open for as long as it lives.
enum Connected {
    Port(#[allow(dead_code)] midir::MidiInputConnection<()>),
    Virtual(#[allow(dead_code)] midir::MidiInputConnection<()>),
}

/// What to do with each incoming message: notes go to the instrument, everything else passes
/// through to the output.
fn midi_handler(
    instrument: Arc<Mutex<Instrument>>,
    output: Arc<Mutex<MidiOutputConnection>>,
    status: mpsc::Sender<String>,
) -> impl FnMut(u64, &[u8], &mut ()) + Send + 'static {
    move |_stamp, message, _| {
        let messages = {
            let mut inst = instrument.lock().expect("instrument lock");
            let messages = match message {
                [kind, note, velocity] if kind & 0xF0 == 0x90 && *velocity > 0 => {
                    inst.note_on(*note, *velocity, kind & 0x0F)
                }
                [kind, note, _] if kind & 0xF0 == 0x80 || kind & 0xF0 == 0x90 => {
                    inst.note_off(*note, kind & 0x0F)
                }
                _ => {
                    let _ = output.lock().expect("output lock").send(message);
                    return;
                }
            };
            let _ = status.send(inst.status());
            messages
        };
        send(&output, &messages);
    }
}

#[cfg(unix)]
fn connect_virtual_input(
    midi_in: MidiInput,
    on_message: impl FnMut(u64, &[u8], &mut ()) + Send + 'static,
) -> Result<midir::MidiInputConnection<()>, Box<dyn Error>> {
    use midir::os::unix::VirtualInput;
    midi_in
        .create_virtual("theory-engine in", on_message, ())
        .map_err(|e| e.to_string().into())
}

#[cfg(not(unix))]
fn connect_virtual_input(
    _: MidiInput,
    _: impl FnMut(u64, &[u8], &mut ()) + Send + 'static,
) -> Result<midir::MidiInputConnection<()>, Box<dyn Error>> {
    Err("virtual ports need macOS or Linux".into())
}

fn command_for(c: char) -> Option<Command> {
    if let Some(k) = KIND_KEYS.iter().position(|&x| x == c) {
        return Some(Command::Kind(k));
    }
    Some(match c {
        'z' => Command::FewerNotes,
        'x' => Command::MoreNotes,
        'c' => Command::NarrowerSpread,
        'v' => Command::WiderSpread,
        'b' => Command::NextInversion,
        'n' => Command::RegisterDown,
        'm' => Command::RegisterUp,
        'k' => Command::ArmTonic,
        'j' => Command::NextMode,
        'h' => Command::ToggleFollow,
        'l' => Command::ToggleLatch,
        ' ' => Command::AllNotesOff,
        '0' => Command::ToggleBypass,
        ';' => Command::ArmSplit,
        '\'' => Command::ClearSplit,
        _ => return None,
    })
}

fn send(output: &Arc<Mutex<MidiOutputConnection>>, messages: &[MidiMessage]) {
    let mut out = output.lock().expect("output lock");
    for m in messages {
        let bytes = match *m {
            MidiMessage::NoteOn {
                channel,
                note,
                velocity,
            } => [0x90 | channel, note, velocity],
            MidiMessage::NoteOff { channel, note } => [0x80 | channel, note, 0],
        };
        let _ = out.send(&bytes);
    }
}

#[cfg(unix)]
fn virtual_output(midi_out: MidiOutput) -> Result<MidiOutputConnection, Box<dyn Error>> {
    use midir::os::unix::VirtualOutput;
    midi_out
        .create_virtual("theory-engine")
        .map_err(|e| e.to_string().into())
}

#[cfg(not(unix))]
fn virtual_output(_: MidiOutput) -> Result<MidiOutputConnection, Box<dyn Error>> {
    Err("virtual ports need macOS or Linux; pass --output NAME".into())
}

/// Raw mode for the terminal while the program runs, restored on exit or panic.
struct RawTerminal;

impl RawTerminal {
    fn enter() -> Result<Self, Box<dyn Error>> {
        terminal::enable_raw_mode()?;
        Ok(RawTerminal)
    }
}

impl Drop for RawTerminal {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
        println!();
    }
}

fn print_help(input: &str, output: &str) -> Result<(), Box<dyn Error>> {
    let mut out = stdout();
    let mut line = |s: String| execute!(out, Print(s), Print("\r\n"));
    line(format!("theory-live: input {input}, output {output}"))?;
    line(String::from("chord kinds:"))?;
    let names: Vec<String> = chord_kinds()
        .iter()
        .zip(KIND_KEYS)
        .map(|(k, c)| format!("{c} {}", k.name()))
        .collect();
    for chunk in names.chunks(5) {
        line(format!("  {}", chunk.join("   ")))?;
    }
    line(String::from(
        "z/x fewer/more notes   c/v narrower/wider spread   b bass (inversion)   n/m octave down/up",
    ))?;
    line(String::from(
        "k set tonic (then press a key)   j next mode   h follow modulations   l latch   space all off   esc quit",
    ))?;
    line(String::from(
        "; split (then press the lowest melody key)   ' no split   0 bypass",
    ))?;
    line(String::new())?;
    Ok(())
}

fn draw_status(status: &str) -> Result<(), Box<dyn Error>> {
    let width = terminal::size().map(|(w, _)| w as usize).unwrap_or(120);
    let shown: String = status.chars().take(width.saturating_sub(1)).collect();
    let mut out = stdout();
    execute!(
        out,
        cursor::MoveToColumn(0),
        terminal::Clear(ClearType::CurrentLine),
        Print(shown)
    )?;
    out.flush()?;
    Ok(())
}
