use domain::{OcdsContractPeriod, OcdsMilestone, RawSecopContract, RawSecopExecution};

use crate::adapt_process::AdapterError;

use super::helpers::first_text;
use super::normalization::{contains_any, normalize_optional_date};

pub(super) fn build_milestone(
    contract_id: &str,
    index: usize,
    execution: &RawSecopExecution,
) -> Result<OcdsMilestone, AdapterError> {
    let due_date = normalize_optional_date(execution.fechadeentregaesperada.as_deref())?;
    let date_met = normalize_optional_date(execution.fechadeentregareal.as_deref())?;
    let title = first_text(&[
        execution.descripci_n.as_deref(),
        execution.nombreplan.as_deref(),
        execution.tipoejecucion.as_deref(),
    ])
    .unwrap_or_else(|| "Ejecución contractual".to_owned());

    Ok(OcdsMilestone {
        id: format!("{contract_id}-execution-{index}"),
        title,
        milestone_type: execution_milestone_type(execution),
        due_date,
        date_met,
    })
}

fn execution_milestone_type(execution: &RawSecopExecution) -> Option<String> {
    let haystack = format!(
        "{} {} {}",
        execution.tipoejecucion.as_deref().unwrap_or_default(),
        execution.nombreplan.as_deref().unwrap_or_default(),
        execution.descripci_n.as_deref().unwrap_or_default()
    )
    .to_lowercase();

    if contains_any(&haystack, &["entrega", "recib", "suministro"]) {
        Some("delivery".to_owned())
    } else if contains_any(&haystack, &["informe", "report", "supervisi"]) {
        Some("reporting".to_owned())
    } else if contains_any(&haystack, &["pago", "pagad", "factur"]) {
        Some("payment".to_owned())
    } else {
        None
    }
}

pub(super) fn build_contract_milestones(date_signed: Option<&str>) -> Vec<OcdsMilestone> {
    date_signed
        .map(|date| OcdsMilestone {
            id: "contract-signature".to_owned(),
            title: "Firma del contrato".to_owned(),
            milestone_type: Some("approval".to_owned()),
            due_date: None,
            date_met: Some(date.to_owned()),
        })
        .into_iter()
        .collect()
}

pub(super) fn build_contract_period(
    contract: &RawSecopContract,
) -> Result<Option<OcdsContractPeriod>, AdapterError> {
    let start_date = normalize_optional_date(contract.fecha_de_inicio_del_contrato.as_deref())?;
    let end_date = normalize_optional_date(contract.fecha_de_fin_del_contrato.as_deref())?;

    if start_date.is_none() && end_date.is_none() {
        Ok(None)
    } else {
        Ok(Some(OcdsContractPeriod {
            start_date,
            end_date,
        }))
    }
}
