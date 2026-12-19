use std::fmt::Display;

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub home: Option<Uuid>,
    pub hash: String,
    pub role: Uuid,
    pub created_at: NaiveDateTime,
    pub update_at: NaiveDateTime,
    pub deleted: bool,
}

impl PartialEq for User {
    fn eq(&self, other: &Self) -> bool {
        self.email.to_lowercase() == other.email.to_lowercase()
    }
}

impl Display for User {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "User {} {} ({}) role: {} Home: {}",
            self.email,
            self.name,
            if self.deleted { "DELETED" } else { "AVAILABLE" },
            self.role,
            self.home.unwrap_or(Uuid::nil())
        )
    }
}
