use crate::{
    config::Id,
    models::todo::{CreateTodoDto, Todo, UpdateTodoDto},
    repositories::todo::TodoRepository,
};

pub struct TodoService(TodoRepository);

impl TodoService {
    pub fn new(repo: TodoRepository) -> Self {
        Self(repo)
    }

    pub async fn get_all_todos(&self) -> Result<Vec<Todo>, sqlx::Error> {
        self.0.get_all_todos().await
    }

    pub async fn get_todo_by_id(&self, id: Id) -> Result<Option<Todo>, sqlx::Error> {
        self.0.get_todo_by_id(id).await
    }

    pub async fn create_todo(&self, data: CreateTodoDto) -> Result<Todo, sqlx::Error> {
        self.0.create_todo(data).await
    }

    pub async fn update_todo_by_id(
        &self,
        id: Id,
        data: UpdateTodoDto,
    ) -> Result<Option<Todo>, sqlx::Error> {
        self.0.update_todo(id, data).await
    }

    pub async fn delete_todo_by_id(&self, id: Id) -> Result<Option<Todo>, sqlx::Error> {
        self.0.delete_todo_by_id(id).await
    }
}
