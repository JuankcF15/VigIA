use domain::{
    OcdsAward, OcdsBudget, OcdsBuyer, OcdsClassification, OcdsDocument, OcdsIdentifier, OcdsItem,
    OcdsMilestone, OcdsParty, OcdsPlanning, OcdsProcurementPeriod, OcdsRelease, OcdsSupplier,
    OcdsTender, OcdsValue, RawSecopProcess,
};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum AdapterError {
    #[error("missing required field: {0}")]
    MissingField(String),
    #[error("invalid value for field {field}: {value}")]
    InvalidField { field: String, value: String },
}

/// Converts one typed SECOP process into a single OCDS release.
pub fn adapt_process(input: &RawSecopProcess) -> Result<OcdsRelease, AdapterError> {
    let process_id = required_text(&[input.id_del_proceso.clone()], "id_del_proceso")?;
    let entity_name = required_text(&[input.entidad.clone()], "entidad")?;
    let entity_nit = required_text(&[input.nit_entidad.clone()], "nit_entidad")?;
    let title = required_text(
        &[
            input.nombre_del_procedimiento.clone(),
            input.nombre_del_procedimiento_de_compra.clone(),
        ],
        "nombre_del_procedimiento",
    )?;
    let published_date = normalize_date(
        &required_text(
            &[
                input.fecha_de_publicacion_del.clone(),
                input.fecha_de_publicacion.clone(),
            ],
            "fecha_de_publicacion_del",
        )?,
        "fecha_de_publicacion_del",
    )?;

    let portfolio_id =
        optional_text(&[input.id_del_portafolio.clone(), input.id_portafolio.clone()]);
    let release_id = snapshot_release_id(&process_id);
    let ocid = format!(
        "ocds-k50g02-{}",
        portfolio_id.as_deref().unwrap_or(&process_id)
    );
    let entity_id = format!("CO-NIT-{entity_nit}");

    let mut parties = vec![OcdsParty {
        id: entity_id.clone(),
        name: entity_name.clone(),
        identifier: OcdsIdentifier {
            scheme: "CO-NIT".to_owned(),
            id: entity_nit.clone(),
        },
        roles: vec![
            "procuringEntity".to_owned(),
            "buyer".to_owned(),
            "payer".to_owned(),
        ],
    }];

    let provider_name = optional_text(&[
        input.proveedor_adjudicado.clone(),
        input.proveedor.clone(),
        input.nombre_proveedor.clone(),
        input.nombre_del_proveedor.clone(),
    ]);
    let provider_document = optional_text(&[
        input.documento_proveedor.clone(),
        input.nit_proveedor.clone(),
        input.nit_del_proveedor_adjudicado.clone(),
        input.documento_del_proveedor.clone(),
    ]);
    let provider_id = match (&provider_name, &provider_document) {
        (Some(_), Some(document)) => Some(format!("CO-PROVIDER-{document}")),
        _ => None,
    };
    if let (Some(id), Some(name), Some(document)) =
        (&provider_id, &provider_name, &provider_document)
    {
        parties.push(OcdsParty {
            id: id.clone(),
            name: name.clone(),
            identifier: OcdsIdentifier {
                scheme: "CO-NIT".to_owned(),
                id: document.clone(),
            },
            roles: vec!["supplier".to_owned()],
        });
    }

    let tender_id = optional_text(&[
        input.referencia_del_proceso.clone(),
        input.referencia.clone(),
        input.id_del_proceso.clone(),
    ])
    .unwrap_or_else(|| process_id.clone());

    let tender = OcdsTender {
        id: tender_id,
        title,
        status: optional_text(&[input.estado_del_procedimiento.clone()])
            .as_deref()
            .and_then(tender_status)
            .map(str::to_owned),
        description: optional_text(&[
            input.descripci_n_del_procedimiento.clone(),
            input.descripcion_del_procedimiento.clone(),
        ]),
        procuring_entity: OcdsBuyer {
            id: entity_id.clone(),
            name: entity_name.clone(),
        },
        items: build_item(input),
        value: optional_amount(input).map(cop_value),
        procurement_method: optional_text(&[
            input.modalidad_de_contratacion.clone(),
            input.modalidad_de_la_contratacion.clone(),
        ])
        .as_deref()
        .map(procurement_method)
        .map(str::to_owned),
        procurement_method_details: optional_text(&[
            input.modalidad_de_contratacion.clone(),
            input.modalidad_de_la_contratacion.clone(),
        ]),
        procurement_method_rationale: optional_text(&[
            input.justificacion_modalidad_de.clone(),
            input.justificacion_de_la_modalidad.clone(),
        ]),
        main_procurement_category: optional_text(&[
            input.categoria_principal.clone(),
            input.categoria_de_contratacion.clone(),
            input.tipo_de_contrato.clone(),
        ])
        .as_deref()
        .and_then(procurement_category)
        .map(str::to_owned),
        tender_period: {
            let end_date = optional_text(&[
                input.fecha_de_recepcion_de.clone(),
                input.fecha_de_cierre.clone(),
                input.fecha_limite_presentacion.clone(),
            ])
            .map(|date| normalize_date(&date, "fecha_de_recepcion_de"))
            .transpose()?;
            Some(OcdsProcurementPeriod {
                start_date: Some(published_date.clone()),
                end_date,
            })
        },
        milestones: build_tender_milestones(input)?,
        tenderers: Vec::new(),
        number_of_tenderers: input.number_of_tenderers.or(input.numero_de_oferentes),
        documents: build_documents(input, &process_id),
    };

    let planning = optional_amount(input).map(|amount| OcdsPlanning {
        budget: OcdsBudget {
            id: None,
            description: None,
            amount: cop_value(amount),
            project: None,
            project_id: None,
            uri: None,
        },
        rationale: None,
        documents: Vec::new(),
        milestones: Vec::new(),
    });

    Ok(OcdsRelease {
        ocid,
        id: release_id,
        date: published_date,
        tag: release_tags(
            planning.is_some(),
            input_has_any(&[
                input.id_adjudicacion.clone(),
                input.id_de_adjudicacion.clone(),
            ]),
        ),
        initiation_type: "tender".to_owned(),
        language: "es".to_owned(),
        parties,
        buyer: OcdsBuyer {
            id: entity_id,
            name: entity_name,
        },
        tender,
        planning,
        awards: build_award(input, provider_id.as_deref())?,
        contracts: Vec::new(),
        bids: None,
    })
}

