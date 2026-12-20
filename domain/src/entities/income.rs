use std::fmt::Display;

use chrono::{NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::entities::Entity;

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Income {
    pub id: Uuid,
    pub description: Option<String>,
    pub amount: f32,
    pub owner: Uuid,
    pub income_date: NaiveDateTime,
    pub periodical: bool,
    pub period_ref: Option<Uuid>,
    pub created_at: NaiveDateTime,
    pub update_at: NaiveDateTime,
    pub created_by: Uuid,
    pub deleted: bool,
}

impl PartialEq for Income {
    fn eq(&self, other: &Self) -> bool {
        self.amount == other.amount
            && self.income_date == other.income_date
            && self.periodical == other.periodical
            && self.deleted == other.deleted
    }
}

impl Entity for Income {
    fn updated_at_mut(&mut self) -> Option<&mut NaiveDateTime> {
        Some(&mut self.update_at)
    }

    fn deleted(&self) -> Option<&bool> {
        Some(&self.deleted)
    }

    fn deleted_mut(&mut self) -> Option<&mut bool> {
        Some(&mut self.deleted)
    }
}

impl Display for Income {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Income {} at {} of {} ({}) {}",
            self.id,
            self.income_date,
            self.amount,
            if self.periodical {
                "PERIODICAL"
            } else {
                "NO PERIODICAL"
            },
            if self.deleted { "DELETED" } else { "AVAILABLE" }
        )
    }
}
