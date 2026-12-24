use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::deserializers::{deserialize_optional_number, deserialize_optional_text};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RawSecopBid {
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub id_del_proceso_de_compra: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub referencia_del_proceso: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub identificador_de_la_oferta: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub referencia_de_la_oferta: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub valor_de_la_oferta: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_de_registro: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub moneda: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub nombre_proveedor: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub nit_del_proveedor: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub c_digo_proveedor: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
