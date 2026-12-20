use std::fmt::Display;

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::Entity;

#[derive(Clone, Serialize, Deserialize)]
pub struct Subcategory {
    pub id: Uuid,
    pub name: String,
    pub descriptions: String,
    pub parent: Uuid,
    pub home: Uuid,
    pub created_by: Uuid,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub deleted: bool,
}

impl Entity for Subcategory {
    fn updated_at_mut(&mut self) -> Option<&mut NaiveDateTime> {
        Some(&mut self.updated_at)
    }

    fn deleted_mut(&mut self) -> Option<&mut bool> {
        Some(&mut self.deleted)
    }

    fn deleted(&self) -> Option<&bool> {
        Some(&self.deleted)
    }
}

impl PartialEq for Subcategory {
    fn eq(&self, other: &Self) -> bool {
        self.name.to_lowercase() == other.name.to_lowercase()
            && self.parent == other.parent
            && self.home == other.home
            && self.deleted == other.deleted
    }
}

impl Display for Subcategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Subcategory {} ({}) of {} for home {} {}",
            self.name,
            self.id,
            self.parent,
            self.home,
            if self.deleted { "DELETED" } else { "AVAILABLE" }
        )
    }
}
