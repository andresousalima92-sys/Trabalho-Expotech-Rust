use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct CreateHealthRecordRequest {
    pub age: i32,
    pub weight: f64,
    pub height: f64,
    pub smoker: bool,
    pub years_smoking: Option<i32>,
    pub exercises: bool,
}

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, Clone)]
pub struct HealthRecord {
    pub id: Uuid,
    pub user_id: Uuid,
    pub age: i32,
    pub weight: f64,
    pub height: f64,
    pub bmi: f64,
    pub smoker: bool,
    pub years_smoking: Option<i32>,
    pub exercises: bool,
    pub estimated_life_expectancy: f64,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct HealthRecordResponse {
    pub record: HealthRecord,
    pub recommendations: Vec<String>,
    pub trends: Option<Vec<String>>,
}
