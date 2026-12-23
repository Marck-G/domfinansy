use serde::Serialize;
use utoipa::ToSchema;

use crate::entities::Home;

#[derive(Serialize, ToSchema)]
pub struct HomeListResponse {
    #[schema(example = 32)]
    pub count: i64,
    #[schema(example = 12)]
    pub pages: i64,
    #[schema(example = 2)]
    pub current: i64,
    pub homes: Vec<Home>,
}
