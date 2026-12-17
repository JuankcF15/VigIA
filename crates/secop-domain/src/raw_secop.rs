use serde::de::{self, Deserializer, Visitor};
use serde::{Deserialize, Serialize};
use std::fmt;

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
}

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

fn deserialize_optional_text<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    deserializer.deserialize_option(OptionalTextVisitor)
}

struct OptionalTextVisitor;

impl<'de> Visitor<'de> for OptionalTextVisitor {
    type Value = Option<String>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("an optional string or number")
    }

    fn visit_none<E>(self) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(None)
    }

    fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(TextVisitor).map(Some)
    }
}

struct TextVisitor;

impl<'de> Visitor<'de> for TextVisitor {
    type Value = String;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a string or number")
    }

    fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(value.to_owned())
    }

    fn visit_string<E>(self, value: String) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(value)
    }

    fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(value.to_string())
    }

    fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(value.to_string())
    }

    fn visit_f64<E>(self, value: f64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(value.to_string())
    }
}

fn deserialize_optional_number<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    deserializer.deserialize_option(OptionalNumberVisitor)
}

struct OptionalNumberVisitor;

impl<'de> Visitor<'de> for OptionalNumberVisitor {
    type Value = Option<f64>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("an optional number or numeric string")
    }

    fn visit_none<E>(self) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(None)
    }

    fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(NumberVisitor)
    }
}

struct NumberVisitor;

impl<'de> Visitor<'de> for NumberVisitor {
    type Value = Option<f64>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a number or numeric string")
    }

    fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        value
            .trim()
            .replace(',', ".")
            .parse::<f64>()
            .ok()
            .filter(|number| number.is_finite())
            .map(Some)
            .ok_or_else(|| E::custom(format!("invalid number: {value}")))
    }

    fn visit_string<E>(self, value: String) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        self.visit_str(&value)
    }

    fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(Some(value as f64))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(Some(value as f64))
    }

    fn visit_f64<E>(self, value: f64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        if value.is_finite() {
            Ok(Some(value))
        } else {
            Err(E::custom("number must be finite"))
        }
    }
}

fn deserialize_optional_u64<'de, D>(deserializer: D) -> Result<Option<u64>, D::Error>
where
    D: Deserializer<'de>,
{
    deserializer.deserialize_option(OptionalU64Visitor)
}

struct OptionalU64Visitor;

impl<'de> Visitor<'de> for OptionalU64Visitor {
    type Value = Option<u64>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("an optional unsigned integer or numeric string")
    }

    fn visit_none<E>(self) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(None)
    }

    fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(U64Visitor)
    }
}

struct U64Visitor;

impl<'de> Visitor<'de> for U64Visitor {
    type Value = Option<u64>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("an unsigned integer or numeric string")
    }

    fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        value.trim().parse::<u64>().map(Some).map_err(E::custom)
    }

    fn visit_string<E>(self, value: String) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        self.visit_str(&value)
    }

    fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(Some(value))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        u64::try_from(value).map(Some).map_err(E::custom)
    }
}
