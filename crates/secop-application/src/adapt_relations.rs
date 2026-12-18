use std::collections::HashSet;

use secop_domain::{
    OcdsAmendment, OcdsContract, OcdsContractPeriod, OcdsDocument, OcdsIdentifier,
    OcdsImplementation, OcdsParty, OcdsRelease, OcdsSupplier, RawSecopAmendment, RawSecopContract,
    RawSecopDocument, RawSecopProcess, RawSecopTenderer, RawSecopUrl,
};

use crate::adapt_process::{AdapterError, adapt_process};

#[derive(Debug, Default)]
pub struct ProcessRelations {
    pub tenderers: Vec<RawSecopTenderer>,
    pub contracts: Vec<RawSecopContract>,
    pub amendments: Vec<RawSecopAmendment>,
    pub documents: Vec<RawSecopDocument>,
}

/// Enriches one process release with related SECOP rows already fetched in batch.
///
/// This function only uses verified relationships: process IDs for tenderers and
/// documents, contract IDs for amendments, and the contract's process reference
/// for contracts. Missing relationships remain absent rather than being inferred.
pub fn adapt_process_with_relations(
    process: &RawSecopProcess,
    relations: &ProcessRelations,
) -> Result<OcdsRelease, AdapterError> {
    let mut release = adapt_process(process)?;
    let process_id = required_process_id(process)?;
    let portfolio_id = first_text(&[
        process.id_del_portafolio.as_deref(),
        process.id_portafolio.as_deref(),
    ]);

    enrich_tenderers(&mut release, &process_id, relations);
    enrich_contracts(
        &mut release,
        &process_id,
        portfolio_id.as_deref(),
        relations,
    )?;
    attach_process_documents(
        &mut release,
        &process_id,
        portfolio_id.as_deref(),
        relations,
    )?;

    Ok(release)
}

fn enrich_tenderers(release: &mut OcdsRelease, process_id: &str, relations: &ProcessRelations) {
    let mut seen = HashSet::new();
    for tenderer in relations.tenderers.iter().filter(|row| {
        row.id_procedimiento
            .as_deref()
            .map(str::trim)
            .is_some_and(|id| id == process_id)
    }) {
        let Some((provider_id, provider_name, scheme, identifier)) = tenderer_identity(tenderer)
        else {
            continue;
        };

        if !seen.insert(provider_id.clone()) {
            continue;
        }

        release.tender.tenderers.push(OcdsSupplier {
            id: provider_id.clone(),
        });
        if !release.parties.iter().any(|party| party.id == provider_id) {
            release.parties.push(OcdsParty {
                id: provider_id,
                name: provider_name,
                identifier: OcdsIdentifier {
                    scheme,
                    id: identifier,
                },
                roles: vec!["tenderer".to_owned()],
            });
        }
    }

    if !release.tender.tenderers.is_empty() {
        release.tender.number_of_tenderers = Some(
            release
                .tender
                .tenderers
                .len()
                .try_into()
                .unwrap_or(u64::MAX),
        );
    }
}

fn enrich_contracts(
    release: &mut OcdsRelease,
    process_id: &str,
    portfolio_id: Option<&str>,
    relations: &ProcessRelations,
) -> Result<(), AdapterError> {
    for raw_contract in relations.contracts.iter().filter(|contract| {
        contract
            .proceso_de_compra
            .as_deref()
            .map(str::trim)
            .is_some_and(|id| id == process_id || Some(id) == portfolio_id)
    }) {
        let Some(contract_id) = clean(raw_contract.id_contrato.as_deref()) else {
            continue;
        };

        let amendments = relations
            .amendments
            .iter()
            .filter(|amendment| {
                amendment
                    .id_contrato
                    .as_deref()
                    .map(str::trim)
                    .is_some_and(|id| id == contract_id)
            })
            .map(build_amendment)
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .flatten()
            .collect();

        let mut documents = Vec::new();
        let mut implementation_documents = Vec::new();
        for document in related_documents(&relations.documents, None, Some(contract_id)) {
            match classify_document(document) {
                DocumentStage::Implementation => {
                    if let Some(document) = build_document(document)? {
                        implementation_documents.push(document);
                    }
                }
                _ => {
                    if let Some(document) = build_document(document)? {
                        documents.push(document);
                    }
                }
            }
        }

        release.contracts.push(OcdsContract {
            id: contract_id.to_owned(),
            award_id: None,
            date_signed: normalize_optional_date(raw_contract.fecha_de_firma.as_deref())?,
            period: build_contract_period(raw_contract)?,
            value: raw_contract
                .valor_del_contrato
                .map(|amount| secop_value(amount)),
            amendments,
            documents,
            implementation: (!implementation_documents.is_empty()).then_some(OcdsImplementation {
                documents: implementation_documents,
            }),
        });
    }

    Ok(())
}

