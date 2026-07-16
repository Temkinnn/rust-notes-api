use std::env;

use sqlx::PgPool;

use crate::config;

pub struct DatabasePool;

impl DatabasePool {
    pub async fn init() -> config::Database {
        dotenvy::dotenv().expect("Failed to load enviroment variables");
        let database_url = env::var("DATABASE_URL").expect("DATABASE_URL look up failed");

        PgPool::connect(&database_url)
            .await
            .expect("Error with connecting to database")
    }
}
