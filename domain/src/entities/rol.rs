use std::fmt::Display;

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::Entity;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Role {
    pub id: Uuid,
    pub name: String,
    pub created_at: NaiveDateTime,
    pub delete: bool,
}

impl Entity for Role {
    fn deleted(&self) -> Option<&bool> {
        Some(&self.delete)
    }

    fn deleted_mut(&mut self) -> Option<&mut bool> {
        Some(&mut self.delete)
    }
}

impl PartialEq for Role {
    fn eq(&self, other: &Self) -> bool {
        self.name.to_lowercase() == other.name.to_lowercase()
    }
}

impl Display for Role {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "ROLE {} id:{} Created: {}",
            self.name, self.id, self.created_at
        )
    }
}
