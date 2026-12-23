use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::deserializers::deserialize_optional_text;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RawSecopTenderer {
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub id_procedimiento: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub proveedor: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub nit_proveedor: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub codigo_proveedor: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
