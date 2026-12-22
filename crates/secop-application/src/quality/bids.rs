use std::collections::HashSet;

use secop_domain::{RawSecopBid, RawSecopProcess};

use super::issue::{QualityDisposition, QualityIssue, QualityReport, QualitySeverity};
use super::normalization::{has_invalid_provider, is_valid_amount};

pub const DATASET_ID: &str = "secop-bids";

pub fn assess(rows: &[RawSecopBid], processes: &[RawSecopProcess]) -> QualityReport {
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
        .collect::<HashSet<_>>();
    let mut seen = HashSet::new();
    let mut report = QualityReport::new(DATASET_ID);

    for (row_index, row) in rows.iter().enumerate() {
        let mut issues = Vec::new();
        let id = row.identificador_de_la_oferta.as_deref().map(str::trim);
        if id.is_none_or(|id| id.is_empty()) {
            issues.push(issue(
                "BID_ID_MISSING",
                QualitySeverity::Critical,
                "identificador_de_la_oferta",
                "La oferta no tiene identificador",
            ));
        }
        let process_id = row.id_del_proceso_de_compra.as_deref().map(str::trim);
        if process_id.is_none_or(|id| id.is_empty())
            || !process_id.is_some_and(|id| process_ids.contains(id))
        {
            issues.push(issue(
                "BID_PROCESS_UNRESOLVED",
                QualitySeverity::Critical,
                "id_del_proceso_de_compra",
                "La oferta no se puede relacionar con un proceso conocido",
            ));
        }
        if id.is_some_and(|id| !id.is_empty() && !seen.insert(id.to_owned())) {
            issues.push(issue(
                "BID_DUPLICATE",
                QualitySeverity::Critical,
                "identificador_de_la_oferta",
                "El identificador de oferta está repetido",
            ));
        }
        if has_invalid_provider(&[
            row.nombre_proveedor.as_deref(),
            row.nit_del_proveedor.as_deref(),
            row.c_digo_proveedor.as_deref(),
        ]) {
            issues.push(issue(
                "BID_PROVIDER_INVALID",
                QualitySeverity::Critical,
                "proveedor",
                "La oferta contiene un proveedor confidencial o centinela",
            ));
        } else if row.nombre_proveedor.is_none()
            && row.nit_del_proveedor.is_none()
            && row.c_digo_proveedor.is_none()
        {
            issues.push(issue(
                "BID_PROVIDER_MISSING",
                QualitySeverity::Warning,
                "proveedor",
                "La oferta no identifica al proveedor",
            ));
        }
        if !is_valid_amount(row.valor_de_la_oferta) {
            issues.push(issue(
                "BID_VALUE_INVALID",
                QualitySeverity::Critical,
                "valor_de_la_oferta",
                "El valor de la oferta debe ser finito y no negativo",
            ));
        }
        let hard_error = issues
            .iter()
            .any(|issue| issue.severity == QualitySeverity::Critical);
        let disposition = if hard_error {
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

pub fn is_publishable(row: &RawSecopBid, process_id: &str, portfolio_id: Option<&str>) -> bool {
    let Some(id) = row.identificador_de_la_oferta.as_deref().map(str::trim) else {
        return false;
    };
    let Some(reference) = row.id_del_proceso_de_compra.as_deref().map(str::trim) else {
        return false;
    };
    !id.is_empty()
        && (reference == process_id || Some(reference) == portfolio_id)
        && !has_invalid_provider(&[
            row.nombre_proveedor.as_deref(),
            row.nit_del_proveedor.as_deref(),
            row.c_digo_proveedor.as_deref(),
        ])
        && is_valid_amount(row.valor_de_la_oferta)
}

fn issue(code: &str, severity: QualitySeverity, field: &str, message: &str) -> QualityIssue {
    QualityIssue {
        code: code.to_owned(),
        severity,
        field: Some(field.to_owned()),
        message: message.to_owned(),
    }
}
