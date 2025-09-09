use sea_orm::{Database, DatabaseConnection, ConnectionTrait};
use crate::config::Config;

pub async fn connect(cfg: &Config) -> DatabaseConnection {
    println!("Connecting to database with URL: {}", cfg.database_url);
    
    let db = Database::connect(&cfg.database_url)
        .await
        .expect("failed to connect database");
    
    // Test the connection with a simple query
    match db.execute_unprepared("SELECT 1").await {
        Ok(_) => println!("Database connection test successful"),
        Err(e) => println!("Database connection test failed: {:?}", e),
    }
    
    db
}