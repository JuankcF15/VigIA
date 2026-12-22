use secop_domain::RawSecopPaa;

use super::issue::{QualityDisposition, QualityIssue, QualityReport, QualitySeverity};
use super::normalization::{DateQuality, date_quality};

pub const DATASET_ID: &str = "secop-paa";

pub fn assess(rows: &[RawSecopPaa]) -> QualityReport {
    let mut report = QualityReport::new(DATASET_ID);
    for (row_index, row) in rows.iter().enumerate() {
        let mut issues = Vec::new();
        if row
            .identificador_unico
            .as_deref()
            .or(row.id.as_deref())
            .is_none_or(|id| id.trim().is_empty())
        {
            issues.push(issue(
                "PAA_ID_MISSING",
                QualitySeverity::Error,
                "identificador_unico",
                "El ítem PAA no tiene identificador",
            ));
        }
        for (field, date) in [
            (
                "fecha_esperada_de_inicio",
                row.fecha_esperada_de_inicio.as_deref(),
            ),
            (
                "fecha_esperada_de_recepcion",
                row.fecha_esperada_de_recepcion.as_deref(),
            ),
            ("fecha_version", row.fecha_version.as_deref()),
        ] {
            match date_quality(date) {
                DateQuality::MonthOnly => issues.push(issue(
                    "PAA_DATE_MONTH_ONLY",
                    QualitySeverity::Warning,
                    field,
                    "La fuente solo informa el mes; no se imputará un día",
                )),
                DateQuality::Invalid => issues.push(issue(
                    "PAA_DATE_INVALID",
                    QualitySeverity::Error,
                    field,
                    "La fecha PAA no es ISO válida",
                )),
                DateQuality::Exact | DateQuality::Missing => {}
            }
        }
        let disposition = if issues
            .iter()
            .any(|issue| issue.code == "PAA_DATE_INVALID" || issue.code == "PAA_ID_MISSING")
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

fn issue(code: &str, severity: QualitySeverity, field: &str, message: &str) -> QualityIssue {
    QualityIssue {
        code: code.to_owned(),
        severity,
        field: Some(field.to_owned()),
        message: message.to_owned(),
    }
}
