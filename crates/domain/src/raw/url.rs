use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RawSecopUrl {
    Text(String),
    Object { url: String },
}

impl RawSecopUrl {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Text(value) => value,
            Self::Object { url } => url,
        }
    }
}
