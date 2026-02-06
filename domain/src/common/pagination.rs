use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PaginationRequest {
    pub search_term: Option<String>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub sort_dir: Option<String>,
    pub sort_by: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaginationResponse<T> {
    pub value: Vec<T>,
    pub page: i64,
    pub total_pages: i64,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CursorRequest {
    pub search_term: Option<String>,
    pub cursor: Option<String>,
    pub limit: Option<i64>,
    pub sort_dir: Option<String>,
    pub sort_by: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CursorResponse<T> {
    pub value: Vec<T>,
    pub next_cursor: Option<String>,
}
