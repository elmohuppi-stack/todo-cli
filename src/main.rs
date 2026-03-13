//! Entry point for the ToDo CLI application.
//!
//! The binary parses a command from CLI arguments, loads the persisted task
//! list, applies the requested action, and writes updates back to disk.

mod commands;
mod models;
mod storage;

use std::fmt;

use commands::{Command, parse_command};
use models::Task;
use storage::{load_tasks, save_tasks};

const DATA_FILE: &str = "todos.json";

/// Standard result type for the application.
///
/// Every fallible operation in this crate returns `AppResult<T>` with a
/// domain-specific `AppError`.
type AppResult<T> = Result<T, AppError>;

/// Unified error type for CLI, file I/O, and JSON serialization errors.
#[derive(Debug)]
enum AppError {
    /// File read/write errors.
    Io(std::io::Error),
    /// JSON parsing and serialization errors.
    Serde(serde_json::Error),
    /// User-facing validation and command errors.
    Message(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Io(err) => write!(f, "I/O error: {err}"),
            AppError::Serde(err) => write!(f, "Data format error: {err}"),
            AppError::Message(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for AppError {}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        AppError::Io(err)
    }
}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        AppError::Serde(err)
    }
}

fn main() {
    if let Err(err) = run() {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }
}

/// Executes one CLI command from start to finish.
///
/// Flow:
/// 1. Parse command line input.
/// 2. Load tasks from `todos.json`.
/// 3. Apply command and persist changes if needed.
fn run() -> AppResult<()> {
    let command = parse_command(std::env::args().skip(1))?;
    let mut tasks = load_tasks(DATA_FILE)?;

    match command {
        Command::Add(title) => {
            let next_id = tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
            tasks.push(Task::new(next_id, title));
            save_tasks(DATA_FILE, &tasks)?;
            println!("Task added with id {next_id}.");
        }
        Command::List => print_tasks(&tasks),
        Command::Done(id) => {
            let task = tasks
                .iter_mut()
                .find(|task| task.id == id)
                .ok_or_else(|| AppError::Message(format!("No task with id {id}.")))?;
            task.done = true;
            save_tasks(DATA_FILE, &tasks)?;
            println!("Task {id} marked as done.");
        }
        Command::Delete(id) => {
            let before = tasks.len();
            tasks.retain(|task| task.id != id);
            if tasks.len() == before {
                return Err(AppError::Message(format!("No task with id {id}.")));
            }
            save_tasks(DATA_FILE, &tasks)?;
            println!("Task {id} deleted.");
        }
        Command::Help => print_help(),
    }

    Ok(())
}

/// Prints the current task list in a simple terminal format.
///
/// Completed tasks are displayed with `[x]`, open tasks with `[ ]`.
fn print_tasks(tasks: &[Task]) {
    if tasks.is_empty() {
        println!("No tasks yet. Add one with: cargo run -- add \"Buy milk\"");
        return;
    }

    for task in tasks {
        let marker = if task.done { "x" } else { " " };
        println!("[{}] {} - {}", marker, task.id, task.title);
    }
}

/// Prints CLI usage and available commands.
fn print_help() {
    println!("Simple ToDo CLI");
    println!();
    println!("Usage:");
    println!("  cargo run -- add \"Task title\"");
    println!("  cargo run -- list");
    println!("  cargo run -- done <id>");
    println!("  cargo run -- delete <id>");
}
