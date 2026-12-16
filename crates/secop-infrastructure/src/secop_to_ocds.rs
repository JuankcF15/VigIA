use serde_json::{Map, Value, json};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum AdapterError {
    #[error("missing required field: {0}")]
    MissingField(String),
    #[error("invalid value for field {field}: {value}")]
    InvalidField { field: String, value: String },
    #[error("input must be a JSON object")]
    InputMustBeObject,
}

/// Converts one normalized SECOP process into a minimal OCDS 1.1 release package.
///
/// The adapter only maps values that are present in the source. It does not infer
/// offers, legal dates, contract events, or risk conclusions.
pub fn adapt_process(input: &Value) -> Result<Value, AdapterError> {
    if !input.is_object() {
        return Err(AdapterError::InputMustBeObject);
    }

    let process_id = required_text(input, "id_del_proceso", &["id_del_proceso"])?;
    let entity_name = required_text(input, "entidad", &["entidad"])?;
    let entity_nit = required_text(input, "nit_entidad", &["nit_entidad"])?;
    let title = required_text(
        input,
        "nombre_del_procedimiento",
        &[
            "nombre_del_procedimiento",
            "nombre_del_procedimiento_de_compra",
        ],
    )?;
    let published_date = normalize_date(
        &required_text(
            input,
            "fecha_de_publicacion_del",
            &["fecha_de_publicacion_del", "fecha_de_publicacion"],
        )?,
        "fecha_de_publicacion_del",
    )?;

    let portfolio_id = optional_text(input, &["id_del_portafolio", "id_portafolio"]);
    let release_id = portfolio_id.clone().unwrap_or_else(|| process_id.clone());
    let ocid = format!(
        "ocds-k50g02-{}",
        portfolio_id.as_deref().unwrap_or(&process_id)
    );
    let entity_id = format!("CO-NIT-{entity_nit}");

    let mut parties = vec![json!({
        "id": entity_id,
        "name": entity_name,
        "identifier": {
            "scheme": "CO-NIT",
            "id": entity_nit
        },
        "roles": ["procuringEntity", "buyer", "payer"]
    })];

    let provider_name = optional_text(
        input,
        &[
            "proveedor_adjudicado",
            "proveedor",
            "nombre_proveedor",
            "nombre_del_proveedor",
        ],
    );
    let provider_document = optional_text(
        input,
        &[
            "documento_proveedor",
            "nit_proveedor",
            "nit_del_proveedor_adjudicado",
            "documento_del_proveedor",
        ],
    );
    let provider_id = match (&provider_name, &provider_document) {
        (Some(_), Some(document)) => Some(format!("CO-PROVIDER-{document}")),
        _ => None,
    };
    if let (Some(id), Some(name), Some(document)) =
        (&provider_id, &provider_name, &provider_document)
    {
        parties.push(json!({
            "id": id,
            "name": name,
            "identifier": {
                "scheme": "CO-NIT",
                "id": document
            },
            "roles": ["supplier"]
        }));
    }

    let tender_id = optional_text(
        input,
        &["referencia_del_proceso", "referencia", "id_del_proceso"],
    )
    .unwrap_or_else(|| process_id.clone());
    let mut tender = Map::new();
    tender.insert("id".to_owned(), Value::String(tender_id));
    tender.insert("title".to_owned(), Value::String(title));
    if let Some(description) = optional_text(
        input,
        &[
            "descripci_n_del_procedimiento",
            "descripcion_del_procedimiento",
        ],
    ) {
        tender.insert("description".to_owned(), Value::String(description));
    }
    tender.insert(
        "procuringEntity".to_owned(),
        json!({"id": entity_id, "name": entity_name}),
    );

    if let Some(item) = build_item(input) {
        tender.insert("items".to_owned(), json!([item]));
    }
    if let Some(amount) = optional_amount(input, &["precio_base", "valor_estimado"]) {
        tender.insert(
            "value".to_owned(),
            json!({"amount": amount, "currency": "COP"}),
        );
    }
    if let Some(modality) = optional_text(
        input,
        &["modalidad_de_contratacion", "modalidad_de_la_contratacion"],
    ) {
        tender.insert(
            "procurementMethod".to_owned(),
            Value::String(procurement_method(&modality).to_owned()),
        );
        tender.insert(
            "procurementMethodDetails".to_owned(),
            Value::String(modality),
        );
    }
    if let Some(rationale) = optional_text(
        input,
        &[
            "justificacion_modalidad_de",
            "justificacion_de_la_modalidad",
        ],
    ) {
        tender.insert(
            "procurementMethodRationale".to_owned(),
            Value::String(rationale),
        );
    }
    if let Some(category) = optional_text(
        input,
        &[
            "categoria_principal",
            "categoria_de_contratacion",
            "tipo_de_contrato",
        ],
    ) && let Some(category_code) = procurement_category(&category)
    {
        tender.insert(
            "mainProcurementCategory".to_owned(),
            Value::String(category_code.to_owned()),
        );
    }
    if let Some(end_date) = optional_text(
        input,
        &[
            "fecha_de_recepcion_de",
            "fecha_de_cierre",
            "fecha_limite_presentacion",
        ],
    ) {
        tender.insert(
            "tenderPeriod".to_owned(),
            json!({"endDate": normalize_date(&end_date, "fecha_de_recepcion_de")?}),
        );
    }
    if let Some(number) = optional_u64(input, &["numberOfTenderers", "numero_de_oferentes"]) {
        tender.insert("numberOfTenderers".to_owned(), json!(number));
    }
    if let Some(url) = optional_url(input, &["urlproceso", "url_proceso"]) {
        tender.insert(
            "documents".to_owned(),
            json!([{
                "id": format!("secop-process-{release_id}"),
                "documentType": "tenderNotice",
                "title": "URLProceso",
                "format": "text/html",
                "url": url
            }]),
        );
    }

    let mut release = Map::new();
    release.insert("ocid".to_owned(), Value::String(ocid.clone()));
    release.insert("id".to_owned(), Value::String(release_id.clone()));
    release.insert("date".to_owned(), Value::String(published_date.clone()));
    release.insert(
        "tag".to_owned(),
        json!(
            if input_has_any(input, &["id_adjudicacion", "id_de_adjudicacion"]) {
                ["award"]
            } else {
                ["tender"]
            }
        ),
    );
    release.insert(
        "initiationType".to_owned(),
        Value::String("tender".to_owned()),
    );
    release.insert("language".to_owned(), Value::String("es".to_owned()));
    release.insert("parties".to_owned(), Value::Array(parties));
    release.insert(
        "buyer".to_owned(),
        json!({"id": format!("CO-NIT-{entity_nit}"), "name": entity_name}),
    );
    release.insert("tender".to_owned(), Value::Object(tender));

    if let Some(amount) = optional_amount(input, &["precio_base", "valor_estimado"]) {
        release.insert(
            "planning".to_owned(),
            json!({"budget": {"amount": amount, "currency": "COP"}}),
        );
    }

    let awards = build_award(input, provider_id.as_deref())?;
    release.insert("awards".to_owned(), awards);
    release.insert("contracts".to_owned(), Value::Array(Vec::new()));

    Ok(json!({
        "uri": format!("https://vigia.example.org/ocds/packages/{release_id}"),
        "version": "1.1",
        "publishedDate": published_date,
        "publisher": {
            "name": "VigIA - paquete normalizado de investigación",
            "uri": "https://vigia.example.org"
        },
        "license": "https://creativecommons.org/licenses/by/4.0/",
        "extensions": [],
        "releases": [Value::Object(release)]
    }))
}

