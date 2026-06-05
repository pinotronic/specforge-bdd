use anyhow::Result;
use std::path::Path;

pub fn open_in_memory() -> Result<rusqlite::Connection> {
    let conn = rusqlite::Connection::open_in_memory()?;
    configure(&conn)?;
    Ok(conn)
}

pub fn open_at_path(path: &Path) -> Result<rusqlite::Connection> {
    let conn = rusqlite::Connection::open(path)?;
    configure(&conn)?;
    Ok(conn)
}

fn configure(conn: &rusqlite::Connection) -> Result<()> {
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    // WAL requires a real file; the pragma is silently ignored for :memory: databases
    conn.execute_batch("PRAGMA journal_mode = WAL;")?;
    Ok(())
}
