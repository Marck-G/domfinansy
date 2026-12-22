use std::str::FromStr;

use chrono::NaiveDateTime;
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
        if let Ok(created) = row.try_get::<NaiveDateTime, _>("created_at") {
            builder.created_at(created);
        }

        if let Ok(update) = row.try_get::<NaiveDateTime, _>("updated_at") {
            builder.updated_at(update);
        }

        if let Ok(delete) = row.try_get::<bool, _>("deleted") {
            builder.deleted(delete);
        }

        builder.build().unwrap()
    }
    async fn find_by_id(&mut self, id: Uuid) -> Home {
        let sql = "SELECT * FROM $2 WHERE id = $1";
        let row = query(sql)
            .bind(id.to_string())
            .bind(self.table.clone())
            .fetch_one(&self.pool)
            .await
            .expect("No se encontró el home con el id proporcionado");
        self.build_entity(row)
    }
    async fn list(&mut self, _page: usize, _limit: usize) -> Vec<Home> {
        let sql = "SELECT * FROM $1 WHERE NOT deleted LIMIT $2 OFFSET $3";
        let offset = if _page <= 1 { 0 } else { (_page - 1) * _limit };
        let rows = query(sql)
            .bind(self.table.clone())
            .bind(_limit as f32)
            .bind(offset as f32)
            .fetch_all(&self.pool)
            .await
            .expect("No se pudo listar home");
        let mut out: Vec<Home> = vec![];
        for row in rows {
            out.push(self.build_entity(row));
        }
        out
    }
    async fn count(&mut self) -> i32 {
        let sql = "SELECT count(*) as count FROM $1 WHERE NOT deleted";
        let row = query(sql)
            .bind(self.table.clone())
            .fetch_one(&self.pool)
            .await
            .expect("No podemos conectarnos");
        let count = row.try_get::<i32, _>("count").unwrap_or(0);
        count
    }
    async fn delete(&mut self, _id: Uuid) {
        let sql = "UPDATE $1 SET deleted = TRUE WHERE id = $2";
        query(sql)
            .bind(self.table.clone())
            .bind(_id.to_string())
            .execute(&self.pool)
            .await
            .expect("Sin conexxión a la base de datos");
        unimplemented!()
    }
    async fn clear(&mut self) -> Result<bool, ()> {
        let sql = "DELETE FROM $1 WHERE deleted";
        let out = query(sql)
            .bind(self.table.clone())
            .execute(&self.pool)
            .await;
        match out {
            Ok(_) => return Ok(true),
            Err(_) => return Ok(false),
        }
    }
    async fn deleted_count(&mut self) -> i32 {
        let sql = "SELECT count(*) as count FROM $1 WHERE deleted";
        let row = query(sql)
            .bind(self.table.clone())
            .fetch_one(&self.pool)
            .await
            .expect("Sin conexion");
        let count = row.try_get::<i32, _>("count").unwrap_or(0);
        count
    }
}
