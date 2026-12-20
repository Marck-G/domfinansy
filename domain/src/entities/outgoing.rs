use std::fmt::Display;

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::Entity;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Outgoing {
    pub id: Uuid,
    pub description: Option<String>,
    pub buy_date: NaiveDateTime,
    pub amount: f32,
    pub location: Option<Uuid>,
    pub buyer: Uuid,
    pub category: Uuid,
    pub subcategory: Option<Uuid>,
    pub created_at: NaiveDateTime,
    pub created_by: Uuid,
    pub updated_at: NaiveDateTime,
    pub home: Uuid,
    pub deleted: bool,
    pub image: Option<String>,
}

impl PartialEq for Outgoing {
    fn eq(&self, other: &Self) -> bool {
        self.buy_date == other.buy_date
            && self.amount == other.amount
            && self.location == other.location
            && self.home == other.home
            && self.deleted == other.deleted
    }
}

impl Entity for Outgoing {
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

impl Display for Outgoing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Outgoing {} @ {} of {} EUR. for home: {} ({})",
            self.id,
            self.buy_date,
            self.amount,
            self.home,
            if self.deleted { "DELETED" } else { "AVAILABLE" }
        )
    }
}
