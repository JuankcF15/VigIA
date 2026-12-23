use std::collections::HashSet;

use secop_domain::{
    OcdsAmendment, OcdsAward, OcdsBid, OcdsBidStatistic, OcdsBids, OcdsBudget, OcdsContract,
    OcdsContractPeriod, OcdsDocument, OcdsIdentifier, OcdsImplementation, OcdsMilestone, OcdsParty,
    OcdsPlanning, OcdsRelease, OcdsSupplier, RawSecopAmendment, RawSecopBid, RawSecopContract,
    RawSecopDocument, RawSecopExecution, RawSecopPaa, RawSecopProcess, RawSecopTenderer,
    RawSecopUrl,
};

use crate::adapt_process::{AdapterError, adapt_process};
use crate::quality::QualityEngine;

#[derive(Debug, Clone, Default)]
pub struct ProcessRelations {
    pub tenderers: Vec<RawSecopTenderer>,
    pub bids: Vec<RawSecopBid>,
    pub contracts: Vec<RawSecopContract>,
    pub amendments: Vec<RawSecopAmendment>,
    pub executions: Vec<RawSecopExecution>,
    pub paa: Vec<RawSecopPaa>,
    pub related_processes: Vec<RawSecopProcess>,
    pub documents: Vec<RawSecopDocument>,
}

/// Enriches one process release with related SECOP rows already fetched in batch.
///
/// This function only uses verified relationships: process IDs for tenderers,
/// documents and PAA items, portfolio-linked process versions for award
/// resolution, contract IDs for amendments and execution rows, and the
/// contract's process reference for contracts. Missing relationships remain
/// absent rather than being inferred.
pub fn adapt_process_with_relations(
    process: &RawSecopProcess,
    relations: &ProcessRelations,
) -> Result<OcdsRelease, AdapterError> {
    let process = process_with_related_award(process, &relations.related_processes);
    let mut release = adapt_process(&process)?;
    let process_id = required_process_id(&process)?;
    let portfolio_id = first_text(&[
        process.id_del_portafolio.as_deref(),
        process.id_portafolio.as_deref(),
    ]);
    let process_reference = first_text(&[
        process.referencia_del_proceso.as_deref(),
        process.referencia.as_deref(),
    ]);

    enrich_tenderers(&mut release, &process_id, relations);
    enrich_planning(
        &mut release,
        &process_id,
        portfolio_id.as_deref(),
        process_reference.as_deref(),
        relations,
    )?;
    enrich_bids(
        &mut release,
        &process_id,
        portfolio_id.as_deref(),
        relations,
    )?;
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
    refresh_release_tags(&mut release);

    Ok(release)
}

fn refresh_release_tags(release: &mut OcdsRelease) {
    let mut tags = Vec::new();
    if release.planning.is_some() {
        tags.push("planning".to_owned());
    }
    tags.push("tender".to_owned());
    if !release.awards.is_empty() {
        tags.push("award".to_owned());
    }
    if !release.contracts.is_empty() {
        tags.push("contract".to_owned());
    }
    if release
        .contracts
        .iter()
        .any(|contract| contract.implementation.is_some())
    {
        tags.push("implementation".to_owned());
    }
    release.tag = tags;
}

fn process_with_related_award(
    process: &RawSecopProcess,
    related_processes: &[RawSecopProcess],
) -> RawSecopProcess {
    if first_text(&[
        process.id_adjudicacion.as_deref(),
        process.id_de_adjudicacion.as_deref(),
    ])
    .is_some()
    {
        return process.clone();
    }

    let portfolio_id = first_text(&[
        process.id_del_portafolio.as_deref(),
        process.id_portafolio.as_deref(),
    ]);
    let process_id = clean(process.id_del_proceso.as_deref());
    let Some(source) = related_processes
        .iter()
        .filter(|candidate| {
            let same_portfolio = portfolio_id.as_deref().is_some_and(|portfolio_id| {
                first_text(&[
                    candidate.id_del_portafolio.as_deref(),
                    candidate.id_portafolio.as_deref(),
                ])
                .as_deref()
                    == Some(portfolio_id)
            });
            let same_process = process_id.is_some_and(|process_id| {
                clean(candidate.id_del_proceso.as_deref()) == Some(process_id)
            });
            same_portfolio || same_process
        })
        .filter(|candidate| {
            first_text(&[
                candidate.id_adjudicacion.as_deref(),
                candidate.id_de_adjudicacion.as_deref(),
            ])
            .is_some()
        })
        .max_by_key(|candidate| {
            first_text(&[
                candidate.fecha_de_adjudicacion.as_deref(),
                candidate.fecha_adjudicacion.as_deref(),
                candidate.fecha_de_publicacion_del.as_deref(),
                candidate.fecha_de_publicacion.as_deref(),
            ])
        })
    else {
        return process.clone();
    };

    let mut enriched = process.clone();
    enriched.id_adjudicacion = source.id_adjudicacion.clone();
    enriched.id_de_adjudicacion = source.id_de_adjudicacion.clone();
    enriched.fecha_de_adjudicacion = source.fecha_de_adjudicacion.clone();
    enriched.fecha_adjudicacion = source.fecha_adjudicacion.clone();
    enriched.valor_total_adjudicacion = source.valor_total_adjudicacion;
    enriched.valor_de_adjudicacion = source.valor_de_adjudicacion;
    enriched.proveedor_adjudicado = source.proveedor_adjudicado.clone();
    enriched.proveedor = source.proveedor.clone();
    enriched.nombre_proveedor = source.nombre_proveedor.clone();
    enriched.nombre_del_proveedor = source.nombre_del_proveedor.clone();
    enriched.documento_proveedor = source.documento_proveedor.clone();
    enriched.nit_proveedor = source.nit_proveedor.clone();
    enriched.nit_del_proveedor_adjudicado = source.nit_del_proveedor_adjudicado.clone();
    enriched.documento_del_proveedor = source.documento_del_proveedor.clone();
    enriched
}

