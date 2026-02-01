mod file;
mod task;

use file::db::initialize_db;
use task::get::list_task;
use task::set::*;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            initialize_db,
            // Task get
            list_task,
            // Task set
            create_task, toggle_task, edit_task, delete_task
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
