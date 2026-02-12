use rusqlite::{Connection, Result};

use crate::todo::Todo;

pub fn open_db() -> Result<Connection> {
    let conn = Connection::open("todos.db")?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS todos (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            completed INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        );",
    )?;
    Ok(conn)
}

pub fn add_todo(conn: &Connection, title: &str) -> Result<()> {
    conn.execute("INSERT INTO todos (title) VALUES (?1)", [title])?;
    println!("Added: {title}");
    Ok(())
}

pub fn list_todos(conn: &Connection) -> Result<()> {
    let mut stmt = conn.prepare("SELECT id, title, completed, created_at FROM todos")?;
    let todos = stmt.query_map([], |row| {
        Ok(Todo {
            id: row.get(0)?,
            title: row.get(1)?,
            completed: row.get::<_, i32>(2)? != 0,
            created_at: row.get(3)?,
        })
    })?;

    let mut count = 0;
    for todo in todos {
        let todo = todo?;
        let status = if todo.completed { "x" } else { " " };
        println!("[{status}] {}: {} ({})", todo.id, todo.title, todo.created_at);
        count += 1;
    }

    if count == 0 {
        println!("No todos found.");
    }

    Ok(())
}

pub fn complete_todo(conn: &Connection, id: i64) -> Result<()> {
    let updated = conn.execute("UPDATE todos SET completed = 1 WHERE id = ?1", [id])?;
    if updated == 0 {
        println!("Todo with id {id} not found.");
    } else {
        println!("Completed todo {id}.");
    }
    Ok(())
}

pub fn delete_todo(conn: &Connection, id: i64) -> Result<()> {
    let deleted = conn.execute("DELETE FROM todos WHERE id = ?1", [id])?;
    if deleted == 0 {
        println!("Todo with id {id} not found.");
    } else {
        println!("Deleted todo {id}.");
    }
    Ok(())
}
