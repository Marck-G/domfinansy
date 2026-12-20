use std::fmt::Display;

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::Entity;

pub type Geolocation = (f32, f32);

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Shop {
    pub id: Uuid,
    pub name: String,
    pub location: Option<String>,
    pub is_online: bool,
    pub geolocation: Option<Geolocation>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub created_by: Uuid,
    pub deleted: bool,
}

impl PartialEq for Shop {
    fn eq(&self, other: &Self) -> bool {
        self.name.to_lowercase() == other.name.to_lowercase()
            && self.is_online == other.is_online
            && self.deleted == other.deleted
    }
}

impl Entity for Shop {
    fn deleted_mut(&mut self) -> Option<&mut bool> {
        Some(&mut self.deleted)
    }

    fn deleted(&self) -> Option<&bool> {
        Some(&self.deleted)
    }

    fn updated_at_mut(&mut self) -> Option<&mut NaiveDateTime> {
        Some(&mut self.updated_at)
    }
}

impl Display for Shop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let coord = self.geolocation.unwrap_or((0.0, 0.0));
        write!(
            f,
            "Shop {} ({}) in {} (lat: {} long: {}) created by {}  {}",
            self.name,
            if self.is_online { "Online" } else { "Phisic" },
            self.location.clone().unwrap_or("".to_string()),
            coord.0,
            coord.1,
            self.created_by,
            if self.deleted { "DELETED" } else { "AVAILABLE" }
        )
    }
}
