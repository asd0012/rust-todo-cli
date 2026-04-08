# Rust Todo CLI

A simple command-line todo app written in Rust.

Features
- List todos
- Add a todo
- Mark a todo as done
- Delete a todo
- Change todo priority
- Save/load todos from `todos.json`

Commands
- `cargo run -- help`
- `cargo run -- list`
- `cargo run -- add "todo title"`
- `cargo run -- done <id>`
- `cargo run -- delete <id>`
- `cargo run -- priority <id> <priority>`

Notes
- Priority must be between 1 and 5
- New todos default to priority 1
- Data is stored in `todos.json`
