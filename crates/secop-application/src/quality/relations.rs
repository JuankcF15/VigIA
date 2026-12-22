use std::collections::HashSet;

use secop_domain::RawSecopProcess;

use crate::adapt_relations::ProcessRelations;

use super::contracts::award_by_reference;
use super::issue::{QualityDisposition, QualityIssue, QualityReport, QualitySeverity};
use super::normalization::clean;

pub const DATASET_ID: &str = "secop-relations";

pub fn assess(processes: &[RawSecopProcess], relations: &ProcessRelations) -> QualityReport {
    let process_keys = processes
        .iter()
        .flat_map(|process| {
            [
                process.id_del_proceso.as_deref(),
                process.id_del_portafolio.as_deref(),
                process.id_portafolio.as_deref(),
                process.referencia_del_proceso.as_deref(),
                process.referencia.as_deref(),
            ]
        })
        .flatten()
        .filter_map(|value| clean(Some(value)).map(str::to_owned))
        .collect::<HashSet<_>>();
    let contract_ids = relations
        .contracts
        .iter()
        .filter_map(|contract| clean(contract.id_contrato.as_deref()))
        .map(str::to_owned)
        .collect::<HashSet<_>>();
    let award_map = award_by_reference(processes, &relations.related_processes);
    let mut report = QualityReport::new(DATASET_ID);
    let mut row_index = 0;

    for row in &relations.bids {
        relation_record(
            &mut report,
            row_index,
            row,
            row.id_del_proceso_de_compra.as_deref(),
            &process_keys,
            "BID_PROCESS_UNRESOLVED",
            "La oferta no apunta a un proceso conocido",
        );
        row_index += 1;
    }
    for row in &relations.contracts {
        let process_ref = row.proceso_de_compra.as_deref();
        let process_ok = process_ref.is_some_and(|value| process_keys.contains(value.trim()));
        let award_ok = row
            .id_adjudicacion
            .as_deref()
            .or(row.id_de_adjudicacion.as_deref())
            .is_some_and(|value| !value.trim().is_empty())
            || process_ref.is_some_and(|value| award_map.contains_key(value.trim()));
        let mut issues = Vec::new();
        if !process_ok {
            issues.push(issue(
                "CONTRACT_PROCESS_UNRESOLVED",
                QualitySeverity::Critical,
                "proceso_de_compra",
                "El contrato no apunta a un proceso conocido",
            ));
        }
        if !award_ok {
            issues.push(issue(
                "CONTRACT_AWARD_UNRESOLVED",
                QualitySeverity::Critical,
                "awardID",
                "El contrato no apunta a una adjudicación conocida",
            ));
        }
        relation_record_with_issues(&mut report, row_index, row, issues);
        row_index += 1;
    }
    for row in &relations.executions {
        relation_record(
            &mut report,
            row_index,
            row,
            row.identificadorcontrato.as_deref(),
            &contract_ids,
            "EXECUTION_CONTRACT_UNRESOLVED",
            "La ejecución no apunta a un contrato conocido",
        );
        row_index += 1;
    }
    for row in &relations.amendments {
        relation_record(
            &mut report,
            row_index,
            row,
            row.id_contrato.as_deref(),
            &contract_ids,
            "AMENDMENT_CONTRACT_UNRESOLVED",
            "La modificación no apunta a un contrato conocido",
        );
        row_index += 1;
    }
    for row in &relations.paa {
        let references = row.procesos_relacionados.as_deref().unwrap_or_default();
        let process_ok = process_keys
            .iter()
            .any(|known| !known.is_empty() && references.contains(known));
        let issues = if process_ok {
            Vec::new()
        } else {
            vec![issue(
                "PAA_PROCESS_UNRESOLVED",
                QualitySeverity::Warning,
                "procesos_relacionados",
                "El PAA no apunta a un proceso o portafolio conocido",
            )]
        };
        relation_record_with_issues(&mut report, row_index, row, issues);
        row_index += 1;
    }
    report
}

fn relation_record<T: serde::Serialize>(
    report: &mut QualityReport,
    row_index: usize,
    row: &T,
    reference: Option<&str>,
    known: &HashSet<String>,
    code: &str,
    message: &str,
) {
    let issues = if reference.is_some_and(|value| known.contains(value.trim())) {
        Vec::new()
    } else {
        vec![issue(code, QualitySeverity::Critical, "relation", message)]
    };
    relation_record_with_issues(report, row_index, row, issues);
}

fn relation_record_with_issues<T: serde::Serialize>(
    report: &mut QualityReport,
    row_index: usize,
    row: &T,
    issues: Vec<QualityIssue>,
) {
    let disposition = if issues
        .iter()
        .any(|issue| issue.severity == QualitySeverity::Critical)
    {
        QualityDisposition::Quarantined
    } else if issues.is_empty() {
        QualityDisposition::Accepted
    } else {
        QualityDisposition::Flagged
    };
    report.record(row_index, disposition, row, issues);
}

fn issue(code: &str, severity: QualitySeverity, field: &str, message: &str) -> QualityIssue {
    QualityIssue {
        code: code.to_owned(),
        severity,
        field: Some(field.to_owned()),
        message: message.to_owned(),
    }
}
