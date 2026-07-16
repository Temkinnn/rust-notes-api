use serde::Serialize;
use sqlx::prelude::FromRow;

#[derive(FromRow, Serialize)]
pub struct Todo {
    id: i32,
    title: String,
    description: Option<String>,
}