fn attach_process_documents(
    release: &mut OcdsRelease,
    process_id: &str,
    portfolio_id: Option<&str>,
    relations: &ProcessRelations,
) -> Result<(), AdapterError> {
    let contract_count = release.contracts.len();
    let process_documents =
        related_documents(&relations.documents, Some((process_id, portfolio_id)), None);

    for raw_document in process_documents {
        let stage = classify_document(raw_document);
        let Some(document) = build_document(raw_document)? else {
            continue;
        };

        match stage {
            DocumentStage::Planning => {
                if let Some(planning) = release.planning.as_mut() {
                    planning.documents.push(document);
                } else {
                    release.tender.documents.push(document);
                }
            }
            DocumentStage::Award if !release.awards.is_empty() => {
                release.awards[0].documents.push(document);
            }
            DocumentStage::Implementation if contract_count == 1 => {
                if let Some(implementation) = release.contracts[0].implementation.as_mut() {
                    implementation.documents.push(document);
                } else {
                    release.contracts[0].implementation = Some(OcdsImplementation {
                        documents: vec![document],
                    });
                }
            }
            _ => release.tender.documents.push(document),
        }
    }

    Ok(())
}

fn build_amendment(raw: &RawSecopAmendment) -> Result<Option<OcdsAmendment>, AdapterError> {
    let Some(id) = clean(
        raw.identificador_modificacion
            .as_deref()
            .or(raw.identificador.as_deref()),
    ) else {
        return Ok(None);
    };

    Ok(Some(OcdsAmendment {
        id: id.to_owned(),
        date: normalize_optional_date(
            raw.fecha_de_aprobacion
                .as_deref()
                .or(raw.fecha_version.as_deref())
                .or(raw.fecharegistro.as_deref())
                .or(raw.fecha_de_carga.as_deref()),
        )?,
        rationale: clean(raw.tipo.as_deref()).map(str::to_owned),
        description: clean(raw.descripcion.as_deref()).map(str::to_owned),
    }))
}

fn build_contract_period(
    contract: &RawSecopContract,
) -> Result<Option<OcdsContractPeriod>, AdapterError> {
    let start_date = normalize_optional_date(contract.fecha_de_inicio_del_contrato.as_deref())?;
    let end_date = normalize_optional_date(contract.fecha_de_fin_del_contrato.as_deref())?;

    if start_date.is_none() && end_date.is_none() {
        Ok(None)
    } else {
        Ok(Some(OcdsContractPeriod {
            start_date,
            end_date,
        }))
    }
}

fn build_document(raw: &RawSecopDocument) -> Result<Option<OcdsDocument>, AdapterError> {
    let Some(url) = raw
        .url_descarga_documento
        .as_ref()
        .map(RawSecopUrl::as_str)
        .and_then(|url| clean(Some(url)))
    else {
        return Ok(None);
    };
    let id = clean(raw.id_documento.as_deref())
        .map(str::to_owned)
        .unwrap_or_else(|| {
            format!(
                "secop-document-{}-{}",
                raw.proceso.as_deref().unwrap_or("unknown"),
                raw.nombre_archivo.as_deref().unwrap_or("unnamed")
            )
        });
    let title = clean(raw.nombre_archivo.as_deref())
        .or_else(|| clean(raw.descripci_n.as_deref()))
        .unwrap_or("SECOP document")
        .to_owned();

    Ok(Some(OcdsDocument {
        id,
        document_type: document_type(raw),
        title,
        description: clean(raw.descripci_n.as_deref()).map(str::to_owned),
        format: document_format(raw.extensi_n.as_deref()),
        url: url.to_owned(),
        date_published: normalize_optional_date(raw.fecha_carga.as_deref())?,
    }))
}

