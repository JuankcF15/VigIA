use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::deserializers::{deserialize_optional_number, deserialize_optional_text};
use super::url::RawSecopUrl;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RawSecopContract {
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub nombre_entidad: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub nit_entidad: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub proceso_de_compra: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub id_contrato: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub referencia_del_contrato: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub estado_contrato: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub codigo_de_categoria_principal: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub descripcion_del_proceso: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub tipo_de_contrato: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub modalidad_de_contratacion: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub justificacion_modalidad_de: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_de_firma: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_de_inicio_del_contrato: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_de_fin_del_contrato: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub condiciones_de_entrega: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub tipodocproveedor: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub documento_proveedor: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub proveedor_adjudicado: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub codigo_proveedor: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub id_adjudicacion: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub id_de_adjudicacion: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub es_grupo: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub es_pyme: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub liquidaci_n: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub reversion: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub origen_de_los_recursos: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub destino_gasto: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub valor_del_contrato: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub valor_de_pago_adelantado: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub valor_facturado: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub valor_pendiente_de_pago: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub valor_pagado: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub valor_amortizado: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub valor_pendiente_de: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub valor_pendiente_de_ejecucion: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub saldo_cdp: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub saldo_vigencia: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub dias_adicionados: Option<f64>,
    #[serde(default)]
    pub urlproceso: Option<RawSecopUrl>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub objeto_del_contrato: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub ultima_actualizacion: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
