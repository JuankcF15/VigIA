use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::deserializers::{deserialize_optional_number, deserialize_optional_text};
use super::url::RawSecopUrl;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RawSecopPaa {
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub id: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub identificador_unico: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub descripcion: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_esperada_de_inicio: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_esperada_de_recepcion: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub valor_total_esperado: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub valor_esperado_de_presupuesto: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub modalidad: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub categorias_unspsc: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub procesos_relacionados: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub nombre_entidad: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub nit_entidad: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub annio: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub version_del_paa: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_version: Option<String>,
    #[serde(default)]
    pub url_proceso: Option<RawSecopUrl>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
