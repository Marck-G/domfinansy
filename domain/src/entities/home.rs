use std::fmt::Display;

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::Entity;

#[derive(Deserialize, Serialize, Clone)]
pub struct Home {
    pub id: Uuid,
    pub name: String,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub deleted: bool,
}

impl PartialEq for Home {
    fn eq(&self, other: &Self) -> bool {
        self.name.to_lowercase() == other.name.to_lowercase()
    }
}

impl Entity for Home {
    fn updated_at_mut(&mut self) -> Option<&mut NaiveDateTime> {
        Some(&mut self.updated_at)
    }

    fn deleted(&self) -> Option<&bool> {
        Some(&self.deleted)
    }

    fn deleted_mut(&mut self) -> Option<&mut bool> {
        Some(&mut self.deleted)
    }
}

impl Display for Home {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "HOME {} id: {} Created: {} Updated: {}",
            self.name, self.id, self.created_at, self.updated_at
        )
    }
}

pub struct HomeBuilder {
    id: Option<Uuid>,
    name: Option<String>,
    created_at: Option<NaiveDateTime>,
    updated_at: Option<NaiveDateTime>,
    deleted: Option<bool>,
}

#[allow(dead_code)]
impl HomeBuilder {
    fn id(&mut self, id: Uuid) -> &mut Self {
        self.id = Some(id);
        self
    }

    fn name(&mut self, name: String) -> &mut Self {
        self.name = Some(name);
        self
    }

    fn created_at(&mut self, date: NaiveDateTime) -> &mut Self {
        self.updated_at = Some(date);
        self
    }

    fn updated_at(&mut self, date: NaiveDateTime) -> &mut Self {
        self.updated_at = Some(date);
        self
    }

    fn deleted(&mut self, data: bool) -> &mut Self {
        self.deleted = Some(data);
        self
    }

    fn build(&self) -> Home {
        Home {
            id: self.id.unwrap_or(Uuid::now_v7()),
            name: self.name.clone().unwrap(),
            created_at: self.created_at.unwrap_or(Utc::now().naive_utc()),
            updated_at: self.updated_at.unwrap_or(Utc::now().naive_utc()),
            deleted: self.deleted.unwrap_or(false),
        }
    }
}
