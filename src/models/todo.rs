use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

use crate::config::Id;

#[derive(FromRow, Serialize, Deserialize)]
pub struct Todo {
    id: Id,
    title: String,
    description: Option<String>,
}

#[derive(Deserialize)]
pub struct CreateTodoDto {
    pub title: String,
    pub description: Option<String>,
    pub user_id: Id,
}

#[derive(Deserialize)]
pub struct UpdateTodoDto {
    pub title: Option<String>,
    pub description: Option<String>,
}
