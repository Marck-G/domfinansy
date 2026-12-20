use std::fmt::Display;

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub default_priority: Option<Uuid>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub created_by: Uuid,
    pub home: Uuid,
    pub deleted: bool,
}

impl PartialEq for Category {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.home == other.home && self.deleted == other.deleted
    }
}

impl Display for Category {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Category {} ({}) default priority: {} for home: {} ({})",
            self.name,
            self.id,
            self.default_priority.clone().unwrap_or(Uuid::nil()),
            self.home,
            if self.deleted { "DELETED" } else { "AVAILABLE" }
        )
    }
}
