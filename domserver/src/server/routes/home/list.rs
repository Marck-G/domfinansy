use std::sync::Arc;

use axum::{Json, extract::State, http::HeaderMap};
use domain::ports::outputs::home::HomeListResponse;

use crate::{
    database::data_acces::{HomeRepository, Repository},
    server::AppState,
};

#[utoipa::path(get, path="/api/v1/home", params(
    ("X-page" = Option<i32>, Header, description = "The page to retrive"),
    ("X-limit" = Option<i32>, Header, description = "The limit of items to retrive, default is 50 items")
), responses(
        (status = 200, description = "Return the list with homes and pagination options", body = HomeListResponse),
        (status = 401, description = "Wrong Api key or empty key")
    )
)]
pub async fn list(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Json<HomeListResponse> {
    // check headers:
    // page, limit
    let page: usize = if headers.contains_key("X-page") {
        headers
            .get("X-page")
            .unwrap()
            .to_str()
            .unwrap()
            .parse::<usize>()
            .unwrap_or(1)
    } else {
        1
    };
    let limit: usize = if headers.contains_key("X-limit") {
        headers
            .get("X-limit")
            .unwrap()
            .to_str()
            .unwrap()
            .parse::<usize>()
            .unwrap_or(0)
    } else {
        50
    };
    println!("Pagination: {page} limit {limit}");
    let pool = state.pool.clone();
    let mut repository: HomeRepository = HomeRepository::new(&pool);
    let out = repository.list(page, limit).await;
    let count = repository.count().await;
    let pages = (count / limit as i64) + 1;
    let response: HomeListResponse = HomeListResponse {
        count,
        pages,
        current: page as i64,
        homes: out,
    };
    Json(response)
}
