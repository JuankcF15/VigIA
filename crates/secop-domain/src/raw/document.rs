use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::deserializers::{deserialize_optional_number, deserialize_optional_text};
use super::url::RawSecopUrl;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RawSecopDocument {
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub n_mero_de_contrato: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub id_documento: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub proceso: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub nombre_archivo: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub tamanno_archivo: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub extensi_n: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub descripci_n: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_carga: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub entidad: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub nit_entidad: Option<String>,
    #[serde(default)]
    pub url_descarga_documento: Option<RawSecopUrl>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
