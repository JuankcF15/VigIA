use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::deserializers::{deserialize_optional_number, deserialize_optional_text};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RawSecopExecution {
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub identificadorcontrato: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub tipoejecucion: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub nombreplan: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fechadeentregaesperada: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub porcentajedeavanceesperado: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fechadeentregareal: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub porcentaje_de_avance_real: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub estado_del_contrato: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub referencia_de_articulos: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub descripci_n: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub unidad: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub cantidad_adjudicada: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub cantidad_planeada: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub cantidadrecibida: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub cantidadporrecibir: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fechacreacion: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
