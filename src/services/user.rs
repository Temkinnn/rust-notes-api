use crate::{
    config::Id, models::{todo::Todo, user::{CreateUserDto, UpdateUserDto, User, UserTodos}}, repositories::user::UserRepository
};

pub struct UserService(UserRepository);

impl UserService {
    pub fn new(repo: UserRepository) -> Self {
        Self(repo)
    }

    pub async fn get_all_users(&self) -> Result<Vec<User>, sqlx::Error> {
        self.0.get_all_users().await
    }

    pub async fn get_all_users_todos(&self) -> Result<Vec<UserTodos>, sqlx::Error> {
        self.0.get_all_users_with_todos().await
    }

    pub async fn get_user_by_id(&self, id: Id) -> Result<Option<User>, sqlx::Error> {
        self.0.get_user_by_id(id).await
    }

    pub async fn get_user_todos_by_id(&self, id: Id) -> Result<Option<UserTodos>, sqlx::Error> {
        self.0.get_user_todos_by_id(id).await
    }
    
    pub async fn get_user_todo_by_id(&self, user_id: Id, todo_id: Id) -> Result<Option<Todo>, sqlx::Error> {
        self.0.get_user_todo_by_id(user_id, todo_id).await
    }
    
    pub async fn create_user(&self, data: CreateUserDto) -> Result<User, sqlx::Error> {
        self.0.create_user(data).await
    }

    pub async fn update_user_by_id(
        &self,
        id: Id,
        data: UpdateUserDto,
    ) -> Result<Option<User>, sqlx::Error> {
        self.0.update_user(id, data).await
    }

    pub async fn delete_user_by_id(&self, id: Id) -> Result<Option<User>, sqlx::Error> {
        self.0.delete_user_by_id(id).await
    }
}
