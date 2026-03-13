use std::fs;
use std::io;
use std::path::Path;

use crate::models::Task;
use crate::AppResult;

/// Loads tasks from a JSON file.
///
/// Returns an empty list if the file does not exist or is empty.
pub fn load_tasks(path: impl AsRef<Path>) -> AppResult<Vec<Task>> {
    let path = path.as_ref();
    if !path.exists() {
        return Ok(Vec::new());
    }

    let content = fs::read_to_string(path)?;
    if content.trim().is_empty() {
        return Ok(Vec::new());
    }

    let tasks = serde_json::from_str::<Vec<Task>>(&content)?;
    Ok(tasks)
}

/// Saves tasks to a JSON file in pretty-printed format.
///
/// Permission issues are mapped to a clearer user-facing error message.
pub fn save_tasks(path: impl AsRef<Path>, tasks: &[Task]) -> AppResult<()> {
    let json = serde_json::to_string_pretty(tasks)?;
    fs::write(path, json).map_err(|err| {
        if err.kind() == io::ErrorKind::PermissionDenied {
            io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Permission denied while writing todos.json",
            )
        } else {
            err
        }
    })?;
    Ok(())
}