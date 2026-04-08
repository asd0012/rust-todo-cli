# Rust Todo CLI

A simple command-line todo app written in Rust.
A small Rust CLI project for practicing argument parsing, file I/O, testing, and basic app design.

## Features

- List todos
- Add a todo
- Warn when adding a duplicate todo
- Edit an existing todo
- Mark one or multiple todos as done
- Delete a todo
- Change todo priority
- Save and load todos from `todos.json`
- Unit tests for core todo logic

## Commands

- `cargo run -- help`
- `cargo run -- list`
- `cargo run -- add "todo title"`
- `cargo run -- edit <id> "new title"`
- `cargo run -- done <id> <id>...`
- `cargo run -- delete <id>`
- `cargo run -- priority <id> <priority>`

## Examples

- `cargo run -- add "buy milk"`
- `cargo run -- edit 3 "buy oat milk"`
- `cargo run -- done 2`
- `cargo run -- done 2 3 4`
- `cargo run -- delete 5`
- `cargo run -- priority 3 5`

## Testing

- `cargo test`

## Notes

- Priority must be between 1 and 5
- New todos default to priority 1
- Duplicate titles are checked case-insensitively after trimming spaces
- If a similar todo already exists, the app warns the user and suggests using `edit`
- Deleted todo IDs are not reused
- Data is stored in `todos.json`
