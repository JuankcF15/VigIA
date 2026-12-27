use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::deserializers::{deserialize_optional_number, deserialize_optional_text};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RawSecopPayment {
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub id_del_contrato: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub id_de_pago: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub numero_de_factura: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_de_emision: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_de_emisi_n: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_de_recepcion: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub valor_neto_de_la_factura: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub valor_total_de_la_factura: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub valor_a_pagar: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub valor_neto: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub valor_total: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub estado: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_real_de_pago: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub nit_entidad: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub nombre_entidad: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub nombre_proveedor: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub documento_proveedor: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl RawSecopPayment {
    pub fn emission_date(&self) -> Option<&str> {
        self.fecha_de_emision
            .as_deref()
            .or(self.fecha_de_emisi_n.as_deref())
    }
}
