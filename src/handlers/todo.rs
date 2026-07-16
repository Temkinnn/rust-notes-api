use actix_web::{Responder, delete, get, patch, post, web};

#[get("/")]
async fn get_all_todos() -> impl Responder {
    web::Json("kwa")
}

#[get("/{id}")]
async fn get_todo_by_id(id: web::Path<i32>) -> impl Responder {
    web::Json(id.into_inner())
}

#[post("/")]
async fn create_todo() -> impl Responder {
    web::Json("kwa")
}

#[patch("/{id}")]
async fn patch_todo_by_id(id: web::Path<i32>) -> impl Responder {
    web::Json(id.into_inner())
}

#[delete("/{id}")]
async fn delete_todo_by_id(id: web::Path<i32>) -> impl Responder {
    web::Json(id.into_inner())
}

pub fn todo_router(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/todos")
            .service(get_all_todos)
            .service(get_todo_by_id)
            .service(create_todo),
    );
}
