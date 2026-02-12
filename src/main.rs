pub(crate) mod db;
pub(crate) mod todo;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "rust-todo-cli", about = "A simple todo CLI app")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Add a new todo
    Add { title: String },
    /// List all todos
    List,
    /// Mark a todo as completed
    Complete { id: i64 },
    /// Delete a todo
    Delete { id: i64 },
}

fn main() {
    let cli = Cli::parse();
    let conn = db::open_db().expect("Failed to open database");

    let result = match cli.command {
        Commands::Add { title } => db::add_todo(&conn, &title),
        Commands::List => db::list_todos(&conn),
        Commands::Complete { id } => db::complete_todo(&conn, id),
        Commands::Delete { id } => db::delete_todo(&conn, id),
    };

    if let Err(e) = result {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
