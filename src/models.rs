use serde::{Deserialize, Serialize};

/// A single ToDo item persisted in `todos.json`.
#[derive(Debug, Serialize, Deserialize)]
pub struct Task {
    /// Stable identifier used by `done` and `delete` commands.
    pub id: u64,
    /// Human-readable task text.
    pub title: String,
    /// Completion status.
    pub done: bool,
}

impl Task {
    /// Creates a new open task.
    pub fn new(id: u64, title: String) -> Self {
        Self {
            id,
            title,
            done: false,
        }
    }
}