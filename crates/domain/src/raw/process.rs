use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::deserializers::{
    deserialize_optional_number, deserialize_optional_text, deserialize_optional_u64,
};
use super::url::RawSecopUrl;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RawSecopProcess {
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub id_del_proceso: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub id_del_portafolio: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub id_portafolio: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub referencia_del_proceso: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub referencia: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub nombre_del_procedimiento: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub nombre_del_procedimiento_de_compra: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub entidad: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub nit_entidad: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub descripci_n_del_procedimiento: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub descripcion_del_procedimiento: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub precio_base: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub valor_estimado: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub modalidad_de_contratacion: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub modalidad_de_la_contratacion: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub estado_del_procedimiento: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub justificacion_modalidad_de: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub justificacion_de_la_modalidad: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub categoria_principal: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub categoria_de_contratacion: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub tipo_de_contrato: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub codigo_principal_de_categoria: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub codigo_de_categoria_principal: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub codigo_categoria_principal: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub descripcion_categoria: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub descripci_n_categoria: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_de_publicacion_del: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_de_publicacion: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_de_recepcion_de: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_de_apertura_de_respuesta: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_de_apertura_efectiva: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_de_cierre: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_limite_presentacion: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_de_adjudicacion: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub fecha_adjudicacion: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub id_adjudicacion: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub id_de_adjudicacion: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub valor_total_adjudicacion: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_number")]
    pub valor_de_adjudicacion: Option<f64>,
    #[serde(default)]
    pub urlproceso: Option<RawSecopUrl>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub url_proceso: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub proveedor_adjudicado: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub proveedor: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub nombre_proveedor: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub nombre_del_proveedor: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub documento_proveedor: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub nit_proveedor: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub nit_del_proveedor_adjudicado: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_text")]
    pub documento_del_proveedor: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_u64")]
    pub number_of_tenderers: Option<u64>,
    #[serde(default, deserialize_with = "deserialize_optional_u64")]
    pub numero_de_oferentes: Option<u64>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
