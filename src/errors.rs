use thiserror::Error;
use actix_web::{HttpResponse, ResponseError};
use serde::Serialize;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error")]
    DbError(#[from] sea_orm::DbErr),
    #[error("Unauthorized")]
    Unauthorized,
    #[error("Bad request: {0}")]
    BadRequest(String),
}

#[derive(Serialize)]
struct ErrJson { message: String }

impl ResponseError for AppError {
    fn error_response(&self) -> HttpResponse {
        let body = ErrJson { message: self.to_string() };
        match self {
            AppError::Unauthorized => HttpResponse::Unauthorized().json(body),
            AppError::BadRequest(_) => HttpResponse::BadRequest().json(body),
            _ => HttpResponse::InternalServerError().json(body),
        }
    }
}
