use std::str::FromStr;

use chrono::{NaiveDateTime, Utc};
use domain::entities::{Home, HomeBuilder};
use sqlx::{PgPool, Row, query};
use uuid::Uuid;

use crate::database::data_acces::Repository;

const TABLE_NAME: &str = "df_home";
pub struct HomeRepository {
    pool: PgPool,
    table: String,
}

impl HomeRepository {
    pub fn new(pg_pool: &PgPool) -> Self {
        Self {
            pool: pg_pool.clone(),
            table: TABLE_NAME.to_string(),
        }
    }
}

impl Repository<Home> for HomeRepository {
    async fn update(&mut self, obj: Home) -> Home {
        let sql = "UPDATE $1 set name=$2,updated_at=$3 WHERE id = $4";
        let now: NaiveDateTime = Utc::now().naive_utc();
        query(sql)
            .bind(&self.table)
            .bind(&obj.name)
            .bind(&now)
            .bind(obj.id.to_string())
            .execute(&self.pool)
            .await
            .expect("Sin conexion");
        let mut out = obj.clone();
        out.updated_at = now;
        out
    }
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
        let sql = "SELECT * FROM df_home WHERE NOT deleted LIMIT $1 OFFSET $2";
        let offset = if _page <= 1 { 0 } else { (_page - 1) * _limit };
        let rows = query(sql)
            //           .bind(self.table.clone())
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
    async fn count(&mut self) -> i64 {
        let sql = "SELECT count(*) as total  FROM df_home WHERE NOT deleted";
        let row = query(sql)
            //            .bind(self.table.clone())
            .fetch_one(&self.pool)
            .await
            .expect("No podemos conectarnos");
        let count = row.try_get::<i64, _>("total");
        match count {
            Ok(out) => {
                println!("Count {out}");
                out
            }
            Err(data) => {
                println!("Error: {:?}", data);
                -1
            }
        }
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
    async fn deleted_count(&mut self) -> i64 {
        let sql = "SELECT count(*) as count FROM $1 WHERE deleted";
        let row = query(sql)
            .bind(self.table.clone())
            .fetch_one(&self.pool)
            .await
            .expect("Sin conexion");
        let count = row.try_get::<i64, _>("count").unwrap_or(0);
        count
    }
}
