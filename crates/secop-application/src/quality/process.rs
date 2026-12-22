use secop_domain::RawSecopProcess;

use super::issue::{QualityDisposition, QualityIssue, QualityReport, QualitySeverity};
use super::normalization::{DateQuality, date_quality, is_valid_amount};

pub const DATASET_ID: &str = "secop-processes";

pub fn assess(rows: &[RawSecopProcess]) -> QualityReport {
    let mut report = QualityReport::new(DATASET_ID);
    for (row_index, row) in rows.iter().enumerate() {
        let mut issues = Vec::new();
        if row
            .id_del_proceso
            .as_deref()
            .is_none_or(|id| id.trim().is_empty())
        {
            issues.push(issue(
                "PROCESS_ID_MISSING",
                QualitySeverity::Critical,
                "id_del_proceso",
                "El proceso no tiene identificador obligatorio",
            ));
        }
        match date_quality(
            row.fecha_de_publicacion_del
                .as_deref()
                .or(row.fecha_de_publicacion.as_deref()),
        ) {
            DateQuality::Missing => issues.push(issue(
                "PROCESS_DATE_MISSING",
                QualitySeverity::Critical,
                "fecha_de_publicacion_del",
                "El proceso no tiene fecha de publicación",
            )),
            DateQuality::Invalid => issues.push(issue(
                "PROCESS_DATE_INVALID",
                QualitySeverity::Critical,
                "fecha_de_publicacion_del",
                "La fecha de publicación no tiene formato ISO válido",
            )),
            DateQuality::Exact | DateQuality::MonthOnly => {}
        }
        for (field, value) in [
            ("precio_base", row.precio_base),
            ("valor_estimado", row.valor_estimado),
            ("valor_total_adjudicacion", row.valor_total_adjudicacion),
            ("valor_de_adjudicacion", row.valor_de_adjudicacion),
        ] {
            if !is_valid_amount(value) {
                issues.push(issue(
                    "PROCESS_VALUE_INVALID",
                    QualitySeverity::Error,
                    field,
                    "El valor debe ser finito y no negativo",
                ));
            }
        }
        let disposition = if issues
            .iter()
            .any(|issue| issue.severity == QualitySeverity::Critical)
        {
            QualityDisposition::Rejected
        } else if issues.is_empty() {
            QualityDisposition::Accepted
        } else {
            QualityDisposition::Flagged
        };
        report.record(row_index, disposition, row, issues);
    }
    report
}

pub fn is_publishable(row: &RawSecopProcess) -> bool {
    let date_ok = matches!(
        date_quality(
            row.fecha_de_publicacion_del
                .as_deref()
                .or(row.fecha_de_publicacion.as_deref())
        ),
        DateQuality::Exact
    );
    row.id_del_proceso
        .as_deref()
        .is_some_and(|id| !id.trim().is_empty())
        && date_ok
        && [
            row.precio_base,
            row.valor_estimado,
            row.valor_total_adjudicacion,
            row.valor_de_adjudicacion,
        ]
        .into_iter()
        .all(is_valid_amount)
}

fn issue(code: &str, severity: QualitySeverity, field: &str, message: &str) -> QualityIssue {
    QualityIssue {
        code: code.to_owned(),
        severity,
        field: Some(field.to_owned()),
        message: message.to_owned(),
    }
}
