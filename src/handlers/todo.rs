use actix_web::{HttpResponse, Responder, delete, get, patch, post, web};

use crate::{
    config::{Database, Id},
    models::{
        res::ErrorResponse,
        todo::{CreateTodoDto, UpdateTodoDto},
    },
    repositories::todo::TodoRepository,
    services::todo::TodoService,
};

#[get("/")]
async fn get_all_todos(todo_service: web::Data<TodoService>) -> impl Responder {
    let todo_service = todo_service.into_inner();
    match todo_service.get_all_todos().await {
        Ok(todos) => HttpResponse::Ok().json(todos),
        Err(err) => HttpResponse::InternalServerError().json(ErrorResponse {
            error: err.to_string(),
        }),
    }
}

#[get("/{id}")]
async fn get_todo_by_id(todo_service: web::Data<TodoService>, id: web::Path<Id>) -> impl Responder {
    let todo_service = todo_service.into_inner();
    let id = id.into_inner();

    match todo_service.get_todo_by_id(id).await {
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
async fn create_todo(
    todo_service: web::Data<TodoService>,
    data: web::Json<CreateTodoDto>,
) -> impl Responder {
    let todo_service = todo_service.into_inner();
    let data = data.into_inner();

    match todo_service.create_todo(data).await {
        Ok(todo) => HttpResponse::Created().json(todo),
        Err(err) => HttpResponse::InternalServerError().json(ErrorResponse {
            error: err.to_string(),
        }),
    }
}

#[patch("/{id}")]
async fn patch_todo_by_id(
    id: web::Path<Id>,
    todo_service: web::Data<TodoService>,
    data: web::Json<UpdateTodoDto>,
) -> impl Responder {
    let todo_service = todo_service.into_inner();
    let id = id.into_inner();
    let data = data.into_inner();

    match todo_service.update_todo_by_id(id, data).await {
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

#[delete("/{id}")]
async fn delete_todo_by_id(
    id: web::Path<Id>,
    todo_service: web::Data<TodoService>,
) -> impl Responder {
    let todo_service = todo_service.into_inner();
    let id = id.into_inner();

    match todo_service.delete_todo_by_id(id).await {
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

pub fn todo_router(cfg: &mut web::ServiceConfig, pool: Database) {
    let todo_repo = TodoRepository::new(pool);
    let todo_service = TodoService::new(todo_repo);

    cfg.app_data(web::Data::new(todo_service)).service(
        web::scope("/todos")
            .service(get_all_todos)
            .service(get_todo_by_id)
            .service(create_todo)
            .service(patch_todo_by_id)
            .service(delete_todo_by_id),
    );
}
