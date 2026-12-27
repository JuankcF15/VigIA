use std::collections::{HashMap, HashSet};

use domain::RawSecopPayment;

use crate::adapt_relations::ProcessRelations;

use super::issue::{QualityDisposition, QualityIssue, QualityReport, QualitySeverity};
use super::normalization::clean;

pub const DATASET_ID: &str = "secop-payments";

pub fn assess(relations: &ProcessRelations) -> QualityReport {
    let contract_ids = relations
        .contracts
        .iter()
        .filter_map(|contract| clean(contract.id_contrato.as_deref()))
        .map(str::to_owned)
        .collect::<HashSet<_>>();
    let mut report = QualityReport::new(DATASET_ID);
    let mut seen = HashMap::<String, usize>::new();

    for (row_index, payment) in relations.payments.iter().enumerate() {
        let contract_id = clean(payment.id_del_contrato.as_deref());
        let mut issues = Vec::new();
        if !contract_id.is_some_and(|id| contract_ids.contains(id)) {
            issues.push(issue(
                "PAYMENT_CONTRACT_UNRESOLVED",
                QualitySeverity::Critical,
                "id_del_contrato",
                "El pago no apunta a un contrato conocido",
            ));
        }
        if let Some(status) = payment.estado.as_deref().map(str::trim) {
            if !is_known_status(status) {
                issues.push(issue(
                    "PAYMENT_STATUS_UNKNOWN",
                    QualitySeverity::Warning,
                    "estado",
                    "El estado del pago no está en el conjunto conocido",
                ));
            }
            if status.eq_ignore_ascii_case("pagado") && payment.fecha_real_de_pago.is_none() {
                issues.push(issue(
                    "PAYMENT_EFFECTIVE_DATE_MISSING",
                    QualitySeverity::Warning,
                    "fecha_real_de_pago",
                    "Un pago marcado como Pagado no tiene fecha real de pago",
                ));
            }
        }
        let duplicate_key = payment_key(payment);
        if let Some(previous) = duplicate_key.and_then(|key| seen.insert(key, row_index)) {
            issues.push(issue(
                "PAYMENT_DUPLICATE",
                QualitySeverity::Warning,
                "id_de_pago",
                &format!("El pago duplica la fila {previous}"),
            ));
        }
        record_payment(&mut report, row_index, payment, issues);
    }

    let payment_contracts = relations
        .payments
        .iter()
        .filter_map(|payment| clean(payment.id_del_contrato.as_deref()))
        .collect::<HashSet<_>>();
    for (contract_index, contract) in relations.contracts.iter().enumerate() {
        let Some(contract_id) = clean(contract.id_contrato.as_deref()) else {
            continue;
        };
        if contract.valor_pagado.is_some_and(|value| value > 0.0)
            && !payment_contracts.contains(contract_id)
        {
            let issues = vec![issue(
                "PAYMENT_SUMMARY_SYNTHETIC",
                QualitySeverity::Warning,
                "valor_pagado",
                "Se publica un resumen acumulado porque no hay filas detalladas de pagos",
            )];
            report.record(
                relations.payments.len() + contract_index,
                QualityDisposition::Flagged,
                contract,
                issues,
            );
        }
    }

    report
}

fn record_payment(
    report: &mut QualityReport,
    row_index: usize,
    payment: &RawSecopPayment,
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
    report.record(row_index, disposition, payment, issues);
}

fn is_known_status(status: &str) -> bool {
    matches!(
        status.to_ascii_lowercase().as_str(),
        "pagado"
            | "aprobado"
            | "enviado por proveedor"
            | "pendiente registro"
            | "rechazado"
            | "bajo aprobación"
            | "pendiente autorización"
            | "archivado"
            | "enviado al comprador"
    )
}

fn payment_key(payment: &RawSecopPayment) -> Option<String> {
    let contract = clean(payment.id_del_contrato.as_deref())?;
    if let Some(id) = clean(payment.id_de_pago.as_deref()) {
        return Some(format!("{contract}|id|{id}"));
    }
    Some(format!(
        "{contract}|{}|{}",
        clean(payment.numero_de_factura.as_deref()).unwrap_or_default(),
        clean(payment.emission_date()).unwrap_or_default()
    ))
}

fn issue(code: &str, severity: QualitySeverity, field: &str, message: &str) -> QualityIssue {
    QualityIssue {
        code: code.to_owned(),
        severity,
        field: Some(field.to_owned()),
        message: message.to_owned(),
    }
}
