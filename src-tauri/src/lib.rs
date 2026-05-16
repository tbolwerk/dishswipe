use tauri::{AppHandle, Manager};
use std::fs;
use std::path::PathBuf;

fn data_path(app: &AppHandle, key: &str) -> PathBuf {
    let dir = app.path().app_data_dir().expect("Failed to get app data dir");
    fs::create_dir_all(&dir).ok();
    dir.join(format!("{}.json", key))
}

#[tauri::command]
fn save_data(app: AppHandle, key: String, value: String) -> Result<(), String> {
    let path = data_path(&app, &key);
    fs::write(&path, value).map_err(|e| e.to_string())
}

#[tauri::command]
fn load_data(app: AppHandle, key: String) -> Result<Option<String>, String> {
    let path = data_path(&app, &key);
    if path.exists() {
        fs::read_to_string(&path).map(Some).map_err(|e| e.to_string())
    } else {
        Ok(None)
    }
}

#[tauri::command]
fn haptic_feedback(_style: String) {
    // Handled by tauri-plugin-haptics on device
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_haptics::init())
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![
            save_data,
            load_data,
            haptic_feedback,
        ])
        .run(tauri::generate_context!())
        .expect("error while running DishSwipe");
}
