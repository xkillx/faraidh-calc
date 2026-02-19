mod db;
mod models;
mod repository;
mod error;

use db::Database;
use error::Result;

#[tokio::main]
async fn main() -> Result<()> {
    println!("FaraidhCalc API - Starting...");

    // Initialize database connection
    let db = Database::from_env().await?;

    // Health check
    db.health_check().await?;
    println!("Database connection successful!");

    Ok(())
}
