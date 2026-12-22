pub mod home;

pub use home::HomeRepository;

use sqlx::postgres::PgRow;
use uuid::Uuid;

pub trait Repository<T> {
    fn build_entity(&self, row: PgRow) -> T;
    async fn find_by_id(&mut self, id: Uuid) -> T;
    async fn list(&mut self, page: usize, limit: usize) -> Vec<T>;

    async fn count(&mut self) -> i32;

    async fn delete(&mut self, id: Uuid);
    async fn clear(&mut self) -> Result<bool, ()>;

    async fn deleted_count(&mut self) -> i32;
}
