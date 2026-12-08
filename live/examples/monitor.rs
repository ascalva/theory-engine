//! Print what arrives on a MIDI port: `cargo run --example monitor -- [NAME] [SECONDS]`.
//! NAME matches part of an input port name (default "theory-engine", the live app's output).
//! Note messages print one per line; clock and active sensing are counted, not printed.

use midir::{Ignore, MidiInput};
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

fn describe(message: &[u8]) -> String {
    let name = |n: u8| format!("{}{}", NAMES[(n % 12) as usize], n as i32 / 12 - 1);
    match message {
        [kind, note, velocity] if kind & 0xF0 == 0x90 && *velocity > 0 => {
            format!(
                "note on  ch{:<2} {:>3} {:<4} vel {}",
                (kind & 0x0F) + 1,
                note,
                name(*note),
                velocity
            )
        }
        [kind, note, _] if kind & 0xF0 == 0x80 || kind & 0xF0 == 0x90 => {
            format!(
                "note off ch{:<2} {:>3} {}",
                (kind & 0x0F) + 1,
                note,
                name(*note)
            )
        }
        [kind, a, b] if kind & 0xF0 == 0xB0 => {
            format!("control  ch{:<2} cc {a} = {b}", (kind & 0x0F) + 1)
        }
        [kind, lsb, msb] if kind & 0xF0 == 0xE0 => {
            let value = ((*msb as i32) << 7 | *lsb as i32) - 8192;
            format!("bend     ch{:<2} {value:+}", (kind & 0x0F) + 1)
        }
        other => format!("{other:02X?}"),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let wanted = args
        .get(1)
        .cloned()
        .unwrap_or_else(|| String::from("theory-engine"));
    let seconds: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(60);
    let mut input = MidiInput::new("theory-engine monitor")?;
    input.ignore(Ignore::None);
    let port = input
        .ports()
        .into_iter()
        .find(|p| {
            input
                .port_name(p)
                .is_ok_and(|n| n.to_lowercase().contains(&wanted.to_lowercase()))
        })
        .ok_or("no matching MIDI input")?;
    println!("listening to {} for {seconds} s", input.port_name(&port)?);
    let start = Instant::now();
    let quiet = Arc::new(Mutex::new((0usize, 0usize)));
    let counts = quiet.clone();
    let _connection = input.connect(
        &port,
        "monitor",
        move |_, message, _| match message {
            [0xF8] => counts.lock().expect("counts").0 += 1,
            [0xFE] => counts.lock().expect("counts").1 += 1,
            _ => {
                println!(
                    "{:>7.3} s  {}",
                    start.elapsed().as_secs_f64(),
                    describe(message)
                );
                let _ = std::io::stdout().flush();
            }
        },
        (),
    )?;
    std::thread::sleep(Duration::from_secs(seconds));
    let (clock, sensing) = *quiet.lock().expect("counts");
    println!("clock messages: {clock}, active sensing: {sensing}");
    Ok(())
}
