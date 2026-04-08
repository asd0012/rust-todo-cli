use clap::{Parser, Subcommand};

mod todo;
mod storage;

#[cfg(test)]
mod tests;

use todo::{
    print_todos, add_todo, edit_todo, delete_todo, mark_done_many, update_priority,
    AddTodoResult, EditTodoResult,
};
use storage::{load_todos, save_todos};

#[derive(Parser, Debug)]
#[command(name = "rust-todo-cli")]
#[command(version, about = "A simple command-line todo app written in Rust.")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    List,
    Add {
        title: String,
    },
    Edit {
        id: u32,
        title: String,
    },
    Done {
        ids: Vec<u32>,
    },
    Delete {
        id: u32,
    },
    Priority {
        id: u32,
        #[arg(value_parser = clap::value_parser!(u8).range(1..=5))]
        priority: u8,
    },
}

fn main() {
    let cli = Cli::parse();
    let mut todos = load_todos();

    match cli.command {
        Commands::List => {
            print_todos(&todos);
        }

        Commands::Add { title } => {
            match add_todo(&mut todos, title) {
                AddTodoResult::Added => {
                    save_todos(&todos);
                    println!("Todo added.\n");
                    print_todos(&todos);
                }
                AddTodoResult::Duplicate { existing_id } => {
                    println!("A similar todo already exists (id: {}).", existing_id);
                    println!("Use `cargo run -- edit {} \"new title\"` to modify it.", existing_id);
                }
                AddTodoResult::EmptyTitle => {
                    println!("Todo title cannot be empty.");
                }
            }
        }

        Commands::Done { ids } => {
            let result = mark_done_many(&mut todos, ids);

            if !result.updated_ids.is_empty() {
                save_todos(&todos);
                println!("Marked as done: {:?}.", result.updated_ids);
            }

            if !result.not_found_ids.is_empty() {
                println!("Not found: {:?}.", result.not_found_ids);
            }

            println!();
            print_todos(&todos);
        }

        Commands::Edit { id, title } => {
            match edit_todo(&mut todos, id, title) {
                EditTodoResult::Updated => {
                    save_todos(&todos);
                    println!("Todo updated.\n");
                    print_todos(&todos);
                }
                EditTodoResult::NotFound => {
                    println!("Todo with id {} not found.", id);
                }
                EditTodoResult::Duplicate { existing_id } => {
                    println!("Another todo already uses that title (id: {}).", existing_id);
                }
                EditTodoResult::EmptyTitle => {
                    println!("Todo title cannot be empty.");
                }
            }
        }
        
        Commands::Delete { id } => {
            if delete_todo(&mut todos, id) {
                save_todos(&todos);
                println!("Todo deleted.\n");
                print_todos(&todos);
            } else {
                println!("Todo with id {} not found.", id);
            }
        }

        Commands::Priority { id, priority } => {
            if update_priority(&mut todos, id, priority) {
                save_todos(&todos);
                println!("Todo priority updated.\n");
                print_todos(&todos);
            } else {
                println!("Todo with id {} not found.", id);
            }
        }
    }
}
