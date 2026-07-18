use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

use crate::{config::Id, models::todo::Todo};

#[derive(FromRow, Serialize)]
pub struct User {
    pub id: Id,
    pub username: String,
}

#[derive(FromRow, Serialize)]
pub struct UserTodos {
    pub id: Id,
    pub username: String,
    pub todos: sqlx::types::Json<Vec<Todo>>,
}

#[derive(Deserialize)]
pub struct CreateUserDto {
    pub username: String,
}

#[derive(Deserialize)]
pub struct UpdateUserDto {
    pub username: String,
}
