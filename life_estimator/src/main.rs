mod models;
mod routes;
mod services;

use actix_cors::Cors;
use actix_web::{web, App, HttpServer};
use dotenvy::dotenv;
use sqlx::postgres::PgPoolOptions;
use std::env;

pub struct AppState {
    db: sqlx::PgPool,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    env_logger::init();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create pool");

    println!("Server running at http://127.0.0.1:8080");

    HttpServer::new(move || {
        let cors = Cors::permissive(); // Para desenvolvimento. Em prod, restrinja as origens.

        App::new()
            .wrap(cors)
            .app_data(web::Data::new(AppState { db: pool.clone() }))
            .service(actix_files::Files::new("/static", "./static").show_files_listing())
            .configure(routes::auth::init)
            .configure(routes::health::init)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
