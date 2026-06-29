use rusqlite::{params, Connection};
use serde::Deserialize;
use std::sync::{Arc, Mutex};
use tokio::io::AsyncBufReadExt;
use tokio::net::UnixListener;

// 1. Define the data structure matching the Zsh payload
#[derive(Deserialize, Debug)]
struct CommandContext {
    command: String,
    cwd: String,
    timestamp: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let socket_path = "/tmp/ghostd.sock";
    let db_path = "ghost_memory.db";

    // 2. Initialize SQLite Database
    let conn = Connection::open(db_path)?;
    conn.execute(
        "CREATE TABLE IF NOT EXISTS memory_graph (
            id INTEGER PRIMARY KEY,
            command TEXT NOT NULL,
            cwd TEXT NOT NULL,
            timestamp TEXT NOT NULL
        )",
        [],
    )?;
    
    // Wrap connection in Arc/Mutex so multiple async tasks can share it safely
    let db = Arc::new(Mutex::new(conn));
    println!("👻 Ghost Daemon started. Database: {}", db_path);

    // 3. Clean up old socket if it crashed previously
    let _ = std::fs::remove_file(socket_path);

    // 4. Start the Unix Domain Socket listener
    let listener = UnixListener::bind(socket_path)?;
    println!("🎧 Listening on {}", socket_path);

    loop {
        // Accept incoming connections from the terminal
        let (stream, _) = listener.accept().await?;
        let db_clone = Arc::clone(&db);

        // Spawn a background task to handle the connection instantly
        tokio::spawn(async move {
            let mut reader = tokio::io::BufReader::new(stream);
            let mut line = String::new();

            // Read the JSON payload sent by the Zsh hook
            if let Ok(bytes_read) = reader.read_line(&mut line).await {
                if bytes_read > 0 {
                    if let Ok(payload) = serde_json::from_str::<CommandContext>(&line) {
                        println!("📥 Received intent: {}", payload.command);
                        
                        // Insert into SQLite
                        let conn = db_clone.lock().unwrap();
                        let result = conn.execute(
                            "INSERT INTO memory_graph (command, cwd, timestamp) VALUES (?1, ?2, ?3)",
                            params![payload.command, payload.cwd, payload.timestamp],
                        );
                        
                        if let Err(e) = result {
                            eprintln!("❌ Database error: {}", e);
                        }
                    }
                }
            }
        });
    }
}