fn related_documents<'a>(
    documents: &'a [RawSecopDocument],
    process: Option<(&str, Option<&str>)>,
    contract_id: Option<&str>,
) -> Vec<&'a RawSecopDocument> {
    documents
        .iter()
        .filter(|document| {
            if let Some(contract_id) = contract_id {
                return document
                    .n_mero_de_contrato
                    .as_deref()
                    .map(str::trim)
                    .is_some_and(|id| id == contract_id);
            }

            let Some((process_id, portfolio_id)) = process else {
                return false;
            };
            if document
                .n_mero_de_contrato
                .as_deref()
                .map(str::trim)
                .is_some_and(|id| !id.is_empty())
            {
                return false;
            }
            let Some(document_process) = document.proceso.as_deref().map(str::trim) else {
                return false;
            };
            document_process == process_id || Some(document_process) == portfolio_id
        })
        .collect()
}

#[derive(Debug, PartialEq, Eq)]
enum DocumentStage {
    Planning,
    Award,
    Implementation,
    Tender,
}

fn classify_document(document: &RawSecopDocument) -> DocumentStage {
    let haystack = format!(
        "{} {}",
        document.nombre_archivo.as_deref().unwrap_or_default(),
        document.descripci_n.as_deref().unwrap_or_default()
    )
    .to_lowercase();

    if contains_any(
        &haystack,
        &[
            "estudio previo",
            "estudios previos",
            "analisis del sector",
            "análisis del sector",
            "paa",
        ],
    ) {
        DocumentStage::Planning
    } else if contains_any(
        &haystack,
        &["evaluacion", "evaluación", "adjudicacion", "adjudicación"],
    ) {
        DocumentStage::Award
    } else if contains_any(
        &haystack,
        &[
            "ejecucion",
            "ejecución",
            "supervision",
            "supervisión",
            "liquidacion",
            "liquidación",
            "acta",
        ],
    ) {
        DocumentStage::Implementation
    } else {
        DocumentStage::Tender
    }
}

fn document_type(document: &RawSecopDocument) -> String {
    match classify_document(document) {
        DocumentStage::Planning => "planningDocuments",
        DocumentStage::Award => "evaluationReports",
        DocumentStage::Implementation => "contractImplementation",
        DocumentStage::Tender => "biddingDocuments",
    }
    .to_owned()
}

fn document_format(extension: Option<&str>) -> String {
    let extension = extension.unwrap_or_default().trim().to_lowercase();
    match extension.as_str() {
        "pdf" => "application/pdf",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xls" => "application/vnd.ms-excel",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "zip" => "application/zip",
        "" => "application/octet-stream",
        other => return format!("application/{other}"),
    }
    .to_owned()
}

fn tenderer_identity(tenderer: &RawSecopTenderer) -> Option<(String, String, String, String)> {
    let name = clean(tenderer.proveedor.as_deref())?.to_owned();
    let (scheme, identifier) = if let Some(code) = clean(tenderer.codigo_proveedor.as_deref()) {
        ("SECOP".to_owned(), code.to_owned())
    } else if let Some(nit) = clean(tenderer.nit_proveedor.as_deref()) {
        ("CO-NIT".to_owned(), nit.to_owned())
    } else {
        ("SECOP-NAME".to_owned(), name.clone())
    };

    Some((
        format!("CO-PROVIDER-{identifier}"),
        name,
        scheme,
        identifier,
    ))
}

fn required_process_id(process: &RawSecopProcess) -> Result<String, AdapterError> {
    clean(process.id_del_proceso.as_deref())
        .map(str::to_owned)
        .ok_or_else(|| AdapterError::MissingField("id_del_proceso".to_owned()))
}

fn first_text(values: &[Option<&str>]) -> Option<String> {
    values
        .iter()
        .find_map(|value| clean(*value).map(str::to_owned))
}

fn clean(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

fn normalize_optional_date(value: Option<&str>) -> Result<Option<String>, AdapterError> {
    let Some(value) = clean(value) else {
        return Ok(None);
    };
    if is_date_only(value) {
        return Ok(Some(format!("{value}T00:00:00.000Z")));
    }
    if let Some((_, time)) = value.split_once('T') {
        if time.ends_with('Z') || time.contains('+') || time.rfind('-').is_some() {
            return Ok(Some(value.to_owned()));
        }
        return Ok(Some(format!("{value}Z")));
    }
    Err(AdapterError::InvalidField {
        field: "related_date".to_owned(),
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

fn contains_any(value: &str, terms: &[&str]) -> bool {
    terms.iter().any(|term| value.contains(term))
}

fn secop_value(amount: f64) -> secop_domain::OcdsValue {
    secop_domain::OcdsValue {
        amount,
        currency: "COP".to_owned(),
    }
}
