use sqlx::prelude::FromRow;

use crate::models::todo::Todo;

#[derive(FromRow)]
pub struct User {
    id: i32,
    username: String,
    todos: Vec<Todo>,
}
