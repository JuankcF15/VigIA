use domain::{OcdsBudget, OcdsMilestone, OcdsPlanning, OcdsRelease, RawSecopPaa};

use crate::adapt_process::AdapterError;

use super::ProcessRelations;
use super::helpers::first_text;
use super::normalization::{
    clean, contains_process_reference, normalize_optional_date, secop_value,
};

pub(super) fn enrich_planning(
    release: &mut OcdsRelease,
    process_id: &str,
    portfolio_id: Option<&str>,
    process_reference: Option<&str>,
    relations: &ProcessRelations,
) -> Result<(), AdapterError> {
    let Some(paa) = relations
        .paa
        .iter()
        .filter(|paa| {
            paa.procesos_relacionados
                .as_deref()
                .is_some_and(|references| {
                    contains_process_reference(
                        references,
                        process_id,
                        portfolio_id,
                        process_reference,
                    )
                })
        })
        .filter(|paa| {
            paa.valor_total_esperado.is_some() || paa.valor_esperado_de_presupuesto.is_some()
        })
        .max_by(|left, right| {
            left.version_del_paa
                .partial_cmp(&right.version_del_paa)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| left.fecha_version.cmp(&right.fecha_version))
        })
    else {
        return Ok(());
    };

    let rationale = clean(paa.descripcion.as_deref()).map(str::to_owned);
    let budget = paa
        .valor_total_esperado
        .or(paa.valor_esperado_de_presupuesto)
        .unwrap_or_default();
    let paa_id = first_text(&[paa.identificador_unico.as_deref(), paa.id.as_deref()])
        .unwrap_or_else(|| process_id.to_owned());
    let planning_budget = OcdsBudget {
        id: Some(paa_id.clone()),
        description: rationale.clone(),
        amount: secop_value(budget),
        project: None,
        project_id: None,
        uri: None,
    };
    let planning = release.planning.get_or_insert_with(|| OcdsPlanning {
        budget: planning_budget.clone(),
        rationale: None,
        documents: Vec::new(),
        milestones: Vec::new(),
    });
    planning.budget = planning_budget;
    planning.rationale = rationale;
    planning.milestones = paa_milestones(paa, &paa_id);
    Ok(())
}

fn paa_milestones(paa: &RawSecopPaa, paa_id: &str) -> Vec<OcdsMilestone> {
    [
        (
            "preProcurement",
            "Fecha estimada de inicio del proceso en PAA",
            paa.fecha_esperada_de_inicio.as_deref(),
            "start",
        ),
        (
            "preProcurement",
            "Fecha estimada de recepción del proceso en PAA",
            paa.fecha_esperada_de_recepcion.as_deref(),
            "reception",
        ),
    ]
    .into_iter()
    .filter_map(|(milestone_type, title, raw_date, suffix)| {
        let date = normalize_optional_date(raw_date).ok().flatten()?;
        Some(OcdsMilestone {
            id: format!("paa-{paa_id}-{suffix}"),
            title: title.to_owned(),
            milestone_type: Some(milestone_type.to_owned()),
            due_date: Some(date),
            date_met: None,
        })
    })
    .collect()
}
