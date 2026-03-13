use crate::{AppError, AppResult};

/// Supported CLI commands.
///
/// Each variant carries the minimum data required to execute the action.
pub enum Command {
    /// Adds a new task with the provided title.
    Add(String),
    /// Prints all tasks.
    List,
    /// Marks a task as completed by id.
    Done(u64),
    /// Deletes a task by id.
    Delete(u64),
    /// Prints usage help.
    Help,
}

/// Parses command line arguments into a typed [`Command`].
///
/// Missing input defaults to `Help`, making the CLI beginner-friendly.
pub fn parse_command(mut args: impl Iterator<Item = String>) -> AppResult<Command> {
    let Some(cmd) = args.next() else {
        return Ok(Command::Help);
    };

    match cmd.as_str() {
        "add" => {
            let title = args.collect::<Vec<_>>().join(" ");
            if title.trim().is_empty() {
                return Err(AppError::Message("Task title cannot be empty.".to_string()));
            }
            Ok(Command::Add(title))
        }
        "list" => Ok(Command::List),
        "done" => Ok(Command::Done(parse_id(args.next(), "done")?)),
        "delete" => Ok(Command::Delete(parse_id(args.next(), "delete")?)),
        "help" | "--help" | "-h" => Ok(Command::Help),
        other => Err(AppError::Message(format!(
            "Unknown command '{other}'. Use 'help' for usage."
        ))),
    }
}

/// Parses and validates an integer task id for commands like `done`/`delete`.
fn parse_id(id_arg: Option<String>, command: &str) -> AppResult<u64> {
    let raw = id_arg.ok_or_else(|| AppError::Message(format!("Usage: {command} <id>")))?;
    raw.parse::<u64>()
        .map_err(|_| AppError::Message(format!("Invalid id '{raw}'. Expected a number.")))
}