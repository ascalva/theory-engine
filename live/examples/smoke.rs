//! End-to-end check through the system's MIDI: with `theory-live --virtual-input --headless`
//! running, send a few keys to "theory-engine in" and print what arrives on "theory-engine".

use midir::{Ignore, MidiInput, MidiOutput};
use std::error::Error;
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::Duration;

fn main() -> Result<(), Box<dyn Error>> {
    // A process keeps the port list it saw when it first opened MIDI (the list refreshes only on
    // an event loop), so give theory-live a moment to create its ports before opening any.
    sleep(Duration::from_millis(2000));
    let mut midi_in = MidiInput::new("smoke")?;
    midi_in.ignore(Ignore::None);
    let source = midi_in
        .ports()
        .into_iter()
        .find(|p| midi_in.port_name(p).is_ok_and(|n| n == "theory-engine"))
        .ok_or("the theory-engine output port is not there")?;
    let received: Arc<Mutex<Vec<Vec<u8>>>> = Arc::default();
    let sink = received.clone();
    let _listening = midi_in
        .connect(
            &source,
            "smoke-in",
            move |_, m, _| sink.lock().unwrap().push(m.to_vec()),
            (),
        )
        .map_err(|e| e.to_string())?;

    let midi_out = MidiOutput::new("smoke")?;
    let destination = midi_out
        .ports()
        .into_iter()
        .find(|p| midi_out.port_name(p).is_ok_and(|n| n == "theory-engine in"))
        .ok_or("the theory-engine in port is not there")?;
    let mut keys = midi_out
        .connect(&destination, "smoke-out")
        .map_err(|e| e.to_string())?;

    for (channel, note) in [(0u8, 62u8), (0, 63), (2, 64)] {
        keys.send(&[0x90 | channel, note, 100])?;
        sleep(Duration::from_millis(150));
        keys.send(&[0x80 | channel, note, 0])?;
        sleep(Duration::from_millis(150));
    }
    keys.send(&[0xF8])?; // a clock tick passes through
    keys.send(&[0xB0, 64, 127])?; // a sustain pedal message passes through
    sleep(Duration::from_millis(300));
    for m in received.lock().unwrap().iter() {
        println!("{m:?}");
    }
    Ok(())
}
