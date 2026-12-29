use serde_json::json;

use crate::import_processes::import_and_persist_process_by_code_with_relations_in_batch;
use crate::ports::{
    AmendmentSource, BidSource, ContractSource, DocumentSource, ExecutionSource, ImportRepository,
    PaaSource, PaymentSource, PopulationRepository, ProcessSource, TendererSource,
};

use super::errors::PopulationImportError;
use super::register::register_evaluation_population;
use super::types::{
    PopulationImportReceipt, PopulationImportStatus, PopulationManifest,
    PopulationMemberImportReceipt,
};

pub async fn import_evaluation_population<S, R, P>(
    source: &S,
    import_repository: &R,
    population_repository: &P,
    population: PopulationManifest,
) -> Result<PopulationImportReceipt, PopulationImportError>
where
    S: ProcessSource
        + BidSource
        + ContractSource
        + TendererSource
        + AmendmentSource
        + ExecutionSource
        + PaymentSource
        + PaaSource
        + DocumentSource
        + Sync,
    R: ImportRepository + ?Sized,
    P: PopulationRepository + ?Sized,
{
    let registered = register_evaluation_population(population_repository, population.clone())
        .await
        .map_err(PopulationImportError::Registration)?;
    let import_batch_id = import_repository
        .create_import_batch(Some(registered.population_id), "population-import")
        .await
        .map_err(PopulationImportError::Batch)?;

    let mut members = population.members;
    members.sort_by(|left, right| left.process_id.cmp(&right.process_id));

    let mut statuses = Vec::with_capacity(members.len());
    for member in members {
        population_repository
            .update_population_member_import_status(
                registered.population_id,
                &member.process_id,
                PopulationImportStatus::Pending.as_str(),
                None,
                None,
                json!({}),
            )
            .await
            .map_err(|source| PopulationImportError::MemberStatus {
                process_id: member.process_id.clone(),
                source,
            })?;

        let result = import_and_persist_process_by_code_with_relations_in_batch(
            source,
            import_repository,
            &member.process_id,
            import_batch_id,
        )
        .await;

        let (status, import_id, error, quality_status, metadata) = match result {
            Ok(persisted) if persisted.import.imported_rows == 0 => (
                PopulationImportStatus::Rejected,
                Some(persisted.receipt.import_id),
                Some("process produced no imported rows".to_owned()),
                Some("rejected"),
                json!({"import_id": persisted.receipt.import_id}),
            ),
            Ok(persisted)
                if !persisted.import.rejections.is_empty()
                    || !persisted.import.quarantine.is_empty()
                    || !persisted.import.relation_errors.is_empty() =>
            {
                let mut reasons = persisted.import.relation_errors.clone();
                if !persisted.import.rejections.is_empty() {
                    reasons.push(format!(
                        "{} rejection(s)",
                        persisted.import.rejections.len()
                    ));
                }
                if !persisted.import.quarantine.is_empty() {
                    reasons.push(format!(
                        "{} quality record(s) quarantined",
                        persisted.import.quarantine.len()
                    ));
                }
                (
                    PopulationImportStatus::Partial,
                    Some(persisted.receipt.import_id),
                    Some(reasons.join("; ")),
                    Some("partial"),
                    json!({
                        "import_id": persisted.receipt.import_id,
                        "relation_errors": persisted.import.relation_errors,
                    }),
                )
            }
            Ok(persisted) => (
                PopulationImportStatus::Imported,
                Some(persisted.receipt.import_id),
                None,
                Some("passed"),
                json!({"import_id": persisted.receipt.import_id}),
            ),
            Err(error) => (
                PopulationImportStatus::Failed,
                None,
                Some(error.to_string()),
                Some("failed"),
                json!({"import_id": null}),
            ),
        };

        population_repository
            .update_population_member_import_status(
                registered.population_id,
                &member.process_id,
                status.as_str(),
                quality_status,
                error.as_deref(),
                metadata,
            )
            .await
            .map_err(|source| PopulationImportError::MemberStatus {
                process_id: member.process_id.clone(),
                source,
            })?;

        statuses.push(PopulationMemberImportReceipt {
            process_id: member.process_id,
            status,
            import_id,
            error,
        });
    }

    let batch_status = if statuses.iter().any(|item| {
        matches!(
            item.status,
            PopulationImportStatus::Partial
                | PopulationImportStatus::Failed
                | PopulationImportStatus::Rejected
        )
    }) {
        "completed_with_issues"
    } else {
        "completed"
    };
    import_repository
        .complete_import_batch(import_batch_id, batch_status)
        .await
        .map_err(PopulationImportError::Batch)?;

    Ok(PopulationImportReceipt {
        population_id: registered.population_id,
        import_batch_id,
        total_members: statuses.len(),
        imported_members: statuses
            .iter()
            .filter(|item| item.status == PopulationImportStatus::Imported)
            .count(),
        partial_members: statuses
            .iter()
            .filter(|item| item.status == PopulationImportStatus::Partial)
            .count(),
        failed_members: statuses
            .iter()
            .filter(|item| item.status == PopulationImportStatus::Failed)
            .count(),
        rejected_members: statuses
            .iter()
            .filter(|item| item.status == PopulationImportStatus::Rejected)
            .count(),
        statuses,
    })
}
