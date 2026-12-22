use std::str::FromStr;

use domain::entities::{Home, HomeBuilder};
use sqlx::{PgPool, Row, postgres::PgRow, query};
use uuid::Uuid;

use crate::database::data_acces::Repository;

const TABLE_NAME: &str = "df_home";
pub struct HomeRepository {
    pool: PgPool,
    table: String,
}

impl Repository<Home> for HomeRepository {
    fn build_entity(&self, row: sqlx::postgres::PgRow) -> Home {
        let mut builder = HomeBuilder::default();
        if let Ok(id) = row.try_get::<String, _>("id") {
            builder.id(Uuid::from_str(id.as_str()).unwrap());
        }

        if let Ok(name) = row.try_get::<String, _>("name") {
            builder.name(name);
        }

        builder.build().unwrap()
    }
    async fn find_by_id(&mut self, id: Uuid) -> Home {
        let sql = "SELECT * FROM df_home WHERE id = $1";
        let row = query(sql)
            .bind(id.to_string())
            .fetch_one(&self.pool)
            .await
            .expect("No se encontró el home con el id proporcionado");
        self.build_entity(row)
    }
    async fn list(&mut self, _page: usize, _limit: usize) -> Vec<Home> {
        unimplemented!()
    }
    async fn count(&mut self) -> u64 {
        unimplemented!()
    }
    async fn delete(&mut self, _id: Uuid) {
        unimplemented!()
    }
    async fn clear(&mut self) -> Result<bool, ()> {
        unimplemented!()
    }
    async fn deleted_count(&mut self) -> u64 {
        unimplemented!()
    }
}
