use chrono::Utc;
use uuid::Uuid;

use crate::{file::db::sqlite_open, task::Task};

#[tauri::command]
pub fn create_task(name: String, description: String, priority: u8) -> Result<(), String>{
    let now_dt = Utc::now().to_rfc3339();
    let task = Task {
        id: Uuid::now_v7().to_string(),
        completed: false,
        name,
        description,
        priority,
        created_at: now_dt.clone(),
        updated_at: now_dt
    };

    let conn = sqlite_open("tasks")?;
    conn.execute(
        "INSERT INTO Tasks VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        (
            &task.id, if task.completed {0} else {1}, &task.name,
            &task.description, task.priority, task.created_at, task.updated_at
        )
    ).map_err(|err| err.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn toggle_task(id: String, completed: bool) -> Result<(), String>{
    let conn = sqlite_open("tasks")?;
    conn.execute(
        "UPDATE Tasks SET completed = (?1) WHERE id = (?2)",
        (if completed {0} else {1}, id)
    ).map_err(|err| err.to_string())?;
    Ok(())
}
#[tauri::command]
pub fn edit_task(id: String, name: String, description: String, priority: u8) 
-> Result<(), String>{
    let conn = sqlite_open("tasks")?;
    conn.execute("
        UPDATE Tasks SET \
            name = (?1),\
            description = (?2),\
            priority = (?3),\
            updatedAt = (?4)\
        WHERE id = (?5)
    ", (
        name, description, priority, Utc::now().to_rfc3339(), id
    )).map_err(|err| err.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn delete_task(id: String) -> Result<(), String>{
    let conn = sqlite_open("tasks")?;
    conn.execute(
        "DELETE FROM Tasks WHERE id = (?1)", [id]
    ).map_err(|err| err.to_string())?;
    Ok(())
}