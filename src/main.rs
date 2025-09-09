mod config;
mod db;
mod errors;
mod entities;
mod repos;
mod auth;

use actix_web::{web, App, HttpServer};
use config::Config;
use db::connect;
use crate::auth::handlers::{register, login, logout};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let cfg = Config::from_env();
    println!("Config loaded successfully");
    println!("Database URL: {}", cfg.database_url);
    
    println!("Attempting to connect to database...");
    let db_conn: sea_orm::DatabaseConnection = connect(&cfg).await;
    println!("Database connection established successfully");

    let cfg_data = web::Data::new(cfg.clone());
    let db_data = web::Data::new(db_conn);

    println!("Starting server on http://127.0.0.1:3006");
    HttpServer::new(move || {
        App::new()
            .app_data(cfg_data.clone())
            .app_data(db_data.clone())
            .route("/auth/register", web::post().to(register))
            .route("/auth/login", web::post().to(login))
            .route("/auth/logout", web::post().to(logout))
    })
    .bind(("127.0.0.1", 3006))?
    .run()
    .await
}