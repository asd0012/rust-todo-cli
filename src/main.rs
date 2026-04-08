use std::fs;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct Todo {
    id: u32,
    title: String,
    done: bool,
    priority: u8,
}

fn print_todos(todos: &[Todo]) {
    if todos.is_empty()
    {
        println!("No todos yet.");
        return ;
    }
    println!("My Todo List:");
    for todo in todos{
        let status = if todo.done {"[x]"} else {"[ ]"};
        println!("{} {} - {} (priority:{})", status, todo.id, todo.title, todo.priority);
    }

}

fn print_help()
{
    println!("Usage:");
    println!("  cargo run -- help");
    println!("  cargo run -- list");
    println!("  cargo run -- add \"todo title\"");
    println!("  cargo run -- done <id>");
    println!("  cargo run -- delete <id>");
    println!("  cargo run -- priority <id> <priority>");
}

fn update_priority(todos: &mut Vec<Todo>, id:u32, priority: u8) -> bool
{
    for todo in todos
    {
        if todo.id == id
        {
            todo.priority = priority;
            return true;
        }
    }
    false
}

fn get_id_arg(args: &[String], command: &str) -> Option<u32> 
{
    if args.len() < 3
    {
        println!("Example: cargo run -- {} <id>", command);
        return None;
    }

    match args[2].parse()
    {
        Ok(num) => Some(num),
        Err(_) => 
        {
            println!("Please enter a valid number.");
            None
        }
    }
}

fn get_priority_arg(args: &[String]) -> Option<u8>
{
    if args.len() != 4
    {
        println!("Example: cargo run -- priority <id> <priority>");
        println!("Priority must be between 1 and 5.");
        return None;
    }

   let priority: u8 = match args[3].parse() 
    {
        Ok(num) => num,
        Err(_) => 
        {
            println!("Please enter a valid priority number.");
            return None;
        }
    };

   if (1..=5).contains(&priority)
   {
        Some(priority)   
   } else {
        println!("Priority must be between 1 and 5.");
        None
   }
}

fn add_todo(todos: &mut Vec<Todo>, title:String) {
    let new_id = todos.iter()
        .map(|todo| todo.id)
        .max()
        .unwrap_or(0) + 1;

    let new_todo = Todo{
        id: new_id,
        title,
        done:false,
        priority: 1,
    };

    todos.push(new_todo);
}

fn delete_todo(todos: &mut Vec<Todo>, id:u32) -> bool
{
    if let Some(index) = todos.iter().position(|todo| todo.id == id)
    {
        todos.remove(index);
        true
    } else{
        false
    }
}

fn mark_done(todos: &mut Vec<Todo>, id:u32) -> bool{
    for todo in todos
    {
        if todo.id == id 
        {
            todo.done = true;
            return true;
        }
    }
    false
}

fn load_todos() -> Vec<Todo>{
    let file_content = fs::read_to_string("todos.json");

    match file_content{
        Ok(content) =>{
            if content.trim().is_empty(){
                Vec::new()
            }
            else
            {
                serde_json::from_str(&content).unwrap_or_else(|_| Vec::new())
            }
        }
        Err(_) => Vec::new(),
    }
}

fn save_todos(todos: &Vec<Todo>){
    let json = serde_json::to_string_pretty(todos).unwrap();
    fs::write("todos.json", json).unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let mut todos = load_todos();
        
    if args.len() < 2
    {
        print_help();
        return;
    }

    match args[1].as_str() {
        "list" => 
        {
            if args.len() != 2 {
                println!("Usage: cargo run -- list");
                return;
            }
            print_todos(&todos)
        }

        "add" => {
            if args.len() < 3{
                println!("Please provide a title.");
                println!("Example: cargo run -- add \"buy eggs\"");
                return;
            }
            let title = args[2..].join(" ");
            add_todo(&mut todos, title);
            save_todos(&todos);
            println!("Todo added. \n");
            print_todos(&todos);
        }

        "done" => {
            let id = match get_id_arg(&args, "done")
            {
                Some(id) => id,
                None => return,
            };

            if mark_done(&mut todos, id) 
            {
                save_todos(&todos);
                println!("Todo marked as done. \n");
                print_todos(&todos);
            } else {
                println!("Todo with id {} not found.", id);
            }
        }

        "delete" => {
            let id = match get_id_arg(&args, "delete")
            {
                Some(id) => id,
                None => return,
            };

            if delete_todo(&mut todos, id) 
            {
                save_todos(&todos);
                println!("Todo deleted. \n");
                print_todos(&todos);
            } else {
                println!("Todo with id {} not found.", id);
            }
        }

        "help" =>
        {
            if args.len() != 2 
            {
                println!("Usage: cargo run -- help");
                return;
            }
            print_help();
        }
        
        "priority" =>
        {
            let id = match get_id_arg(&args, "priority")
            {
                Some(id) => id,
                None => return,
            };

            let priority = match get_priority_arg(&args)
            {
                Some(priority) => priority,
                None => return,
            };

            if update_priority(&mut todos, id, priority)
            {
                save_todos(&todos);
                println!("Todo priority updated. \n");
                print_todos(&todos);
            } else{
                println!("Todo with id {} not found.", id);
            }
        }

        _ => 
        {
            println!("Unknown command");
            print_help();
        }
    }
}