fn build_award(
    input: &RawSecopProcess,
    provider_id: Option<&str>,
) -> Result<Vec<OcdsAward>, AdapterError> {
    let Some(id) = optional_text(&[
        input.id_adjudicacion.clone(),
        input.id_de_adjudicacion.clone(),
    ]) else {
        return Ok(Vec::new());
    };

    if is_placeholder(&id) {
        return Ok(Vec::new());
    }

    let date = optional_text(&[
        input.fecha_de_adjudicacion.clone(),
        input.fecha_adjudicacion.clone(),
    ])
    .map(|value| normalize_date(&value, "fecha_de_adjudicacion"))
    .transpose()?;

    Ok(vec![OcdsAward {
        id,
        status: Some("active".to_owned()),
        description: optional_text(&[
            input.descripci_n_del_procedimiento.clone(),
            input.descripcion_del_procedimiento.clone(),
        ]),
        value: input
            .valor_total_adjudicacion
            .or(input.valor_de_adjudicacion)
            .map(cop_value),
        date,
        suppliers: provider_id
            .map(|id| vec![OcdsSupplier { id: id.to_owned() }])
            .unwrap_or_default(),
        items: build_item(input),
        documents: Vec::new(),
    }])
}

fn build_item(input: &RawSecopProcess) -> Vec<OcdsItem> {
    let Some(code) = optional_text(&[
        input.codigo_principal_de_categoria.clone(),
        input.codigo_de_categoria_principal.clone(),
        input.codigo_categoria_principal.clone(),
    ]) else {
        return Vec::new();
    };

    vec![OcdsItem {
        id: code.clone(),
        classification: OcdsClassification {
            scheme: "UNSPSC".to_owned(),
            id: code,
            description: optional_text(&[
                input.descripcion_categoria.clone(),
                input.descripci_n_categoria.clone(),
            ]),
        },
    }]
}

