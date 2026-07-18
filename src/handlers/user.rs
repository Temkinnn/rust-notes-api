use actix_web::{HttpResponse, Responder, delete, get, patch, post, web};

use crate::{
    config::{Database, Id},
    models::{
        res::ErrorResponse,
        user::{CreateUserDto, UpdateUserDto},
    },
    repositories::user::UserRepository,
    services::user::UserService,
};

#[get("/")]
async fn get_all_users(user_service: web::Data<UserService>) -> impl Responder {
    let user_service = user_service.into_inner();

    match user_service.get_all_users().await {
        Ok(users) => HttpResponse::Ok().json(users),
        Err(err) => HttpResponse::InternalServerError().json(ErrorResponse {
            error: err.to_string(),
        }),
    }
}

#[get("/todos")]
async fn get_all_users_with_todos(user_service: web::Data<UserService>) -> impl Responder {
    let user_service = user_service.into_inner();

    match user_service.get_all_users_todos().await {
        Ok(users_with_todos) => HttpResponse::Ok().json(users_with_todos),
        Err(err) => HttpResponse::InternalServerError().json(ErrorResponse {
            error: err.to_string(),
        }),
    }
}

#[get("/{id}")]
async fn get_user_by_id(
    user_service: web::Data<UserService>,
    user_id: web::Path<Id>,
) -> impl Responder {
    let user_service = user_service.into_inner();
    let user_id = user_id.into_inner();

    match user_service.get_user_by_id(user_id).await {
        Ok(user) => match user {
            Some(user) => HttpResponse::Ok().json(user),
            None => HttpResponse::NotFound().json(ErrorResponse {
                error: String::from("Todo not found"),
            }),
        },
        Err(err) => HttpResponse::InternalServerError().json(ErrorResponse {
            error: err.to_string(),
        }),
    }
}

#[get("/{user_id}/todos")]
async fn get_user_todos_by_id(
    user_service: web::Data<UserService>,
    user_id: web::Path<Id>,
) -> impl Responder {
    let user_service = user_service.into_inner();
    let user_id = user_id.into_inner();

    match user_service.get_user_todos_by_id(user_id).await {
        Ok(user_with_todos) => match user_with_todos {
            Some(user_with_todos) => HttpResponse::Ok().json(user_with_todos),
            None => HttpResponse::NotFound().json(ErrorResponse {
                error: String::from("Todo not found"),
            }),
        },
        Err(err) => HttpResponse::InternalServerError().json(ErrorResponse {
            error: err.to_string(),
        }),
    }
}

#[get("/{user_id}/todos/{todo_id}")]
async fn get_user_todo_by_id(
    user_service: web::Data<UserService>,
    path: web::Path<(Id, Id)>,
) -> impl Responder {
    let user_service = user_service.into_inner();
    let (user_id, todo_id) = path.into_inner();

    match user_service.get_user_todo_by_id(user_id, todo_id).await {
        Ok(todo) => match todo {
            Some(todo) => HttpResponse::Ok().json(todo),
            None => HttpResponse::NotFound().json(ErrorResponse {
                error: String::from("Todo not found"),
            }),
        },
        Err(err) => HttpResponse::InternalServerError().json(ErrorResponse {
            error: err.to_string(),
        }),
    }
}

#[post("/")]
async fn create_user(
    user_service: web::Data<UserService>,
    data: web::Json<CreateUserDto>,
) -> impl Responder {
    let user_service = user_service.into_inner();
    let data = data.into_inner();

    match user_service.create_user(data).await {
        Ok(user) => HttpResponse::Created().json(user),
        Err(err) => HttpResponse::InternalServerError().json(ErrorResponse {
            error: err.to_string(),
        }),
    }
}

#[patch("/{id}")]
async fn patch_user_by_id(
    id: web::Path<Id>,
    user_service: web::Data<UserService>,
    data: web::Json<UpdateUserDto>,
) -> impl Responder {
    let user_service = user_service.into_inner();
    let id = id.into_inner();
    let data = data.into_inner();

    match user_service.update_user_by_id(id, data).await {
        Ok(user) => match user {
            Some(user) => HttpResponse::Ok().json(user),
            None => HttpResponse::NotFound().json(ErrorResponse {
                error: String::from("Todo not found"),
            }),
        },
        Err(err) => HttpResponse::InternalServerError().json(ErrorResponse {
            error: err.to_string(),
        }),
    }
}

#[delete("/{id}")]
async fn delete_user_by_id(
    id: web::Path<Id>,
    user_service: web::Data<UserService>,
) -> impl Responder {
    let user_service = user_service.into_inner();
    let id = id.into_inner();

    match user_service.delete_user_by_id(id).await {
        Ok(user) => match user {
            Some(user) => HttpResponse::Ok().json(user),
            None => HttpResponse::NotFound().json(ErrorResponse {
                error: String::from("Todo not found"),
            }),
        },

        Err(err) => HttpResponse::InternalServerError().json(ErrorResponse {
            error: err.to_string(),
        }),
    }
}

pub fn user_router(cfg: &mut web::ServiceConfig, pool: Database) {
    let user_repo = UserRepository::new(pool);
    let user_service = UserService::new(user_repo);

    cfg.app_data(web::Data::new(user_service)).service(
        web::scope("/users")
            .service(get_all_users)
            .service(get_all_users_with_todos)
            .service(get_user_todo_by_id)
            .service(get_user_todos_by_id)
            .service(get_user_by_id)
            .service(create_user)
            .service(patch_user_by_id)
            .service(delete_user_by_id),
    );
}
