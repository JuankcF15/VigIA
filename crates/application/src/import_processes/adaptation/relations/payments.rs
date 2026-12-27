use std::collections::HashSet;

use domain::{OcdsPartyReference, OcdsTransaction, RawSecopContract, RawSecopPayment};

use crate::adapt_process::AdapterError;

use super::normalization::{clean, normalize_optional_date, secop_value};

pub(super) const PAYMENT_PLAN_SOURCE: &str = "https://www.datos.gov.co/resource/uymx-8p3j";
pub(super) const CONTRACT_SUMMARY_SOURCE: &str = "https://www.datos.gov.co/resource/jbjy-vk9h";

pub(super) fn build_transactions(
    contract: &RawSecopContract,
    payments: &[RawSecopPayment],
) -> Result<Vec<OcdsTransaction>, AdapterError> {
    let Some(contract_id) = clean(contract.id_contrato.as_deref()) else {
        return Ok(Vec::new());
    };
    let related = payments
        .iter()
        .filter(|payment| {
            clean(payment.id_del_contrato.as_deref()).is_some_and(|id| id == contract_id)
        })
        .collect::<Vec<_>>();
    let mut transactions = Vec::new();
    let mut seen = HashSet::new();

    for payment in related.iter().copied().filter(|payment| is_paid(payment)) {
        let Some(date) = payment
            .fecha_real_de_pago
            .as_deref()
            .and_then(|date| normalize_optional_date(Some(date)).ok().flatten())
        else {
            continue;
        };
        let Some(amount) = payment_amount(payment) else {
            continue;
        };
        let id = payment_id(contract_id, payment);
        if !seen.insert(id.clone()) {
            continue;
        }
        transactions.push(OcdsTransaction {
            id,
            date: Some(date),
            value: secop_value(amount),
            payer: organization_reference(
                payment.nit_entidad.as_deref(),
                payment.nombre_entidad.as_deref(),
                "NIT",
            ),
            payee: organization_reference(
                payment.documento_proveedor.as_deref(),
                payment.nombre_proveedor.as_deref(),
                "PROVIDER",
            ),
            source: Some(PAYMENT_PLAN_SOURCE.to_owned()),
        });
    }

    if transactions.is_empty()
        && related.is_empty()
        && let Some(amount) = contract.valor_pagado.filter(|amount| *amount > 0.0)
    {
        transactions.push(OcdsTransaction {
            id: format!("secop-summary-paid-{contract_id}"),
            date: contract
                .ultima_actualizacion
                .as_deref()
                .and_then(|date| normalize_optional_date(Some(date)).ok().flatten()),
            value: secop_value(amount),
            payer: None,
            payee: None,
            source: Some(CONTRACT_SUMMARY_SOURCE.to_owned()),
        });
    }

    Ok(transactions)
}

fn is_paid(payment: &RawSecopPayment) -> bool {
    payment
        .estado
        .as_deref()
        .is_some_and(|status| status.trim().eq_ignore_ascii_case("pagado"))
}

fn payment_amount(payment: &RawSecopPayment) -> Option<f64> {
    payment
        .valor_a_pagar
        .or(payment.valor_total_de_la_factura)
        .or(payment.valor_total)
        .or(payment.valor_neto_de_la_factura)
        .or(payment.valor_neto)
        .filter(|amount| amount.is_finite() && *amount >= 0.0)
}

fn payment_id(contract_id: &str, payment: &RawSecopPayment) -> String {
    clean(payment.id_de_pago.as_deref())
        .map(str::to_owned)
        .or_else(|| {
            let invoice = clean(payment.numero_de_factura.as_deref()).unwrap_or("no-invoice");
            let emission = clean(payment.emission_date()).unwrap_or("no-date");
            Some(format!("{contract_id}|{invoice}|{emission}"))
        })
        .unwrap_or_else(|| format!("{contract_id}|payment"))
}

fn organization_reference(
    identifier: Option<&str>,
    name: Option<&str>,
    role: &str,
) -> Option<OcdsPartyReference> {
    let name = clean(name)?.to_owned();
    let id = clean(identifier)
        .map(|identifier| format!("CO-{role}-{identifier}"))
        .unwrap_or_else(|| format!("SECOP-{role}-{}", name.to_uppercase()));
    Some(OcdsPartyReference { id, name })
}