fn build_documents(input: &RawSecopProcess, process_id: &str) -> Vec<OcdsDocument> {
    let url = input
        .urlproceso
        .as_ref()
        .map(|url| url.as_str().to_owned())
        .or_else(|| input.url_proceso.clone());

    url.map(|url| OcdsDocument {
        id: format!("secop-process-{process_id}"),
        document_type: "tenderNotice".to_owned(),
        title: "URLProceso".to_owned(),
        description: None,
        format: "text/html".to_owned(),
        url,
        date_published: None,
    })
    .into_iter()
    .collect()
}

fn build_tender_milestones(input: &RawSecopProcess) -> Result<Vec<OcdsMilestone>, AdapterError> {
    let due_date = optional_text(&[input.fecha_de_apertura_de_respuesta.clone()])
        .map(|date| normalize_date(&date, "fecha_de_apertura_de_respuesta"))
        .transpose()?;
    let date_met = optional_text(&[input.fecha_de_apertura_efectiva.clone()])
        .map(|date| normalize_date(&date, "fecha_de_apertura_efectiva"))
        .transpose()?;

    if due_date.is_none() && date_met.is_none() {
        return Ok(Vec::new());
    }

    Ok(vec![OcdsMilestone {
        id: "tender-response-opening".to_owned(),
        title: "Apertura de respuestas".to_owned(),
        milestone_type: Some("assessment".to_owned()),
        due_date,
        date_met,
    }])
}

fn snapshot_release_id(process_id: &str) -> String {
    format!("secop-{process_id}-snapshot")
}

fn cop_value(amount: f64) -> OcdsValue {
    OcdsValue {
        amount,
        currency: "COP".to_owned(),
    }
}

fn tender_status(status: &str) -> Option<&str> {
    let status = status.to_lowercase();
    if status.contains("cancel") || status.contains("revoc") {
        Some("cancelled")
    } else if status.contains("desiert") || status.contains("no adjud") {
        Some("unsuccessful")
    } else if status.contains("borrador") {
        Some("planned")
    } else if status.contains("adjudic")
        || status.contains("contrat")
        || status.contains("termin")
        || status.contains("liquid")
        || status.contains("cerrad")
    {
        Some("complete")
    } else if status.contains("public")
        || status.contains("abiert")
        || status.contains("evalu")
        || status.contains("present")
        || status.contains("activo")
        || status.contains("seleccion")
    {
        Some("active")
    } else {
        None
    }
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

fn required_text(values: &[Option<String>], field: &str) -> Result<String, AdapterError> {
    optional_text(values).ok_or_else(|| AdapterError::MissingField(field.to_owned()))
}

fn optional_text(values: &[Option<String>]) -> Option<String> {
    values.iter().find_map(|value| {
        value.as_ref().and_then(|value| {
            let value = value.trim();
            if value.is_empty() || is_placeholder(value) {
                None
            } else {
                Some(value.to_owned())
            }
        })
    })
}

fn optional_amount(input: &RawSecopProcess) -> Option<f64> {
    input.precio_base.or(input.valor_estimado)
}

fn is_placeholder(value: &str) -> bool {
    matches!(
        value.trim().to_lowercase().as_str(),
        "no definido"
            | "no adjudicado"
            | "no aplica"
            | "no disponible"
            | "confidencial"
            | "confidential"
            | "n/a"
            | "na"
            | "null"
            | "none"
            | "0"
    )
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

fn input_has_any(values: &[Option<String>]) -> bool {
    optional_text(values).is_some()
}

fn release_tags(has_planning: bool, has_award: bool) -> Vec<String> {
    let mut tags = Vec::new();
    if has_planning {
        tags.push("planning".to_owned());
    }
    tags.push("tender".to_owned());
    if has_award {
        tags.push("award".to_owned());
    }
    tags
}
