mod audio;
mod chord;
mod extensions;
mod midi;
mod midifile;
mod transcribe;

#[tauri::command]
fn describe(notes: Vec<u8>) -> Option<String> {
    chord::describe(&notes)
}

#[tauri::command]
fn parse_midi(bytes: Vec<u8>) -> Result<Vec<(f64, [u8; 3])>, String> {
    midifile::events(&bytes)
}

#[tauri::command]
fn start_listening(app: tauri::AppHandle) -> Result<String, String> {
    audio::start(app)
}

#[tauri::command]
fn stop_listening() {
    audio::stop()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            midi::start(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![describe, parse_midi, start_listening, stop_listening])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
