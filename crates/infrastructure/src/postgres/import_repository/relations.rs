use application::{ProcessRelations, StorageError};
use domain::RawSecopProcess;
use serde::Serialize;
use serde_json::Value;
use sqlx::{Postgres, Transaction};

use crate::postgres::helpers::{is_placeholder, row_key};
use crate::postgres::{PostgresRepository, SOURCE};

pub(super) async fn persist_relations(
    tx: &mut Transaction<'_, Postgres>,
    import_id: i64,
    relations: &ProcessRelations,
) -> Result<usize, StorageError> {
    let mut count = 0;

    for (index, row) in relations.related_processes.iter().enumerate() {
        let key = row_key(row.id_del_proceso.as_deref(), index);
        count += persist_relation(
            tx,
            import_id,
            "related-processes",
            key.as_str(),
            row,
            row.id_del_proceso.as_deref(),
            None,
        )
        .await?;
    }
    for (index, row) in relations.bids.iter().enumerate() {
        let key = row_key(row.identificador_de_la_oferta.as_deref(), index);
        count += persist_relation(
            tx,
            import_id,
            "bids",
            key.as_str(),
            row,
            row.id_del_proceso_de_compra.as_deref(),
            None,
        )
        .await?;
    }
    for (index, row) in relations.contracts.iter().enumerate() {
        let key = row_key(row.id_contrato.as_deref(), index);
        let raw_id = persist_relation(
            tx,
            import_id,
            "contracts",
            key.as_str(),
            row,
            row.proceso_de_compra.as_deref(),
            row.id_contrato.as_deref(),
        )
        .await?;
        count += raw_id;
    }
    for (index, row) in relations.tenderers.iter().enumerate() {
        let key = row_key(
            row.codigo_proveedor
                .as_deref()
                .or(row.nit_proveedor.as_deref()),
            index,
        );
        count += persist_relation(
            tx,
            import_id,
            "tenderers",
            key.as_str(),
            row,
            row.id_procedimiento.as_deref(),
            None,
        )
        .await?;
    }
    for (index, row) in relations.amendments.iter().enumerate() {
        let key = row_key(
            row.identificador_modificacion
                .as_deref()
                .or(row.identificador.as_deref()),
            index,
        );
        count += persist_relation(
            tx,
            import_id,
            "amendments",
            key.as_str(),
            row,
            None,
            row.id_contrato.as_deref(),
        )
        .await?;
    }
    for (index, row) in relations.executions.iter().enumerate() {
        let key = row_key(row.identificadorcontrato.as_deref(), index);
        count += persist_relation(
            tx,
            import_id,
            "execution",
            key.as_str(),
            row,
            None,
            row.identificadorcontrato.as_deref(),
        )
        .await?;
    }
    for (index, row) in relations.paa.iter().enumerate() {
        let key = row_key(
            row.identificador_unico.as_deref().or(row.id.as_deref()),
            index,
        );
        count += persist_relation(
            tx,
            import_id,
            "paa",
            key.as_str(),
            row,
            row.procesos_relacionados.as_deref(),
            None,
        )
        .await?;
    }
    for (index, row) in relations.documents.iter().enumerate() {
        let key = row_key(row.id_documento.as_deref(), index);
        let raw_id = persist_relation(
            tx,
            import_id,
            "documents",
            key.as_str(),
            row,
            row.proceso.as_deref(),
            row.n_mero_de_contrato.as_deref(),
        )
        .await?;
        PostgresRepository::insert_document(tx, import_id, row).await?;
        count += raw_id;
    }

    Ok(count)
}

