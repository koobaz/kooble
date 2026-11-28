use rusqlite::Connection;

pub fn insert_data(
    db: String,
    content: String,
    table: String,
) -> Result<(), Box<dyn std::error::Error>> {
    let conn = Connection::open(&db);
    match conn {
        Ok(connection) => {
            let result_of_insertion = connection.execute("INSERT INTO (?1) (?2) VALUES (?3)", [db, table, content]);
            match result_of_insertion {
                Ok(_) => {

                }
                Err(error) => {
                    println!("{}", error)
                }
            }

        }
        Err(error) => {
            println!("{}", error)
        }

    }
    Ok(())
}
