use std::collections::HashMap;

use secop_domain::{RawSecopContract, RawSecopProcess};

use super::issue::{QualityDisposition, QualityIssue, QualityReport, QualitySeverity};
use super::normalization::{has_invalid_provider, is_valid_amount};

pub const DATASET_ID: &str = "secop-contracts";

pub fn assess(
    rows: &[RawSecopContract],
    processes: &[RawSecopProcess],
    related_processes: &[RawSecopProcess],
) -> QualityReport {
    let award_by_reference = award_by_reference(processes, related_processes);
    let process_ids = processes
        .iter()
        .flat_map(|process| {
            [
                process.id_del_proceso.as_deref(),
                process.id_del_portafolio.as_deref(),
            ]
        })
        .flatten()
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .collect::<std::collections::HashSet<_>>();
    let mut seen = std::collections::HashSet::new();
    let mut report = QualityReport::new(DATASET_ID);

    for (row_index, row) in rows.iter().enumerate() {
        let mut issues = Vec::new();
        let id = row.id_contrato.as_deref().map(str::trim);
        if id.is_none_or(|id| id.is_empty()) {
            issues.push(issue(
                "CONTRACT_ID_MISSING",
                QualitySeverity::Critical,
                "id_contrato",
                "El contrato no tiene identificador",
            ));
        }
        let process_id = row.proceso_de_compra.as_deref().map(str::trim);
        if process_id.is_none_or(|id| id.is_empty())
            || !process_id.is_some_and(|id| process_ids.contains(id))
        {
            issues.push(issue(
                "CONTRACT_PROCESS_UNRESOLVED",
                QualitySeverity::Critical,
                "proceso_de_compra",
                "El contrato no se puede relacionar con un proceso conocido",
            ));
        }
        if id.is_some_and(|id| !id.is_empty() && !seen.insert(id.to_owned())) {
            issues.push(issue(
                "CONTRACT_DUPLICATE",
                QualitySeverity::Error,
                "id_contrato",
                "El identificador de contrato está repetido",
            ));
        }
        if !is_valid_amount(row.valor_del_contrato) {
            issues.push(issue(
                "CONTRACT_VALUE_INVALID",
                QualitySeverity::Critical,
                "valor_del_contrato",
                "El valor contractual debe ser finito y no negativo",
            ));
        }
        if has_invalid_provider(&[
            row.proveedor_adjudicado.as_deref(),
            row.documento_proveedor.as_deref(),
            row.codigo_proveedor.as_deref(),
        ]) || row
            .proveedor_adjudicado
            .as_deref()
            .is_none_or(|name| name.trim().is_empty())
        {
            issues.push(issue(
                "CONTRACT_PROVIDER_INVALID",
                QualitySeverity::Critical,
                "proveedor_adjudicado",
                "El contrato no tiene un proveedor identificable",
            ));
        }
        if contract_award_id(row, &award_by_reference).is_none() {
            issues.push(issue(
                "CONTRACT_AWARD_UNRESOLVED",
                QualitySeverity::Critical,
                "awardID",
                "El contrato no tiene una adjudicación trazable",
            ));
        }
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
    report
}

pub fn award_by_reference(
    processes: &[RawSecopProcess],
    related_processes: &[RawSecopProcess],
) -> HashMap<String, String> {
    processes
        .iter()
        .chain(related_processes)
        .filter_map(|process| {
            let award = process
                .id_adjudicacion
                .as_deref()
                .or(process.id_de_adjudicacion.as_deref())
                .map(str::trim)
                .filter(|id| !id.is_empty() && !is_placeholder(id))?;
            let references = [
                process.id_del_proceso.as_deref(),
                process.id_del_portafolio.as_deref(),
            ];
            Some(
                references
                    .into_iter()
                    .flatten()
                    .map(str::trim)
                    .filter(|id| !id.is_empty())
                    .map(move |id| (id.to_owned(), award.to_owned())),
            )
        })
        .flatten()
        .collect()
}

pub fn contract_award_id(
    row: &RawSecopContract,
    award_by_reference: &HashMap<String, String>,
) -> Option<String> {
    row.id_adjudicacion
        .as_deref()
        .or(row.id_de_adjudicacion.as_deref())
        .map(str::trim)
        .filter(|id| !id.is_empty() && !is_placeholder(id))
        .map(str::to_owned)
        .or_else(|| {
            row.proceso_de_compra
                .as_deref()
                .and_then(|id| award_by_reference.get(id.trim()).cloned())
        })
}

pub fn is_core_publishable(row: &RawSecopContract) -> bool {
    row.id_contrato
        .as_deref()
        .is_some_and(|id| !id.trim().is_empty())
        && row
            .proceso_de_compra
            .as_deref()
            .is_some_and(|id| !id.trim().is_empty())
        && is_valid_amount(row.valor_del_contrato)
        && row
            .proveedor_adjudicado
            .as_deref()
            .is_some_and(|name| !name.trim().is_empty() && !is_placeholder(name))
        && !has_invalid_provider(&[
            row.proveedor_adjudicado.as_deref(),
            row.documento_proveedor.as_deref(),
            row.codigo_proveedor.as_deref(),
        ])
}

fn is_placeholder(value: &str) -> bool {
    matches!(
        value.to_ascii_lowercase().as_str(),
        "no adjudicado" | "no definido" | "n/a" | "na" | "confidencial" | "confidential"
    )
}

fn issue(code: &str, severity: QualitySeverity, field: &str, message: &str) -> QualityIssue {
    QualityIssue {
        code: code.to_owned(),
        severity,
        field: Some(field.to_owned()),
        message: message.to_owned(),
    }
}
