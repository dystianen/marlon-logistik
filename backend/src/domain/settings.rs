use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::error::AppResult;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BusinessSettings {
    pub business_name: String,
    pub address: Option<String>,
    pub phone: Option<String>,
}

impl Default for BusinessSettings {
    fn default() -> Self {
        BusinessSettings {
            business_name: "Armada".into(),
            address: None,
            phone: None,
        }
    }
}

pub async fn get(_pool: &PgPool) -> AppResult<BusinessSettings> {
    Ok(BusinessSettings::default())
}