fn build_award(input: &Value, provider_id: Option<&str>) -> Result<Value, AdapterError> {
    let Some(id) = optional_text(input, &["id_adjudicacion", "id_de_adjudicacion"]) else {
        return Ok(Value::Array(Vec::new()));
    };

    let mut award = Map::new();
    award.insert("id".to_owned(), Value::String(id));
    if let Some(description) = optional_text(
        input,
        &[
            "descripci_n_del_procedimiento",
            "descripcion_del_procedimiento",
        ],
    ) {
        award.insert("description".to_owned(), Value::String(description));
    }
    if let Some(amount) = optional_amount(
        input,
        &["valor_total_adjudicacion", "valor_de_adjudicacion"],
    ) {
        award.insert(
            "value".to_owned(),
            json!({"amount": amount, "currency": "COP"}),
        );
    }
    if let Some(date) = optional_text(input, &["fecha_de_adjudicacion", "fecha_adjudicacion"]) {
        award.insert(
            "date".to_owned(),
            Value::String(normalize_date(&date, "fecha_de_adjudicacion")?),
        );
    }
    if let Some(provider_id) = provider_id {
        award.insert("suppliers".to_owned(), json!([{"id": provider_id}]));
    }

    Ok(Value::Array(vec![Value::Object(award)]))
}

