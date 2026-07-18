use actix_web::{App, HttpServer, web};

use crate::config::error_config;
use crate::db::DatabasePool;
use crate::handlers::todo::todo_router;
use crate::handlers::user::user_router;

mod config;
mod db;
mod handlers;
mod models;
mod repositories;
mod services;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let pool = DatabasePool::init().await;

    let server = HttpServer::new(move || {
        App::new().app_data(web::Data::new(pool.clone())).service(
            web::scope("/api")
                .configure(error_config)
                .configure(|cfg| todo_router(cfg, pool.clone()))
                .configure(|cfg| user_router(cfg, pool.clone())),
        )
    })
    .bind(("127.0.0.1", 8080))?;

    println!("Server is running on http://localhost:8080...");

    server.run().await
}
