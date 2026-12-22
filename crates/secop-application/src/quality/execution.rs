use std::collections::HashSet;

use secop_domain::RawSecopExecution;

use super::issue::{QualityDisposition, QualityIssue, QualityReport, QualitySeverity};
use super::normalization::{DateQuality, date_quality, is_valid_amount};

pub const DATASET_ID: &str = "secop-execution";

pub fn assess(rows: &[RawSecopExecution], contract_ids: &HashSet<String>) -> QualityReport {
    let mut report = QualityReport::new(DATASET_ID);
    for (row_index, row) in rows.iter().enumerate() {
        let mut issues = Vec::new();
        let contract_id = row.identificadorcontrato.as_deref().map(str::trim);
        if contract_id.is_none_or(|id| id.is_empty())
            || !contract_id.is_some_and(|id| contract_ids.contains(id))
        {
            issues.push(issue(
                "EXECUTION_CONTRACT_UNRESOLVED",
                QualitySeverity::Critical,
                "identificadorcontrato",
                "La ejecución no se puede relacionar con un contrato",
            ));
        }
        for (field, value) in [
            ("porcentajedeavanceesperado", row.porcentajedeavanceesperado),
            ("porcentaje_de_avance_real", row.porcentaje_de_avance_real),
            ("cantidad_adjudicada", row.cantidad_adjudicada),
            ("cantidad_planeada", row.cantidad_planeada),
            ("cantidadporrecibir", row.cantidadporrecibir),
        ] {
            if !is_valid_amount(value) {
                issues.push(issue(
                    "EXECUTION_VALUE_INVALID",
                    QualitySeverity::Error,
                    field,
                    "El valor de ejecución debe ser finito y no negativo",
                ));
            }
        }
        for (field, date) in [
            (
                "fechadeentregaesperada",
                row.fechadeentregaesperada.as_deref(),
            ),
            ("fechadeentregareal", row.fechadeentregareal.as_deref()),
        ] {
            if matches!(date_quality(date), DateQuality::Invalid) {
                issues.push(issue(
                    "EXECUTION_DATE_INVALID",
                    QualitySeverity::Error,
                    field,
                    "La fecha de ejecución no es ISO válida",
                ));
            }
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

pub fn is_publishable(row: &RawSecopExecution) -> bool {
    row.identificadorcontrato
        .as_deref()
        .is_some_and(|id| !id.trim().is_empty())
        && [
            row.porcentajedeavanceesperado,
            row.porcentaje_de_avance_real,
            row.cantidad_adjudicada,
            row.cantidad_planeada,
            row.cantidadporrecibir,
        ]
        .into_iter()
        .all(is_valid_amount)
        && [
            row.fechadeentregaesperada.as_deref(),
            row.fechadeentregareal.as_deref(),
        ]
        .into_iter()
        .all(|date| !matches!(date_quality(date), DateQuality::Invalid))
}

fn issue(code: &str, severity: QualitySeverity, field: &str, message: &str) -> QualityIssue {
    QualityIssue {
        code: code.to_owned(),
        severity,
        field: Some(field.to_owned()),
        message: message.to_owned(),
    }
}
