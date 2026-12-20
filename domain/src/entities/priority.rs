use std::fmt::Display;

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::Entity;

#[derive(Debug, Eq, Serialize, Deserialize, Clone)]
pub struct Priority {
    pub id: Uuid,
    pub name: String,
    pub level: u8,
    pub home: Uuid,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub created_by: Uuid,
    pub delete: bool,
}

impl Entity for Priority {
    fn deleted(&self) -> Option<&bool> {
        Some(&self.delete)
    }

    fn updated_at_mut(&mut self) -> Option<&mut NaiveDateTime> {
        Some(&mut self.updated_at)
    }

    fn deleted_mut(&mut self) -> Option<&mut bool> {
        Some(&mut self.delete)
    }
}

impl PartialEq for Priority {
    fn eq(&self, other: &Self) -> bool {
        self.name.to_lowercase() == other.name.to_lowercase()
            && self.home == other.home
            && self.level == other.level
    }
}

impl Display for Priority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Priority {} for {} id: {} Level: {} created: {} updated: {} created by: {} {}",
            self.name,
            self.home,
            self.id,
            self.level,
            self.created_at,
            self.updated_at,
            self.created_by,
            if self.delete { "DELETED" } else { "AVAILABLE" }
        )
    }
}