fn enrich_planning(
    release: &mut OcdsRelease,
    process_id: &str,
    portfolio_id: Option<&str>,
    process_reference: Option<&str>,
    relations: &ProcessRelations,
) -> Result<(), AdapterError> {
    let Some(paa) = relations
        .paa
        .iter()
        .filter(|paa| {
            paa.procesos_relacionados
                .as_deref()
                .is_some_and(|references| {
                    contains_process_reference(
                        references,
                        process_id,
                        portfolio_id,
                        process_reference,
                    )
                })
        })
        .filter(|paa| {
            paa.valor_total_esperado.is_some() || paa.valor_esperado_de_presupuesto.is_some()
        })
        .max_by(|left, right| {
            left.version_del_paa
                .partial_cmp(&right.version_del_paa)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| left.fecha_version.cmp(&right.fecha_version))
        })
    else {
        return Ok(());
    };

    let rationale = clean(paa.descripcion.as_deref()).map(str::to_owned);
    let budget = paa
        .valor_total_esperado
        .or(paa.valor_esperado_de_presupuesto)
        .unwrap_or_default();
    let paa_id = first_text(&[paa.identificador_unico.as_deref(), paa.id.as_deref()])
        .unwrap_or_else(|| process_id.to_owned());
    let planning_budget = OcdsBudget {
        id: Some(paa_id.clone()),
        description: rationale.clone(),
        amount: secop_value(budget),
        project: None,
        project_id: None,
        uri: None,
    };
    let planning = release.planning.get_or_insert_with(|| OcdsPlanning {
        budget: planning_budget.clone(),
        rationale: None,
        documents: Vec::new(),
        milestones: Vec::new(),
    });
    planning.budget = planning_budget;
    planning.rationale = rationale;
    planning.milestones = paa_milestones(paa, &paa_id);
    Ok(())
}

