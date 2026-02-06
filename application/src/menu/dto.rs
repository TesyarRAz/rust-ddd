use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateMenuDto {
    pub name: String,
    pub description: Option<String>,
    pub price: i64,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UpdateMenuDto {
    pub name: String,
    pub description: Option<String>,
    pub price: i64,
}

#[derive(Debug, Serialize)]
pub struct MenuResponseDto {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub price: i64,
}
