use rusqlite::Connection;

pub fn insert_data(
    db: String,
    content: String,
    table: String,
) -> Result<(), Box<dyn std::error::Error>> {
    let conn = Connection::open(db)?;
    conn.execute("INSERT INTO (?1) (url) VALUES (?2)", [content, table])?;
    Ok(())
}
