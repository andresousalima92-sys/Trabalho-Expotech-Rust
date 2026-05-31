use crate::models::health::{CreateHealthRecordRequest, HealthRecord, HealthRecordResponse};
use crate::services::auth_service::extract_user_id_from_header;
use crate::services::health_service::{calculate_bmi, calculate_life_expectancy, get_health_recommendations, analyze_health_trend};
use crate::AppState;
use actix_web::{get, post, web, HttpRequest, HttpResponse, Responder};

#[post("/records")]
async fn create_record(
    req: HttpRequest,
    data: web::Data<AppState>,
    body: web::Json<CreateHealthRecordRequest>,
) -> impl Responder {
    let user_id = match extract_user_id_from_header(req.headers().get("Authorization")) {
        Some(id) => id,
        None => return HttpResponse::Unauthorized().json(serde_json::json!({"error": "Unauthorized"})),
    };

    let bmi = calculate_bmi(body.weight, body.height);
    let years_smoking = body.years_smoking.unwrap_or(0);
    let life_expectancy = calculate_life_expectancy(body.age, bmi, body.smoker, years_smoking, body.exercises);

    let record = sqlx::query_as!(
        HealthRecord,
        r#"
        INSERT INTO health_records 
        (user_id, age, weight, height, bmi, smoker, years_smoking, exercises, estimated_life_expectancy) 
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) 
        RETURNING id, user_id, age, weight, height, bmi, smoker, years_smoking, exercises, estimated_life_expectancy, created_at
        "#,
        user_id,
        body.age,
        body.weight,
        body.height,
        bmi,
        body.smoker,
        years_smoking,
        body.exercises,
        life_expectancy
    )
    .fetch_one(&data.db)
    .await;

    match record {
        Ok(record) => {
            let recommendations = get_health_recommendations(bmi, body.smoker, body.exercises);
            HttpResponse::Created().json(HealthRecordResponse {
                record,
                recommendations,
                trends: None, // Trends are calculated when fetching all records
            })
        },
        Err(e) => {
            log::error!("DB error: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({"error": "Database error"}))
        }
    }
}

#[get("/records")]
async fn get_records(
    req: HttpRequest,
    data: web::Data<AppState>,
) -> impl Responder {
    let user_id = match extract_user_id_from_header(req.headers().get("Authorization")) {
        Some(id) => id,
        None => return HttpResponse::Unauthorized().json(serde_json::json!({"error": "Unauthorized"})),
    };

    let records = sqlx::query_as!(
        HealthRecord,
        "SELECT * FROM health_records WHERE user_id = $1 ORDER BY created_at ASC",
        user_id
    )
    .fetch_all(&data.db)
    .await;

    match records {
        Ok(records_list) => {
            let mut responses: Vec<HealthRecordResponse> = Vec::new();
            for i in 0..records_list.len() {
                let record = &records_list[i];
                let recommendations = get_health_recommendations(record.bmi, record.smoker, record.exercises);
                
                let trends = if i > 0 {
                    let previous_record = &records_list[i-1];
                    Some(analyze_health_trend(record, previous_record))
                } else {
                    None
                };

                responses.push(HealthRecordResponse {
                    record: record.clone(), // Clone para evitar problemas de ownership
                    recommendations,
                    trends,
                });
            }
            HttpResponse::Ok().json(responses)
        },
        Err(e) => {
            log::error!("DB error: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({"error": "Database error"}))
        }
    }
}

pub fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/health")
            .service(create_record)
            .service(get_records)
    );
}