fn build_item(input: &Value) -> Option<Value> {
    let code = optional_text(
        input,
        &[
            "codigo_principal_de_categoria",
            "codigo_de_categoria_principal",
            "codigo_categoria_principal",
        ],
    )?;
    let description = optional_text(input, &["descripcion_categoria", "descripci_n_categoria"]);
    let mut classification = Map::new();
    classification.insert("scheme".to_owned(), Value::String("UNSPSC".to_owned()));
    classification.insert("id".to_owned(), Value::String(code));
    if let Some(description) = description {
        classification.insert("description".to_owned(), Value::String(description));
    }

    Some(json!({
        "id": classification["id"],
        "classification": Value::Object(classification)
    }))
}

fn procurement_method(modality: &str) -> &str {
    let modality = modality.to_lowercase();
    if modality.contains("direct") {
        "direct"
    } else if modality.contains("selección abreviada") || modality.contains("selectiva") {
        "selective"
    } else if modality.contains("licitación")
        || modality.contains("concurso")
        || modality.contains("subasta")
    {
        "open"
    } else {
        "other"
    }
}

fn procurement_category(contract_type: &str) -> Option<&str> {
    let contract_type = contract_type.to_lowercase();
    if contract_type.contains("obra") {
        Some("works")
    } else if contract_type.contains("bien") || contract_type.contains("suministro") {
        Some("goods")
    } else if contract_type.contains("servicio") {
        Some("services")
    } else {
        None
    }
}

fn required_text(
    input: &Value,
    error_field: &str,
    aliases: &[&str],
) -> Result<String, AdapterError> {
    optional_text(input, aliases).ok_or_else(|| AdapterError::MissingField(error_field.to_owned()))
}

fn optional_text(input: &Value, aliases: &[&str]) -> Option<String> {
    aliases.iter().find_map(|alias| match input.get(*alias) {
        Some(Value::String(value)) if !value.trim().is_empty() && !is_placeholder(value) => {
            Some(value.trim().to_owned())
        }
        Some(Value::Number(value)) => Some(value.to_string()),
        _ => None,
    })
}

fn optional_url(input: &Value, aliases: &[&str]) -> Option<String> {
    aliases.iter().find_map(|alias| match input.get(*alias) {
        Some(Value::String(value)) if !value.trim().is_empty() => Some(value.trim().to_owned()),
        Some(Value::Object(object)) => object.get("url").and_then(|value| match value {
            Value::String(url) if !url.trim().is_empty() => Some(url.trim().to_owned()),
            _ => None,
        }),
        _ => None,
    })
}

fn is_placeholder(value: &str) -> bool {
    matches!(
        value.trim().to_lowercase().as_str(),
        "no definido" | "no adjudicado" | "no aplica" | "no disponible" | "n/a" | "na"
    )
}

fn optional_amount(input: &Value, aliases: &[&str]) -> Option<f64> {
    aliases.iter().find_map(|alias| {
        input.get(*alias).and_then(|value| match value {
            Value::Number(number) => number.as_f64(),
            Value::String(value) => parse_amount(value),
            _ => None,
        })
    })
}

fn optional_u64(input: &Value, aliases: &[&str]) -> Option<u64> {
    aliases.iter().find_map(|alias| {
        input.get(*alias).and_then(|value| match value {
            Value::Number(number) => number.as_u64(),
            Value::String(value) => value.trim().parse::<u64>().ok(),
            _ => None,
        })
    })
}

fn parse_amount(value: &str) -> Option<f64> {
    value
        .trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
}

fn normalize_date(value: &str, field: &str) -> Result<String, AdapterError> {
    if is_date_only(value) {
        return Ok(format!("{value}T00:00:00.000Z"));
    }
    if let Some((_, time)) = value.split_once('T') {
        if time.ends_with('Z') || time.contains('+') || time.rfind('-').is_some() {
            return Ok(value.to_owned());
        }
        return Ok(format!("{value}Z"));
    }
    Err(AdapterError::InvalidField {
        field: field.to_owned(),
        value: value.to_owned(),
    })
}

fn is_date_only(value: &str) -> bool {
    value.len() == 10
        && value.as_bytes()[4] == b'-'
        && value.as_bytes()[7] == b'-'
        && value
            .bytes()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
}

fn input_has_any(input: &Value, aliases: &[&str]) -> bool {
    aliases
        .iter()
        .any(|alias| optional_text(input, &[*alias]).is_some())
}
