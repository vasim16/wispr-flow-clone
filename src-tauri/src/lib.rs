use std::sync::Mutex;
use tauri::State;

mod audio;
use audio::AudioController;

struct RecorderState {
    controller: Mutex<AudioController>,
}

#[tauri::command]
fn start_recording(state: State<RecorderState>) {
    println!("Recording started");
    state.controller.lock().unwrap().start();
}

#[tauri::command]
fn stop_recording(state: State<RecorderState>) {
    println!("Recording stopped");
    state.controller.lock().unwrap().stop();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(RecorderState {
            controller: Mutex::new(AudioController::new()),
        })
        .invoke_handler(tauri::generate_handler![
            start_recording,
            stop_recording
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
