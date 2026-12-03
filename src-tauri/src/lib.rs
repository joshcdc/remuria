mod chord;
mod midi;

#[tauri::command]
fn describe(notes: Vec<u8>) -> Option<String> {
    chord::describe(&notes)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            midi::start(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![describe])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
