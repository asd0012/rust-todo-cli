use crate::todo::{
    Todo, add_todo, edit_todo, delete_todo, mark_done, mark_done_many, update_priority,
    AddTodoResult, EditTodoResult,
};

fn sample_todos() -> Vec<Todo> {
    vec![
        Todo {
            id: 1,
            title: String::from("Buy milk"),
            done: false,
            priority: 1,
        },
        Todo {
            id: 3,
            title: String::from("Finish assignment"),
            done: false,
            priority: 2,
        },
    ]
}

#[test]
fn add_todo_adds_new_item_with_default_values() {
    let mut todos = sample_todos();

    add_todo(&mut todos, String::from("Practice Rust"));

    assert_eq!(todos.len(), 3);

    let new_todo = todos.last().unwrap();
    assert_eq!(new_todo.id, 4);
    assert_eq!(new_todo.title, "Practice Rust");
    assert!(!new_todo.done);
    assert_eq!(new_todo.priority, 1);
}

#[test]
fn add_todo_starts_id_from_1_when_list_is_empty() {
    let mut todos = Vec::new();

    add_todo(&mut todos, String::from("First task"));

    assert_eq!(todos.len(), 1);
    assert_eq!(todos[0].id, 1);
    assert_eq!(todos[0].title, "First task");
    assert!(!todos[0].done);
    assert_eq!(todos[0].priority, 1);
}

#[test]
fn delete_todo_removes_existing_todo() {
    let mut todos = sample_todos();

    let result = delete_todo(&mut todos, 1);

    assert!(result);
    assert_eq!(todos.len(), 1);
    assert_eq!(todos[0].id, 3);
}

#[test]
fn delete_todo_returns_false_when_id_not_found() {
    let mut todos = sample_todos();

    let result = delete_todo(&mut todos, 99);

    assert!(!result);
    assert_eq!(todos.len(), 2);
}

#[test]
fn mark_done_marks_existing_todo_as_done() {
    let mut todos = sample_todos();

    let result = mark_done(&mut todos, 3);

    assert!(result);
    assert!(todos[1].done);
}

#[test]
fn mark_done_returns_false_when_id_not_found() {
    let mut todos = sample_todos();

    let result = mark_done(&mut todos, 99);

    assert!(!result);
    assert!(!todos[0].done);
    assert!(!todos[1].done);
}

#[test]
fn update_priority_changes_priority_for_existing_todo() {
    let mut todos = sample_todos();

    let result = update_priority(&mut todos, 1, 5);

    assert!(result);
    assert_eq!(todos[0].priority, 5);
}

#[test]
fn update_priority_returns_false_when_id_not_found() {
    let mut todos = sample_todos();

    let result = update_priority(&mut todos, 99, 4);

    assert!(!result);
    assert_eq!(todos[0].priority, 1);
    assert_eq!(todos[1].priority, 2);
}

#[test]
fn add_todo_returns_duplicate_when_title_already_exists() {
    let mut todos = sample_todos();

    let result = add_todo(&mut todos, String::from(" buy milk "));

    match result {
        AddTodoResult::Duplicate { existing_id } => assert_eq!(existing_id, 1),
        _ => panic!("expected duplicate result"),
    }

    assert_eq!(todos.len(), 2);
}

#[test]
fn add_todo_returns_duplicate_case_insensitively() {
    let mut todos = sample_todos();

    let result = add_todo(&mut todos, String::from("FINISH ASSIGNMENT"));

    match result {
        AddTodoResult::Duplicate { existing_id } => assert_eq!(existing_id, 3),
        _ => panic!("expected duplicate result"),
    }

    assert_eq!(todos.len(), 2);
}

#[test]
fn edit_todo_updates_existing_title() {
    let mut todos = sample_todos();

    let result = edit_todo(&mut todos, 1, String::from("Practice Rust"));

    match result {
        EditTodoResult::Updated => {}
        _ => panic!("expected updated result"),
    }

    assert_eq!(todos[0].title, "Practice Rust");
}

#[test]
fn edit_todo_returns_not_found_when_id_does_not_exist() {
    let mut todos = sample_todos();

    let result = edit_todo(&mut todos, 99, String::from("Practice Rust"));

    match result {
        EditTodoResult::NotFound => {}
        _ => panic!("expected not found result"),
    }
}

#[test]
fn edit_todo_returns_duplicate_when_new_title_already_exists() {
    let mut todos = sample_todos();

    let result = edit_todo(&mut todos, 1, String::from(" finish assignment "));

    match result {
        EditTodoResult::Duplicate { existing_id } => assert_eq!(existing_id, 3),
        _ => panic!("expected duplicate result"),
    }

    assert_eq!(todos[0].title, "Buy milk");
}

#[test]
fn mark_done_many_marks_multiple_existing_todos() {
    let mut todos = sample_todos();

    let result = mark_done_many(&mut todos, vec![1, 3]);

    assert_eq!(result.updated_ids, vec![1, 3]);
    assert!(result.not_found_ids.is_empty());
    assert!(todos[0].done);
    assert!(todos[1].done);
}

#[test]
fn mark_done_many_handles_existing_and_missing_ids() {
    let mut todos = sample_todos();

    let result = mark_done_many(&mut todos, vec![1, 99, 3, 100]);

    assert_eq!(result.updated_ids, vec![1, 3]);
    assert_eq!(result.not_found_ids, vec![99, 100]);
    assert!(todos[0].done);
    assert!(todos[1].done);
}

#[test]
fn mark_done_many_returns_not_found_for_all_missing_ids() {
    let mut todos = sample_todos();

    let result = mark_done_many(&mut todos, vec![50, 99]);

    assert!(result.updated_ids.is_empty());
    assert_eq!(result.not_found_ids, vec![50, 99]);
    assert!(!todos[0].done);
    assert!(!todos[1].done);
}
