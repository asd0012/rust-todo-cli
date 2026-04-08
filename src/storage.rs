use std::fs;
use crate::todo::Todo;

pub fn load_todos() -> Vec<Todo> {
    let file_content = fs::read_to_string("todos.json");

    match file_content {
        Ok(content) => {
            if content.trim().is_empty() {
                Vec::new()
            } else {
                serde_json::from_str(&content).unwrap_or_else(|_| Vec::new())
            }
        }
        Err(_) => Vec::new(),
    }
}

pub fn save_todos(todos: &Vec<Todo>) {
    let json = serde_json::to_string_pretty(todos).unwrap();
    fs::write("todos.json", json).unwrap();
}
