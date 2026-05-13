use chrono::Local;
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io,
    path::Path,
};

const DB_FILE: &str = "tasks.json";

#[derive(Parser)]
#[command(name = "rush")]
#[command(version = "1.0")]
#[command(about = "A simple Rust CLI task manager")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Add {
        title: String,
    },
    List,
    ToggleDone {
        id: u32,
    },
    Delete {
        id: u32,
    },
    Clear,
}

#[derive(Debug, Serialize, Deserialize)]
struct Task {
    id: u32,
    title: String,
    done: bool,
    created_at: String,
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Add { title } => add_task(title),
        Commands::List => list_tasks(),
        Commands::ToggleDone { id } => toggle_done(id),
        Commands::Delete { id } => delete_task(id),
        Commands::Clear => clear_tasks(),
    };

    if let Err(error) = result {
        eprintln!("Error: {}", error);
    }
}

fn load_tasks() -> io::Result<Vec<Task>> {
    if !Path::new(DB_FILE).exists() {
        return Ok(Vec::new());
    }

    let data = fs::read_to_string(DB_FILE)?;

    if data.trim().is_empty() {
        return Ok(Vec::new());
    }

    let tasks: Vec<Task> = serde_json::from_str(&data).unwrap_or_else(|_| Vec::new());

    Ok(tasks)
}

fn save_tasks(tasks: &[Task]) -> io::Result<()> {
    let data = serde_json::to_string_pretty(tasks)?;
    fs::write(DB_FILE, data)?;
    Ok(())
}

fn add_task(title: String) -> io::Result<()> {
    let mut tasks = load_tasks()?;

    let next_id = tasks.iter().map(|task| task.id).max().unwrap_or(0) + 1;

    let task = Task {
        id: next_id,
        title,
        done: false,
        created_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
    };

    tasks.push(task);
    save_tasks(&tasks)?;

    println!("Task added successfully.");
    Ok(())
}

fn list_tasks() -> io::Result<()> {
    let tasks = load_tasks()?;

    if tasks.is_empty() {
        println!("No tasks found.");
        return Ok(());
    }

    println!("Your tasks:\n");

    for task in tasks {
        let status = if task.done { "✅" } else { "⏳" };

        println!(
            "{} [{}] {} — {}",
            status, task.id, task.title, task.created_at
        );
    }

    Ok(())
}

fn toggle_done(id: u32) -> io::Result<()> {
    let mut tasks = load_tasks()?;

    match tasks.iter_mut().find(|task| task.id == id) {
        Some(task) => {
            if task.done {
                task.done = false;
                save_tasks(&tasks)?;
                println!("Task {} marked as not done.", id);
                return Ok(());
            }
            task.done = true;
            save_tasks(&tasks)?;
            println!("Task {} marked as done.", id);
        }
        None => {
            println!("Task with id {} not found.", id);
        }
    }

    Ok(())
}

fn delete_task(id: u32) -> io::Result<()> {
    let mut tasks = load_tasks()?;
    let original_len = tasks.len();

    tasks.retain(|task| task.id != id);

    if tasks.len() == original_len {
        println!("Task with id {} not found.", id);
    } else {
        save_tasks(&tasks)?;
        println!("Task {} deleted.", id);
    }

    Ok(())
}

fn clear_tasks() -> io::Result<()> {
    save_tasks(&[])?;
    println!("All tasks cleared.");
    Ok(())
}