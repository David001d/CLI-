use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::Path;

const FILE_PATH: &str = "tasks.json";

#[derive(Serialize, Deserialize, Debug)]
struct Task {
    id: usize,
    title: String,
    done: bool,
}

fn load_tasks() -> Vec<Task> {
    if !Path::new(FILE_PATH).exists() {
        return Vec::new();
    }

    let data = fs::read_to_string(FILE_PATH).unwrap_or_else(|_| "[]".to_string());
    serde_json::from_str(&data).unwrap_or_else(|_| Vec::new())
}

fn save_tasks(tasks: &Vec<Task>) {
    let data = serde_json::to_string_pretty(tasks).expect("Failed to serialize tasks");
    fs::write(FILE_PATH, data).expect("Failed to save tasks");
}

fn add_task(title: String) {
    let mut tasks = load_tasks();
    let id = tasks.len() + 1;

    tasks.push(Task {
        id,
        title,
        done: false,
    });

    save_tasks(&tasks);
    println!("Task added.");
}

fn list_tasks() {
    let tasks = load_tasks();

    if tasks.is_empty() {
        println!("No tasks found.");
        return;
    }

    for task in tasks {
        let status = if task.done { "[x]" } else { "[ ]" };
        println!("{} {} - {}", status, task.id, task.title);
    }
}

fn mark_done(id: usize) {
    let mut tasks = load_tasks();

    for task in &mut tasks {
        if task.id == id {
            task.done = true;
            save_tasks(&tasks);
            println!("Task marked as done.");
            return;
        }
    }

    println!("Task not found.");
}

fn delete_task(id: usize) {
    let mut tasks = load_tasks();
    let original_len = tasks.len();

    tasks.retain(|task| task.id != id);

    if tasks.len() == original_len {
        println!("Task not found.");
    } else {
        save_tasks(&tasks);
        println!("Task deleted.");
    }
}

fn print_help() {
    println!("Usage:");
    println!("  cargo run -- add \"Task title\"");
    println!("  cargo run -- list");
    println!("  cargo run -- done <id>");
    println!("  cargo run -- delete <id>");
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_help();
        return;
    }

    match args[1].as_str() {
        "add" => {
            if args.len() < 3 {
                println!("Please provide a task title.");
            } else {
                add_task(args[2..].join(" "));
            }
        }
        "list" => list_tasks(),
        "done" => {
            if args.len() < 3 {
                println!("Please provide a task ID.");
            } else if let Ok(id) = args[2].parse::<usize>() {
                mark_done(id);
            } else {
                println!("Invalid task ID.");
            }
        }
        "delete" => {
            if args.len() < 3 {
                println!("Please provide a task ID.");
            } else if let Ok(id) = args[2].parse::<usize>() {
                delete_task(id);
            } else {
                println!("Invalid task ID.");
            }
        }
        _ => print_help(),
    }
}
