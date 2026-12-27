use domain::{
    OcdsAmendment, OcdsAward, OcdsContract, OcdsIdentifier, OcdsImplementation, OcdsParty,
    OcdsRelease, OcdsSupplier, RawSecopAmendment, RawSecopContract,
};

use crate::adapt_process::AdapterError;
use crate::quality::QualityEngine;

use super::ProcessRelations;
use super::documents::{DocumentStage, build_document, classify_document, related_documents};
use super::helpers::first_text;
use super::milestones::{build_contract_milestones, build_contract_period, build_milestone};
use super::normalization::{clean, normalize_optional_date, secop_value};
use super::payments::build_transactions;

type ContractSupplier = (String, String, String, String);

fn resolve_contract_award_id(
    release: &mut OcdsRelease,
    contract: &RawSecopContract,
) -> Option<String> {
    let explicit_award_id = first_text(&[
        contract.id_adjudicacion.as_deref(),
        contract.id_de_adjudicacion.as_deref(),
    ]);

    if let Some(id) = explicit_award_id {
        if !release.awards.iter().any(|award| award.id == id) {
            release.awards.push(OcdsAward {
                id: id.clone(),
                status: Some("active".to_owned()),
                description: None,
                value: None,
                date: None,
                suppliers: Vec::new(),
                items: Vec::new(),
                documents: Vec::new(),
            });
        }
        return Some(id);
    }

    release.awards.first().map(|award| award.id.clone())
}

fn contract_supplier(contract: &RawSecopContract) -> Option<ContractSupplier> {
    let name = clean(contract.proveedor_adjudicado.as_deref())?.to_owned();
    let (scheme, identifier) =
        if let Some(document) = clean(contract.documento_proveedor.as_deref()) {
            ("CO-NIT", document.to_owned())
        } else {
            let code = clean(contract.codigo_proveedor.as_deref())?;
            ("SECOP", code.to_owned())
        };

    Some((
        format!("CO-PROVIDER-{identifier}"),
        name,
        scheme.to_owned(),
        identifier,
    ))
}

fn contract_status(status: Option<&str>) -> Option<String> {
    let status = status?.trim().to_lowercase();
    if status.contains("cancel") {
        Some("cancelled".to_owned())
    } else if status.contains("pend") {
        Some("pending".to_owned())
    } else if status.contains("liquid")
        || status.contains("termin")
        || status.contains("finaliz")
        || status.contains("complet")
    {
        Some("complete".to_owned())
    } else if status.contains("ejec") || status.contains("activ") || status.contains("suspend") {
        Some("active".to_owned())
    } else {
        None
    }
}

fn add_supplier_party(release: &mut OcdsRelease, supplier: &ContractSupplier) {
    let (id, name, scheme, identifier) = supplier;
    if let Some(party) = release.parties.iter_mut().find(|party| party.id == *id) {
        if !party.roles.iter().any(|role| role == "supplier") {
            party.roles.push("supplier".to_owned());
        }
        return;
    }

    release.parties.push(OcdsParty {
        id: id.clone(),
        name: name.clone(),
        identifier: OcdsIdentifier {
            scheme: scheme.clone(),
            id: identifier.clone(),
        },
        roles: vec!["supplier".to_owned()],
    });
}

fn add_award_supplier(release: &mut OcdsRelease, award_id: &str, supplier_id: &str) {
    let Some(award) = release.awards.iter_mut().find(|award| award.id == award_id) else {
        return;
    };
    if !award
        .suppliers
        .iter()
        .any(|supplier| supplier.id == supplier_id)
    {
        award.suppliers.push(OcdsSupplier {
            id: supplier_id.to_owned(),
        });
    }
}

pub(super) fn enrich_contracts(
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
            && QualityEngine::contract_core_is_publishable(contract)
    }) {
        let Some(contract_id) = clean(raw_contract.id_contrato.as_deref()) else {
            continue;
        };

        let Some(award_id) = resolve_contract_award_id(release, raw_contract) else {
            continue;
        };

        if let Some(supplier) = contract_supplier(raw_contract) {
            add_supplier_party(release, &supplier);
            add_award_supplier(release, &award_id, &supplier.0);
        }

        let amendments = relations
            .amendments
            .iter()
            .filter(|amendment| {
                amendment
                    .id_contrato
                    .as_deref()
                    .map(str::trim)
                    .is_some_and(|id| id == contract_id)
                    && QualityEngine::amendment_is_publishable(amendment)
            })
            .map(build_amendment)
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .flatten()
            .collect();

        let milestones = relations
            .executions
            .iter()
            .filter(|execution| {
                execution
                    .identificadorcontrato
                    .as_deref()
                    .map(str::trim)
                    .is_some_and(|id| id == contract_id)
                    && QualityEngine::execution_is_publishable(execution)
            })
            .enumerate()
            .map(|(index, execution)| build_milestone(contract_id, index, execution))
            .collect::<Result<Vec<_>, _>>()?;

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

        let date_signed = normalize_optional_date(raw_contract.fecha_de_firma.as_deref())?;
        let contract_milestones = build_contract_milestones(date_signed.as_deref());
        let transactions = build_transactions(raw_contract, &relations.payments)?;

        release.contracts.push(OcdsContract {
            id: contract_id.to_owned(),
            status: contract_status(raw_contract.estado_contrato.as_deref()),
            award_id,
            date_signed,
            period: build_contract_period(raw_contract)?,
            value: raw_contract.valor_del_contrato.map(secop_value),
            milestones: contract_milestones,
            amendments,
            documents,
            implementation: (!milestones.is_empty()
                || !implementation_documents.is_empty()
                || !transactions.is_empty())
            .then_some(OcdsImplementation {
                milestones,
                documents: implementation_documents,
                transactions,
            }),
        });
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
