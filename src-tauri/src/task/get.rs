use crate::{file::db::sqlite_open, task::Task};

#[tauri::command]
pub fn list_task() -> Result<Vec<Result<Task, String>>, String>{
    let conn = sqlite_open("tasks")?;
    
    let mut stmt = conn.prepare("SELECT * FROM Tasks")
        .map_err(|err| err.to_string())?;
    let tasks_iter = stmt.query_map([], |r| {
        Ok(Task {
            id:          r.get("Id")?,
            completed:   r.get::<&str, u8>("Completed")? == 0,
            name:        r.get("Name")?,
            description: r.get("Description")?,
            priority:    r.get::<&str, u8>("Priority")?,
            created_at:  r.get("CreatedAt")?,
            updated_at:  r.get("UpdatedAt")?
        })
    }).map_err(|err| err.to_string())?;

    Ok(
        tasks_iter.map(|t| {
            t.map_err(|err| err.to_string())
        }).collect()
    )
}