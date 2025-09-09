use actix_web::{web, HttpResponse, HttpRequest, cookie::Cookie};
use serde::Deserialize;
use sea_orm::DatabaseConnection;
use crate::repos::user_repo::UserRepo;
use crate::auth::service::{hash_password, verify_password, create_jwt};
use crate::config::Config;
use crate::errors::AppError;

#[derive(Deserialize)]
pub struct RegisterPayload { pub email: String, pub password: String }

#[derive(Deserialize)]
pub struct LoginPayload { pub email: String, pub password: String }

pub async fn register(
    cfg: web::Data<Config>,
    db: web::Data<DatabaseConnection>,
    payload: web::Json<RegisterPayload>
) -> Result<HttpResponse, AppError> {
    // Check existing
    if let Some(_) = UserRepo::find_by_email(db.get_ref(), &payload.email).await? {
        return Err(AppError::BadRequest("email already registered".into()));
    }
    let hash = hash_password(&payload.password).map_err(|e| AppError::BadRequest(format!("hash error: {}", e)))?;
    let user = UserRepo::create(db.get_ref(), payload.email.clone(), hash).await?;
    Ok(HttpResponse::Created().json(serde_json::json!({
        "message": "User created successfully",
        "id": user.id,
        "email": user.email
    })))
}

pub async fn login(
    cfg: web::Data<Config>,
    db: web::Data<DatabaseConnection>,
    payload: web::Json<LoginPayload>
) -> Result<HttpResponse, AppError> {
    let user = UserRepo::find_by_email(db.get_ref(), &payload.email).await?
        .ok_or_else(|| AppError::Unauthorized)?;
    if !verify_password(&user.password_hash, &payload.password) {
        return Err(AppError::Unauthorized);
    }
    // create jwt
    let token = create_jwt(cfg.get_ref(), user.id).map_err(|_| AppError::Unauthorized)?;
    // set cookie (http-only, secure in prod)
    let cookie = Cookie::build(cfg.cookie_name.clone(), token)
        .http_only(true)
        .path("/")
        //.secure(true) // enable in production
        .finish();
    Ok(HttpResponse::Ok().cookie(cookie).json(serde_json::json!(
        {   "message": "Login successful",
            "id": user.id,
            "email": user.email
        }
    )))
}

pub async fn logout(cfg: web::Data<Config>) -> Result<HttpResponse, AppError> {
    // remove cookie by setting expiry in past
    let cookie = Cookie::build(cfg.cookie_name.clone(), "")
        .http_only(true)
        .path("/")
        .max_age(time::Duration::seconds(0))
        .finish();
    Ok(HttpResponse::Ok().cookie(cookie).json(serde_json::json!({"ok": true})))
}
