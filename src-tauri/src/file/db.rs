use rusqlite::Connection;

use crate::file::path::resolve_path;

#[tauri::command]
pub fn initialize_db() -> Result<(), String>{
    let conn = sqlite_open("tasks")?;
    conn.execute("CREATE TABLE IF NOT EXISTS Tasks(
        Id           TEXT PRIMARY KEY,
        Completed    INTEGER NOT NULL,
        Name         TEXT NOT NULL,
        Description  TEXT NOT NULL,
        Priority     INTEGER NOT NULL,
        CreatedAt    TEXT NOT NULL,
        UpdatedAt    TEXT NOT NULL\
    );", []).map_err(|_| "Не удалось выполнить запрос к БД".to_string())?;
    Ok(())
}

pub fn sqlite_open<S: std::fmt::Display>(db_name: S) -> Result<Connection, String>{
    let path = resolve_path(format!("{db_name}.db"))?;
    Connection::open(path).map_err(|e| e.to_string())
}