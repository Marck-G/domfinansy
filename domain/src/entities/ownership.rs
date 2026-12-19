use std::fmt::Display;

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Serialize, Deserialize)]
pub struct Ownership {
    pub user: Uuid,
    pub home: Uuid,
    pub ingress_date: NaiveDateTime,
    pub created_at: NaiveDateTime,
    pub modified_at: NaiveDateTime,
    pub deleted: bool,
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
