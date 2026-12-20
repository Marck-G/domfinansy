use std::fmt::Display;

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::Entity;

#[derive(Clone, Serialize, Deserialize)]
pub struct Ownership {
    pub user: Uuid,
    pub home: Uuid,
    pub ingress_date: NaiveDateTime,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
    pub deleted: bool,
}

impl Entity for Ownership {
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

impl PartialEq for Ownership {
    fn eq(&self, other: &Self) -> bool {
        self.user == other.user && self.home == other.home
    }
}

impl Display for Ownership {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Ownership {} to home {} at {} is {}",
            self.user,
            self.home,
            self.ingress_date,
            if self.deleted { "DELETED" } else { "AVAILABLE" }
        )
    }
}
