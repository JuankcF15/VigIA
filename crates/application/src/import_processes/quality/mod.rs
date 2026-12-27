mod amendments;
mod bids;
mod contracts;
mod execution;
mod issue;
mod normalization;
mod paa;
mod payments;
mod process;
mod relations;

use std::collections::HashSet;

use domain::{
    RawSecopAmendment, RawSecopBid, RawSecopContract, RawSecopExecution, RawSecopPaa,
    RawSecopProcess,
};

use crate::adapt_relations::ProcessRelations;

pub use issue::{QualityDisposition, QualityIssue, QualityRecord, QualityReport, QualitySeverity};
pub use normalization::DateQuality;

#[derive(Debug, Clone, Default)]
pub struct QualityEngine;

impl QualityEngine {
    pub fn assess_processes(rows: &[RawSecopProcess]) -> QualityReport {
        process::assess(rows)
    }

    pub fn assess_bids(rows: &[RawSecopBid], processes: &[RawSecopProcess]) -> QualityReport {
        bids::assess(rows, processes)
    }

    pub fn assess_contracts(
        rows: &[RawSecopContract],
        processes: &[RawSecopProcess],
        related_processes: &[RawSecopProcess],
    ) -> QualityReport {
        contracts::assess(rows, processes, related_processes)
    }

    pub fn assess_paa(rows: &[RawSecopPaa]) -> QualityReport {
        paa::assess(rows)
    }

    pub fn assess_all(
        processes: &[RawSecopProcess],
        relations: &ProcessRelations,
    ) -> Vec<QualityReport> {
        let mut process_context = processes.to_vec();
        process_context.extend(relations.related_processes.iter().cloned());
        let contract_ids = relations
            .contracts
            .iter()
            .filter_map(|contract| contract.id_contrato.as_deref())
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .map(str::to_owned)
            .collect::<HashSet<_>>();
        vec![
            process::assess(processes),
            bids::assess(&relations.bids, &process_context),
            contracts::assess(
                &relations.contracts,
                &process_context,
                &relations.related_processes,
            ),
            amendments::assess(&relations.amendments, &contract_ids),
            execution::assess(&relations.executions, &contract_ids),
            payments::assess(relations),
            paa::assess(&relations.paa),
            relations::assess(&process_context, relations),
        ]
    }

    pub fn process_is_publishable(row: &RawSecopProcess) -> bool {
        process::is_publishable(row)
    }

    pub fn bid_is_publishable(
        row: &RawSecopBid,
        process_id: &str,
        portfolio_id: Option<&str>,
    ) -> bool {
        bids::is_publishable(row, process_id, portfolio_id)
    }

    pub fn contract_core_is_publishable(row: &RawSecopContract) -> bool {
        contracts::is_core_publishable(row)
    }

    pub fn amendment_is_publishable(row: &RawSecopAmendment) -> bool {
        amendments::is_publishable(row)
    }

    pub fn execution_is_publishable(row: &RawSecopExecution) -> bool {
        execution::is_publishable(row)
    }

    pub fn quarantined_records(reports: &[QualityReport]) -> Vec<QualityRecord> {
        reports
            .iter()
            .flat_map(|report| report.records.iter())
            .filter(|record| record.disposition == QualityDisposition::Quarantined)
            .cloned()
            .collect()
    }
}