pub(super) async fn persist_entity_links(
    tx: &mut Transaction<'_, Postgres>,
    import_id: i64,
    processes: &[RawSecopProcess],
    relations: &ProcessRelations,
) -> Result<(), StorageError> {
    for (index, bid) in relations.bids.iter().enumerate() {
        if let Some(process_ref) = bid
            .id_del_proceso_de_compra
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            persist_entity_link(
                tx,
                import_id,
                "bid",
                row_key(bid.identificador_de_la_oferta.as_deref(), index).as_str(),
                "process",
                process_ref,
                "bid_process",
                process_reference_is_known(processes, process_ref),
                serde_json::json!({"field": "id_del_proceso_de_compra"}),
            )
            .await?;
        }
    }

    for (index, contract) in relations.contracts.iter().enumerate() {
        let contract_key = row_key(contract.id_contrato.as_deref(), index);
        if let Some(process_ref) = contract
            .proceso_de_compra
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            persist_entity_link(
                tx,
                import_id,
                "contract",
                &contract_key,
                "process",
                process_ref,
                "contract_process",
                process_reference_is_known(processes, process_ref),
                serde_json::json!({"field": "proceso_de_compra"}),
            )
            .await?;
        }
        if let Some(award_id) = contract
            .id_adjudicacion
            .as_deref()
            .or(contract.id_de_adjudicacion.as_deref())
            .map(str::trim)
            .filter(|value| !value.is_empty() && !is_placeholder(value))
        {
            persist_entity_link(
                tx,
                import_id,
                "contract",
                &contract_key,
                "award",
                award_id,
                "contract_award",
                true,
                serde_json::json!({"field": "id_adjudicacion"}),
            )
            .await?;
        }
        if let Some(provider_id) = contract
            .documento_proveedor
            .as_deref()
            .or(contract.codigo_proveedor.as_deref())
            .map(str::trim)
            .filter(|value| !value.is_empty() && !is_placeholder(value))
        {
            persist_entity_link(
                tx,
                import_id,
                "contract",
                &contract_key,
                "supplier",
                provider_id,
                "contract_supplier",
                true,
                serde_json::json!({"field": "documento_proveedor"}),
            )
            .await?;
        }
    }

    for (index, tenderer) in relations.tenderers.iter().enumerate() {
        if let Some(process_ref) = tenderer
            .id_procedimiento
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            persist_entity_link(
                tx,
                import_id,
                "tenderer",
                row_key(
                    tenderer
                        .codigo_proveedor
                        .as_deref()
                        .or(tenderer.nit_proveedor.as_deref()),
                    index,
                )
                .as_str(),
                "process",
                process_ref,
                "tenderer_process",
                process_reference_is_known(processes, process_ref),
                serde_json::json!({"field": "id_procedimiento"}),
            )
            .await?;
        }
    }

    for (index, amendment) in relations.amendments.iter().enumerate() {
        if let Some(contract_id) = amendment
            .id_contrato
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            persist_entity_link(
                tx,
                import_id,
                "amendment",
                row_key(
                    amendment
                        .identificador_modificacion
                        .as_deref()
                        .or(amendment.identificador.as_deref()),
                    index,
                )
                .as_str(),
                "contract",
                contract_id,
                "amendment_contract",
                true,
                serde_json::json!({"field": "id_contrato"}),
            )
            .await?;
        }
    }

    for (index, execution) in relations.executions.iter().enumerate() {
        if let Some(contract_id) = execution
            .identificadorcontrato
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            persist_entity_link(
                tx,
                import_id,
                "execution",
                row_key(execution.identificadorcontrato.as_deref(), index).as_str(),
                "contract",
                contract_id,
                "execution_contract",
                true,
                serde_json::json!({"field": "identificadorcontrato"}),
            )
            .await?;
        }
    }

    for (index, paa) in relations.paa.iter().enumerate() {
        let Some(reference_text) = paa
            .procesos_relacionados
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        else {
            continue;
        };
        let paa_key = row_key(
            paa.identificador_unico.as_deref().or(paa.id.as_deref()),
            index,
        );
        let matched_process = processes.iter().find(|process| {
            process_reference_values(process)
                .into_iter()
                .flatten()
                .any(|value| reference_text.contains(value))
        });
        let target = matched_process
            .and_then(|process| process.id_del_proceso.as_deref())
            .unwrap_or(reference_text);
        persist_entity_link(
            tx,
            import_id,
            "paa",
            &paa_key,
            "process",
            target,
            "paa_process",
            matched_process.is_some(),
            serde_json::json!({"field": "procesos_relacionados", "raw": reference_text}),
        )
        .await?;
    }

    for (index, document) in relations.documents.iter().enumerate() {
        let document_key = row_key(document.id_documento.as_deref(), index);
        if let Some(process_id) = document
            .proceso
            .as_deref()
            .filter(|value| !value.trim().is_empty())
        {
            persist_entity_link(
                tx,
                import_id,
                "document",
                &document_key,
                "process",
                process_id.trim(),
                "document_process",
                process_reference_is_known(processes, process_id),
                serde_json::json!({"field": "proceso"}),
            )
            .await?;
        }
        if let Some(contract_id) = document
            .n_mero_de_contrato
            .as_deref()
            .filter(|value| !value.trim().is_empty())
        {
            persist_entity_link(
                tx,
                import_id,
                "document",
                &document_key,
                "contract",
                contract_id.trim(),
                "document_contract",
                true,
                serde_json::json!({"field": "n_mero_de_contrato"}),
            )
            .await?;
        }
    }

    Ok(())
}

async fn persist_entity_link(
    tx: &mut Transaction<'_, Postgres>,
    import_id: i64,
    from_entity_type: &str,
    from_entity_key: &str,
    to_entity_type: &str,
    to_entity_key: &str,
    relation_type: &str,
    resolved: bool,
    evidence: Value,
) -> Result<(), StorageError> {
    sqlx::query(
        r#"
        INSERT INTO entity_links
            (source, from_entity_type, from_entity_key, to_entity_type,
             to_entity_key, relation_type, import_run_id, resolution_status, evidence)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        ON CONFLICT (
            source, from_entity_type, from_entity_key, to_entity_type,
            to_entity_key, relation_type, import_run_id
        ) DO NOTHING
        "#,
    )
    .bind(SOURCE)
    .bind(from_entity_type)
    .bind(from_entity_key)
    .bind(to_entity_type)
    .bind(to_entity_key)
    .bind(relation_type)
    .bind(import_id)
    .bind(if resolved { "resolved" } else { "unresolved" })
    .bind(evidence)
    .execute(&mut **tx)
    .await
    .map_err(|error| StorageError::new(format!("failed to persist entity link: {error}")))?;
    Ok(())
}

fn process_reference_is_known(processes: &[RawSecopProcess], reference: &str) -> bool {
    processes.iter().any(|process| {
        process_reference_values(process)
            .into_iter()
            .flatten()
            .any(|value| value == reference.trim())
    })
}

fn process_reference_values(process: &RawSecopProcess) -> [Option<&str>; 5] {
    [
        process.id_del_proceso.as_deref(),
        process.id_del_portafolio.as_deref(),
        process.id_portafolio.as_deref(),
        process.referencia_del_proceso.as_deref(),
        process.referencia.as_deref(),
    ]
}

async fn persist_relation<T: Serialize>(
    tx: &mut Transaction<'_, Postgres>,
    import_id: i64,
    dataset_id: &str,
    entity_key: &str,
    record: &T,
    process_id: Option<&str>,
    contract_id: Option<&str>,
) -> Result<usize, StorageError> {
    let raw_id =
        PostgresRepository::insert_raw(tx, import_id, dataset_id, entity_key, record).await?;
    PostgresRepository::insert_normalized(
        tx,
        import_id,
        dataset_id,
        entity_key,
        process_id,
        contract_id,
        raw_id,
        record,
    )
    .await?;
    Ok(1)
}
