#[path = "crawler/spider.rs"]
mod spider;
use rusqlite::ffi::Error;
use tokio;

#[tokio::main]

async fn main() -> Result<(), Box<dyn std::error::Error>> {
    spider::spider().await;
    Ok(())
}
