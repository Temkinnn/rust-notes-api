use std::env;

use actix_web::{App, HttpServer, web};
use sqlx::PgPool;

use crate::handlers::todo::todo_router;

mod config;
mod handlers;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let pool = DatabasePool::init().await;

    let server = HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(config::AppData { pool: pool.clone() }))
            .service(web::scope("/api").configure(todo_router))
    })
    .bind(("127.0.0.1", 8080))?;

    println!("Server is running on http://localhost:8080...");

    server.run().await
}
