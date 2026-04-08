use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Todo {
    pub id: u32,
    pub title: String,
    pub done: bool,
    pub priority: u8,
}

pub struct BulkDoneResult {
    pub updated_ids: Vec<u32>,
    pub not_found_ids: Vec<u32>,
}

pub enum AddTodoResult {
    Added,
    Duplicate { existing_id: u32 },
    EmptyTitle,
}

pub enum EditTodoResult {
    Updated,
    NotFound,
    Duplicate { existing_id: u32 },
    EmptyTitle,
}

fn normalize_title(title: &str) -> String {
    title.trim().to_lowercase()
}

fn find_duplicate_todo<'a>(
    todos: &'a [Todo],
    title: &str,
    exclude_id: Option<u32>,
) -> Option<&'a Todo> {
    let normalized_title = normalize_title(title);

    todos.iter().find(|todo| {
        Some(todo.id) != exclude_id && normalize_title(&todo.title) == normalized_title
    })
}

pub fn print_todos(todos: &[Todo]) {
    if todos.is_empty() {
        println!("No todos yet.");
        return;
    }

    println!("My Todo List:");
    for todo in todos {
        let status = if todo.done { "[x]" } else { "[ ]" };
        println!("{} {} - {} (priority:{})", status, todo.id, todo.title, todo.priority);
    }
}

pub fn update_priority(todos: &mut Vec<Todo>, id: u32, priority: u8) -> bool {
    for todo in todos {
        if todo.id == id {
            todo.priority = priority;
            return true;
        }
    }
    false
}

pub fn add_todo(todos: &mut Vec<Todo>, title: String) -> AddTodoResult {
    let cleaned_title = title.trim().to_string();

    if cleaned_title.is_empty() {
        return AddTodoResult::EmptyTitle;
    }

    if let Some(existing) = find_duplicate_todo(todos, &cleaned_title, None) {
        return AddTodoResult::Duplicate {
            existing_id: existing.id,
        };
    }

    let new_id = todos.iter()
        .map(|todo| todo.id)
        .max()
        .unwrap_or(0) + 1;

    let new_todo = Todo {
        id: new_id,
        title: cleaned_title,
        done: false,
        priority: 1,
    };

    todos.push(new_todo);
    AddTodoResult::Added
}

pub fn edit_todo(todos: &mut Vec<Todo>, id: u32, new_title: String) -> EditTodoResult {
    let cleaned_title = new_title.trim().to_string();

    if cleaned_title.is_empty() {
        return EditTodoResult::EmptyTitle;
    }

    if !todos.iter().any(|todo| todo.id == id) {
        return EditTodoResult::NotFound;
    }

    if let Some(existing) = find_duplicate_todo(todos, &cleaned_title, Some(id)) {
        return EditTodoResult::Duplicate {
            existing_id: existing.id,
        };
    }

    if let Some(todo) = todos.iter_mut().find(|todo| todo.id == id) {
        todo.title = cleaned_title;
        EditTodoResult::Updated
    } else {
        EditTodoResult::NotFound
    }
}

pub fn delete_todo(todos: &mut Vec<Todo>, id: u32) -> bool {
    if let Some(index) = todos.iter().position(|todo| todo.id == id) {
        todos.remove(index);
        true
    } else {
        false
    }
}

pub fn mark_done(todos: &mut Vec<Todo>, id: u32) -> bool {
    for todo in todos {
        if todo.id == id {
            todo.done = true;
            return true;
        }
    }
    false
}

pub fn mark_done_many(todos: &mut Vec<Todo>, ids: Vec<u32>) -> BulkDoneResult {
    let mut updated_ids = Vec::new();
    let mut not_found_ids = Vec::new();

    for id in ids {
        if mark_done(todos, id) {
            updated_ids.push(id);
        } else {
            not_found_ids.push(id);
        }
    }

    BulkDoneResult {
        updated_ids,
        not_found_ids,
    }
}
