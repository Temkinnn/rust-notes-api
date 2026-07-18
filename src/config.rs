use actix_web::{HttpResponse, error, web};
use sqlx::{Pool, Postgres};

use crate::models::res::ErrorResponse;

pub type Database = Pool<Postgres>;
pub type Id = i32;

pub fn error_config(cfg: &mut web::ServiceConfig) {
    cfg.app_data(web::JsonConfig::default().error_handler(|err, _req| {
        // Создаем понятное описание ошибки
        let detail = err.to_string();
        println!("{err}");

        // Формируем красивый JSON-ответ (например, по стандарту RFC 9457)
        error::InternalError::from_response(
            err,
            HttpResponse::BadRequest().json(ErrorResponse {
                error: String::from(detail),
            }),
        )
        .into()
    }));
}
