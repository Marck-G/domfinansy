use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HomeModifyRequestBody {
    pub name: String,
}
