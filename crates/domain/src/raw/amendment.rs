use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::deserializers::{deserialize_optional_number, deserialize_optional_text};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RawSecopAmendment {
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub identificador: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub identificador_modificacion: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub id_contrato: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub tipo: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub descripcion: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecharegistro: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_de_carga: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub valor_modificacion: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub dias_extendidos: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_inicio_contrato: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_fin_contrato: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_de_aprobacion: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_version: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub estado_modificacion: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
