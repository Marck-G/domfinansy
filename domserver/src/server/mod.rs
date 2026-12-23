mod app_state;
mod routes;
pub use app_state::AppState;
use domain::ports::outputs::home::HomeListResponse;
pub use routes::home;
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(paths(home::list::list), components(schemas(HomeListResponse)))]
pub struct ApiDoc {}
