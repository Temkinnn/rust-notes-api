use crate::{
    config::{Database, Id},
    models::{todo::Todo, user::{CreateUserDto, UpdateUserDto, User, UserTodos}},
};

pub struct UserRepository {
    pub pool: Database,
}

impl UserRepository {
    pub fn new(pool: Database) -> Self {
        Self { pool }
    }

    pub async fn get_all_users(&self) -> Result<Vec<User>, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "
            SELECT id, username from users;
            ",
        )
        .fetch_all(&self.pool)
        .await
    }

    pub async fn get_all_users_with_todos(&self) -> Result<Vec<UserTodos>, sqlx::Error> {
        sqlx::query_as::<_, UserTodos>(
            "
            SELECT
                users.id,
                users.username,
                COALESCE (
                    json_agg(
                        json_build_object('id', todos.id, 'title', todos.title, 'description', todos.description)
                    ) FILTER (
                        WHERE
                            todos.id IS NOT NULL
                    ),
                    '[]'::json
                ) as todos
            from
                Users
                Left join todos on users.id = todos.user_id
            GROUP by users.username, users.id
            ",
        )
        .fetch_all(&self.pool)
        .await
    }

    pub async fn get_user_by_id(&self, id: Id) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "
            SELECT id, username from users Where id = $1;
            ",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
    }

    pub async fn get_user_todos_by_id(&self, id: Id) -> Result<Option<UserTodos>, sqlx::Error> {
        sqlx::query_as::<_, UserTodos>(
            "
            SELECT
                users.id,
                users.username,
                COALESCE (
                    json_agg(
                        json_build_object('id', todos.id, 'title', todos.title, 'description', todos.description)
                    ) FILTER (
                        WHERE
                            todos.id IS NOT NULL
                    ),
                    '[]'::json
                ) as todos
            from
                Users
                Left join todos on users.id = todos.user_id
            Where users.id = $1
            GROUP by users.username, users.id
            ",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
    }
    
    pub async fn get_user_todo_by_id(&self, user_id: Id, todo_id: Id) -> Result<Option<Todo>, sqlx::Error> {
        sqlx::query_as::<_, Todo>(
            "
            SELECT
            todos.id, todos.title, todos.description
            from
                Users
                Left join todos on users.id = todos.user_id
            Where users.id = $1 AND todos.id = $2
            ",
        )
        .bind(user_id)
        .bind(todo_id)
        .fetch_optional(&self.pool)
        .await
    }

    pub async fn create_user(&self, data: CreateUserDto) -> Result<User, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "
            INSERT INTO users
            (username) VALUES ($1)
            RETURNING id, username
            ",
        )
        .bind(data.username)
        .fetch_one(&self.pool)
        .await
    }

    pub async fn update_user(
        &self,
        id: Id,
        data: UpdateUserDto,
    ) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "
            Update users
            Set
                username = COALESCE($1, username)
            Where id = $2
            ",
        )
        .bind(data.username)
        .bind(id)
        .fetch_optional(&self.pool)
        .await
    }

    pub async fn delete_user_by_id(&self, id: Id) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "
            Delete from users where id = $1
            ",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
    }
}
