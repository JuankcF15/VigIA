use std::collections::HashSet;

use secop_domain::RawSecopAmendment;

use super::issue::{QualityDisposition, QualityIssue, QualityReport, QualitySeverity};
use super::normalization::{DateQuality, date_quality};

pub const DATASET_ID: &str = "secop-amendments";

pub fn assess(rows: &[RawSecopAmendment], contract_ids: &HashSet<String>) -> QualityReport {
    let mut seen = HashSet::new();
    let mut report = QualityReport::new(DATASET_ID);
    for (row_index, row) in rows.iter().enumerate() {
        let mut issues = Vec::new();
        let id = row
            .identificador_modificacion
            .as_deref()
            .or(row.identificador.as_deref())
            .map(str::trim);
        if id.is_none_or(|id| id.is_empty()) {
            issues.push(issue(
                "AMENDMENT_ID_MISSING",
                QualitySeverity::Critical,
                "identificador_modificacion",
                "La modificación no tiene identificador",
            ));
        } else if !seen.insert(id.unwrap().to_owned()) {
            issues.push(issue(
                "AMENDMENT_DUPLICATE",
                QualitySeverity::Error,
                "identificador_modificacion",
                "La modificación está repetida",
            ));
        }
        let contract_id = row.id_contrato.as_deref().map(str::trim);
        if contract_id.is_none_or(|id| id.is_empty())
            || !contract_id.is_some_and(|id| contract_ids.contains(id))
        {
            issues.push(issue(
                "AMENDMENT_CONTRACT_UNRESOLVED",
                QualitySeverity::Critical,
                "id_contrato",
                "La modificación no se puede relacionar con un contrato",
            ));
        }
        let date = row
            .fecha_de_aprobacion
            .as_deref()
            .or(row.fecha_version.as_deref())
            .or(row.fecharegistro.as_deref())
            .or(row.fecha_de_carga.as_deref());
        if matches!(date_quality(date), DateQuality::Invalid) {
            issues.push(issue(
                "AMENDMENT_DATE_INVALID",
                QualitySeverity::Error,
                "fecha_de_aprobacion",
                "La fecha de modificación no es ISO válida",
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

pub fn is_publishable(row: &RawSecopAmendment) -> bool {
    let id = row
        .identificador_modificacion
        .as_deref()
        .or(row.identificador.as_deref());
    let date = row
        .fecha_de_aprobacion
        .as_deref()
        .or(row.fecha_version.as_deref())
        .or(row.fecharegistro.as_deref())
        .or(row.fecha_de_carga.as_deref());
    id.is_some_and(|id| !id.trim().is_empty())
        && !matches!(date_quality(date), DateQuality::Invalid)
}

fn issue(code: &str, severity: QualitySeverity, field: &str, message: &str) -> QualityIssue {
    QualityIssue {
        code: code.to_owned(),
        severity,
        field: Some(field.to_owned()),
        message: message.to_owned(),
    }
}