fn paa_milestones(paa: &RawSecopPaa, paa_id: &str) -> Vec<OcdsMilestone> {
    [
        (
            "preProcurement",
            "Fecha estimada de inicio del proceso en PAA",
            paa.fecha_esperada_de_inicio.as_deref(),
            "start",
        ),
        (
            "preProcurement",
            "Fecha estimada de recepción del proceso en PAA",
            paa.fecha_esperada_de_recepcion.as_deref(),
            "reception",
        ),
    ]
    .into_iter()
    .filter_map(|(milestone_type, title, raw_date, suffix)| {
        let date = normalize_optional_date(raw_date).ok().flatten()?;
        Some(OcdsMilestone {
            id: format!("paa-{paa_id}-{suffix}"),
            title: title.to_owned(),
            milestone_type: Some(milestone_type.to_owned()),
            due_date: Some(date),
            date_met: None,
        })
    })
    .collect()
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

fn enrich_bids(
    release: &mut OcdsRelease,
    process_id: &str,
    portfolio_id: Option<&str>,
    relations: &ProcessRelations,
) -> Result<(), AdapterError> {
    let mut details = Vec::new();
    let mut seen = HashSet::new();

    for bid in relations.bids.iter().filter(|bid| {
        bid.id_del_proceso_de_compra
            .as_deref()
            .map(str::trim)
            .is_some_and(|id| id == process_id || Some(id) == portfolio_id)
            && QualityEngine::bid_is_publishable(bid, process_id, portfolio_id)
    }) {
        let Some(id) = clean(bid.identificador_de_la_oferta.as_deref()) else {
            continue;
        };
        if !seen.insert(id.to_owned()) {
            continue;
        }

        let tenderers = bid_tenderer(bid)
            .map(|id| vec![OcdsSupplier { id }])
            .unwrap_or_default();
        details.push(OcdsBid {
            id: id.to_owned(),
            submission_type: Some("bid".to_owned()),
            date: normalize_optional_date(bid.fecha_de_registro.as_deref())?,
            tenderers,
            value: bid.valor_de_la_oferta.map(secop_value),
        });
    }

    if details.is_empty() {
        return Ok(());
    }

    let bidder_count = details
        .iter()
        .flat_map(|bid| bid.tenderers.iter().map(|tenderer| tenderer.id.as_str()))
        .collect::<HashSet<_>>()
        .len();
    let mut statistics = vec![OcdsBidStatistic {
        id: "bids-count".to_owned(),
        measure: "bids".to_owned(),
        value: details.len() as f64,
    }];
    if bidder_count > 0 {
        statistics.push(OcdsBidStatistic {
            id: "bidders-count".to_owned(),
            measure: "bidders".to_owned(),
            value: bidder_count as f64,
        });
    }

    release.bids = Some(OcdsBids {
        details,
        statistics,
    });
    Ok(())
}

fn bid_tenderer(bid: &RawSecopBid) -> Option<String> {
    let identifier = clean(bid.c_digo_proveedor.as_deref())
        .or_else(|| clean(bid.nit_del_proveedor.as_deref()))
        .or_else(|| clean(bid.nombre_proveedor.as_deref()))?;
    Some(format!("CO-PROVIDER-{identifier}"))
}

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
                description: None,
                value: None,
                date: None,
                suppliers: Vec::new(),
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

        release.contracts.push(OcdsContract {
            id: contract_id.to_owned(),
            award_id,
            date_signed,
            period: build_contract_period(raw_contract)?,
            value: raw_contract.valor_del_contrato.map(secop_value),
            milestones: contract_milestones,
            amendments,
            documents,
            implementation: (!milestones.is_empty() || !implementation_documents.is_empty())
                .then_some(OcdsImplementation {
                    milestones,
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
                        milestones: Vec::new(),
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

fn build_milestone(
    contract_id: &str,
    index: usize,
    execution: &RawSecopExecution,
) -> Result<OcdsMilestone, AdapterError> {
    let due_date = normalize_optional_date(execution.fechadeentregaesperada.as_deref())?;
    let date_met = normalize_optional_date(execution.fechadeentregareal.as_deref())?;
    let title = first_text(&[
        execution.descripci_n.as_deref(),
        execution.nombreplan.as_deref(),
        execution.tipoejecucion.as_deref(),
    ])
    .unwrap_or_else(|| "Ejecución contractual".to_owned());

    Ok(OcdsMilestone {
        id: format!("{contract_id}-execution-{index}"),
        title,
        milestone_type: execution_milestone_type(execution),
        due_date,
        date_met,
    })
}

fn execution_milestone_type(execution: &RawSecopExecution) -> Option<String> {
    let haystack = format!(
        "{} {} {}",
        execution.tipoejecucion.as_deref().unwrap_or_default(),
        execution.nombreplan.as_deref().unwrap_or_default(),
        execution.descripci_n.as_deref().unwrap_or_default()
    )
    .to_lowercase();

    if contains_any(&haystack, &["entrega", "recib", "suministro"]) {
        Some("delivery".to_owned())
    } else if contains_any(&haystack, &["informe", "report", "supervisi"]) {
        Some("reporting".to_owned())
    } else if contains_any(&haystack, &["pago", "pagad", "factur"]) {
        Some("payment".to_owned())
    } else {
        None
    }
}

fn build_contract_milestones(date_signed: Option<&str>) -> Vec<OcdsMilestone> {
    date_signed
        .map(|date| OcdsMilestone {
            id: "contract-signature".to_owned(),
            title: "Firma del contrato".to_owned(),
            milestone_type: Some("approval".to_owned()),
            due_date: None,
            date_met: Some(date.to_owned()),
        })
        .into_iter()
        .collect()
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
    value.map(str::trim).filter(|value| {
        !value.is_empty()
            && !matches!(
                value.to_ascii_lowercase().as_str(),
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
    })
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

fn contains_process_reference(
    value: &str,
    process_id: &str,
    portfolio_id: Option<&str>,
    process_reference: Option<&str>,
) -> bool {
    let value = value.trim();
    if value.is_empty() {
        return false;
    }
    if value.contains(process_id)
        || portfolio_id.is_some_and(|portfolio_id| value.contains(portfolio_id))
        || process_reference.is_some_and(|reference| {
            let reference = reference.trim();
            !reference.is_empty() && value.contains(reference)
        })
    {
        return true;
    }

    value
        .split(|character: char| {
            character == ',' || character == ';' || character == '|' || character.is_whitespace()
        })
        .map(str::trim)
        .filter(|reference| !reference.is_empty())
        .any(|reference| reference == process_id || portfolio_id == Some(reference))
}

fn contains_any(value: &str, candidates: &[&str]) -> bool {
    candidates.iter().any(|term| value.contains(term))
}

fn secop_value(amount: f64) -> secop_domain::OcdsValue {
    secop_domain::OcdsValue {
        amount,
        currency: "COP".to_owned(),
    }
}
