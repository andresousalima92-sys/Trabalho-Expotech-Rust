use crate::models::auth::{AuthResponse, LoginRequest, RegisterRequest};
use crate::models::user::{User, UserUpdateDto};
use crate::services::auth_service::{generate_jwt, extract_claims_from_header};
use crate::AppState;
use actix_web::{web, HttpResponse, Responder, HttpRequest};
use bcrypt::{hash, verify, DEFAULT_COST};
use uuid::Uuid;

pub fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/auth")
            .route("/register", web::post().to(register))
            .route("/login", web::post().to(login))
            .route("/users", web::get().to(list_users))
            .route("/users/{id}", web::put().to(update_user))
            .route("/users/{id}", web::delete().to(delete_user))
    );
}

async fn register(data: web::Data<AppState>, req: web::Json<RegisterRequest>) -> impl Responder {
    let user_exists = sqlx::query("SELECT id FROM users WHERE email = $1")
        .bind(&req.email)
        .fetch_optional(&data.db)
        .await;

    if let Ok(Some(_)) = user_exists {
        return HttpResponse::BadRequest().json(serde_json::json!({"error": "Email already registered"}));
    }

    let password_hash = hash(&req.password, DEFAULT_COST).unwrap();
    let role = req.role.clone().unwrap_or_else(|| "client".to_string());

    let result = sqlx::query_as::<_, User>(
        "INSERT INTO users (name, email, password_hash, role) VALUES ($1, $2, $3, $4) RETURNING id, name, email, password_hash, role, created_at"
    )
    .bind(&req.name)
    .bind(&req.email)
    .bind(&password_hash)
    .bind(&role)
    .fetch_one(&data.db)
    .await;

    match result {
        Ok(user) => {
            let token = generate_jwt(user.id, &user.role);
            HttpResponse::Ok().json(AuthResponse {
                token,
                user_id: user.id,
                name: user.name,
                role: user.role,
            })
        }
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({"error": e.to_string()})),
    }
}

async fn login(data: web::Data<AppState>, req: web::Json<LoginRequest>) -> impl Responder {
    let result = sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = $1")
        .bind(&req.email)
        .fetch_optional(&data.db)
        .await;

    match result {
        Ok(Some(user)) => {
            let is_valid = verify(&req.password, &user.password_hash).unwrap_or(false);
            if is_valid {
                let token = generate_jwt(user.id, &user.role);
                HttpResponse::Ok().json(AuthResponse {
                    token,
                    user_id: user.id,
                    name: user.name,
                    role: user.role,
                })
            } else {
                HttpResponse::Unauthorized().json(serde_json::json!({"error": "Invalid password"}))
            }
        }
        Ok(None) => HttpResponse::Unauthorized().json(serde_json::json!({"error": "User not found"})),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({"error": e.to_string()})),
    }
}

async fn list_users(data: web::Data<AppState>, req: HttpRequest) -> impl Responder {
    let claims = match extract_claims_from_header(req.headers().get("Authorization")) {
        Some(c) => c,
        None => return HttpResponse::Unauthorized().finish(),
    };

    if claims.role != "admin" {
        return HttpResponse::Forbidden().json(serde_json::json!({"error": "Only admins can list users"}));
    }

    let users = sqlx::query_as::<_, User>("SELECT * FROM users ORDER BY created_at DESC")
        .fetch_all(&data.db)
        .await;

    match users {
        Ok(users) => HttpResponse::Ok().json(users),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({"error": e.to_string()})),
    }
}

async fn update_user(
    data: web::Data<AppState>,
    path: web::Path<Uuid>,
    req: web::Json<UserUpdateDto>,
    http_req: HttpRequest,
) -> impl Responder {
    let claims = match extract_claims_from_header(http_req.headers().get("Authorization")) {
        Some(c) => c,
        None => return HttpResponse::Unauthorized().finish(),
    };

    let target_id = path.into_inner();
    let is_admin = claims.role == "admin";
    let is_self = claims.sub == target_id.to_string();

    if !is_admin && !is_self {
        return HttpResponse::Forbidden().json(serde_json::json!({"error": "Not authorized to update this user"}));
    }

    let mut query = String::from("UPDATE users SET ");
    let mut params = Vec::new();
    let mut count = 1;

    if let Some(name) = &req.name {
        query.push_str(&format!("name = ${}, ", count));
        params.push(name.clone());
        count += 1;
    }

    if let Some(email) = &req.email {
        query.push_str(&format!("email = ${}, ", count));
        params.push(email.clone());
        count += 1;
    }

    if let Some(role) = &req.role {
        if is_admin {
            query.push_str(&format!("role = ${}, ", count));
            params.push(role.clone());
            count += 1;
        }
    }

    if params.is_empty() {
        return HttpResponse::BadRequest().json(serde_json::json!({"error": "No fields to update"}));
    }

    query.truncate(query.len() - 2); // Remove last comma and space
    query.push_str(&format!(" WHERE id = ${} RETURNING *", count));

    let mut final_query = sqlx::query_as::<_, User>(&query);
    for param in params {
        final_query = final_query.bind(param);
    }
    final_query = final_query.bind(target_id);

    match final_query.fetch_one(&data.db).await {
        Ok(user) => HttpResponse::Ok().json(user),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({"error": e.to_string()})),
    }
}

async fn delete_user(
    data: web::Data<AppState>,
    path: web::Path<Uuid>,
    http_req: HttpRequest,
) -> impl Responder {
    let claims = match extract_claims_from_header(http_req.headers().get("Authorization")) {
        Some(c) => c,
        None => return HttpResponse::Unauthorized().finish(),
    };

    let target_id = path.into_inner();
    let is_admin = claims.role == "admin";
    let is_self = claims.sub == target_id.to_string();

    if !is_admin && !is_self {
        return HttpResponse::Forbidden().json(serde_json::json!({"error": "Not authorized to delete this user"}));
    }

    let result = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(target_id)
        .execute(&data.db)
        .await;

    match result {
        Ok(_) => HttpResponse::Ok().json(serde_json::json!({"message": "User deleted successfully"})),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({"error": e.to_string()})),
    }
}
