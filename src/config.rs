use sqlx::{Pool, Postgres};

pub struct AppData {
    pub pool: Pool<Postgres>,
}
