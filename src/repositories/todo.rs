use sqlx::QueryBuilder;

use crate::{
    config::{Database, Id},
    models::todo::{CreateTodoDto, Todo, UpdateTodoDto},
};

pub struct TodoRepository {
    pub pool: Database,
}

impl TodoRepository {
    pub fn new(pool: Database) -> Self {
        Self { pool }
    }

    pub async fn get_all_todos(&self) -> Result<Vec<Todo>, sqlx::Error> {
        sqlx::query_as::<_, Todo>(
            "
            SELECT id, title, description FROM todos;
            ",
        )
        .fetch_all(&self.pool)
        .await
    }

    pub async fn get_todo_by_id(&self, id: Id) -> Result<Option<Todo>, sqlx::Error> {
        sqlx::query_as::<_, Todo>(
            "
            SELECT id, title, description FROM todos WHERE id = $1;
            ",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
    }

    pub async fn create_todo(&self, data: CreateTodoDto) -> Result<Todo, sqlx::Error> {
        sqlx::query_as::<_, Todo>(
            "
            INSERT INTO todos
            (title, description, user_id) VALUES ($1, $2, $3)
            RETURNING id, title, description
            ",
        )
        .bind(data.title)
        .bind(data.description)
        .bind(data.user_id)
        .fetch_one(&self.pool)
        .await
    }

    pub async fn update_todo(
        &self,
        id: Id,
        data: UpdateTodoDto,
    ) -> Result<Option<Todo>, sqlx::Error> {
        if data.title.is_none() && data.description.is_none() {
            return Ok(None);
        }

        let mut qb = QueryBuilder::new("UPDATE todos SET ");
        let mut separated = qb.separated(", ");

        if let Some(title) = data.title {
            separated.push("title = ");
            separated.push_bind(title);
        }

        if let Some(description) = data.description {
            separated.push("description = ");
            separated.push_bind(description);
        }

        qb.push(" WHERE id = ");
        qb.push_bind(id);
        qb.push(" RETURNING id, title, description");

        // 4. Выполняем собранный запрос
        qb.build_query_as::<Todo>().fetch_optional(&self.pool).await
    }

    pub async fn delete_todo_by_id(&self, id: Id) -> Result<Option<Todo>, sqlx::Error> {
        sqlx::query_as::<_, Todo>(
            "
            Delete from todos where id = $1
            ",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
    }
}
