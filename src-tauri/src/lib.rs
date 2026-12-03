mod chord;
mod extensions;
mod midi;
mod midifile;

#[tauri::command]
fn describe(notes: Vec<u8>) -> Option<String> {
    chord::describe(&notes)
}

#[tauri::command]
fn parse_midi(bytes: Vec<u8>) -> Result<Vec<(f64, [u8; 3])>, String> {
    midifile::events(&bytes)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            midi::start(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![describe, parse_midi])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
