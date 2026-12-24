use domain::{OcdsRelease, RawSecopProcess};

use super::helpers::first_text;
use super::normalization::clean;

pub(super) fn refresh_release_tags(release: &mut OcdsRelease) {
    let mut tags = Vec::new();
    if release.planning.is_some() {
        tags.push("planning".to_owned());
    }
    tags.push("tender".to_owned());
    if !release.awards.is_empty() {
        tags.push("award".to_owned());
    }
    if !release.contracts.is_empty() {
        tags.push("contract".to_owned());
    }
    if release
        .contracts
        .iter()
        .any(|contract| contract.implementation.is_some())
    {
        tags.push("implementation".to_owned());
    }
    release.tag = tags;
}

pub(super) fn process_with_related_award(
    process: &RawSecopProcess,
    related_processes: &[RawSecopProcess],
) -> RawSecopProcess {
    if first_text(&[
        process.id_adjudicacion.as_deref(),
        process.id_de_adjudicacion.as_deref(),
    ])
    .is_some()
    {
        return process.clone();
    }

    let portfolio_id = first_text(&[
        process.id_del_portafolio.as_deref(),
        process.id_portafolio.as_deref(),
    ]);
    let process_id = clean(process.id_del_proceso.as_deref());
    let Some(source) = related_processes
        .iter()
        .filter(|candidate| {
            let same_portfolio = portfolio_id.as_deref().is_some_and(|portfolio_id| {
                first_text(&[
                    candidate.id_del_portafolio.as_deref(),
                    candidate.id_portafolio.as_deref(),
                ])
                .as_deref()
                    == Some(portfolio_id)
            });
            let same_process = process_id.is_some_and(|process_id| {
                clean(candidate.id_del_proceso.as_deref()) == Some(process_id)
            });
            same_portfolio || same_process
        })
        .filter(|candidate| {
            first_text(&[
                candidate.id_adjudicacion.as_deref(),
                candidate.id_de_adjudicacion.as_deref(),
            ])
            .is_some()
        })
        .max_by_key(|candidate| {
            first_text(&[
                candidate.fecha_de_adjudicacion.as_deref(),
                candidate.fecha_adjudicacion.as_deref(),
                candidate.fecha_de_publicacion_del.as_deref(),
                candidate.fecha_de_publicacion.as_deref(),
            ])
        })
    else {
        return process.clone();
    };

    let mut enriched = process.clone();
    enriched.id_adjudicacion = source.id_adjudicacion.clone();
    enriched.id_de_adjudicacion = source.id_de_adjudicacion.clone();
    enriched.fecha_de_adjudicacion = source.fecha_de_adjudicacion.clone();
    enriched.fecha_adjudicacion = source.fecha_adjudicacion.clone();
    enriched.valor_total_adjudicacion = source.valor_total_adjudicacion;
    enriched.valor_de_adjudicacion = source.valor_de_adjudicacion;
    enriched.proveedor_adjudicado = source.proveedor_adjudicado.clone();
    enriched.proveedor = source.proveedor.clone();
    enriched.nombre_proveedor = source.nombre_proveedor.clone();
    enriched.nombre_del_proveedor = source.nombre_del_proveedor.clone();
    enriched.documento_proveedor = source.documento_proveedor.clone();
    enriched.nit_proveedor = source.nit_proveedor.clone();
    enriched.nit_del_proveedor_adjudicado = source.nit_del_proveedor_adjudicado.clone();
    enriched.documento_del_proveedor = source.documento_del_proveedor.clone();
    enriched
}
