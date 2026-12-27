use domain::{OcdsDocument, OcdsImplementation, OcdsRelease, RawSecopDocument, RawSecopUrl};

use crate::adapt_process::AdapterError;

use super::ProcessRelations;
use super::normalization::{clean, contains_any, normalize_optional_date};

pub(super) fn attach_process_documents(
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
                        milestones: Vec::new(),
                        documents: vec![document],
                        transactions: Vec::new(),
                    });
                }
            }
            _ => release.tender.documents.push(document),
        }
    }

    Ok(())
}

pub(super) fn build_document(raw: &RawSecopDocument) -> Result<Option<OcdsDocument>, AdapterError> {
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

pub(super) fn related_documents<'a>(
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
pub(super) enum DocumentStage {
    Planning,
    Award,
    Implementation,
    Tender,
}

pub(super) fn classify_document(document: &RawSecopDocument) -> DocumentStage {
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
