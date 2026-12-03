//! Listens to every MIDI input, including devices plugged in while the app runs,
//! and forwards their messages to the UI as `midi` events.

use midir::{MidiInput, MidiInputConnection};
use std::{collections::HashMap, thread, time::Duration};
use tauri::{AppHandle, Emitter};

pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let mut open: HashMap<String, MidiInputConnection<()>> = HashMap::new();
        loop {
            // midir has no plug/unplug events, so check the port list every second.
            let names: Vec<String> = match MidiInput::new("remuria") {
                Ok(m) => m.ports().iter().filter_map(|p| m.port_name(p).ok()).collect(),
                Err(_) => vec![],
            };
            open.retain(|name, _| names.contains(name)); // dropping a connection closes it

            for name in names.into_iter().filter(|n| !open.contains_key(n)).collect::<Vec<_>>() {
                let Ok(input) = MidiInput::new("remuria") else { continue };
                let Some(port) = input.ports().into_iter().find(|p| input.port_name(p).is_ok_and(|n| n == name))
                else { continue };
                let app = app.clone();
                let forward = move |_: u64, msg: &[u8], _: &mut ()| {
                    // Skip system messages (clock, active sensing): only notes and controls matter here.
                    if msg.first().is_some_and(|&s| s < 0xF0) {
                        let _ = app.emit("midi", msg.to_vec());
                    }
                };
                // Fails if another app holds the port; retried next second.
                if let Ok(conn) = input.connect(&port, "remuria", forward, ()) {
                    open.insert(name, conn);
                }
            }

            let mut connected: Vec<&String> = open.keys().collect();
            connected.sort();
            // Sent every tick rather than on change, so a freshly loaded UI catches up.
            let _ = app.emit("midi-devices", connected);
            thread::sleep(Duration::from_secs(1));
        }
    });
}
