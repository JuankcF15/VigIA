use std::collections::HashSet;

use domain::{
    OcdsBid, OcdsBidStatistic, OcdsBids, OcdsIdentifier, OcdsParty, OcdsRelease, OcdsSupplier,
    RawSecopBid, RawSecopTenderer,
};

use crate::adapt_process::AdapterError;
use crate::quality::QualityEngine;

use super::ProcessRelations;
use super::normalization::{clean, normalize_optional_date, secop_value};

pub(super) fn enrich_tenderers(
    release: &mut OcdsRelease,
    process_id: &str,
    relations: &ProcessRelations,
) {
    let mut seen = HashSet::new();
    for tenderer in relations.tenderers.iter().filter(|row| {
        row.id_procedimiento
            .as_deref()
            .map(str::trim)
            .is_some_and(|id| id == process_id)
    }) {
        let Some((provider_id, provider_name, scheme, identifier)) = tenderer_identity(tenderer)
        else {
            continue;
        };

        if !seen.insert(provider_id.clone()) {
            continue;
        }

        release.tender.tenderers.push(OcdsSupplier {
            id: provider_id.clone(),
        });
        if !release.parties.iter().any(|party| party.id == provider_id) {
            release.parties.push(OcdsParty {
                id: provider_id,
                name: provider_name,
                identifier: OcdsIdentifier {
                    scheme,
                    id: identifier,
                },
                roles: vec!["tenderer".to_owned()],
            });
        }
    }

    if !release.tender.tenderers.is_empty() {
        release.tender.number_of_tenderers = Some(
            release
                .tender
                .tenderers
                .len()
                .try_into()
                .unwrap_or(u64::MAX),
        );
    }
}

pub(super) fn enrich_bids(
    release: &mut OcdsRelease,
    process_id: &str,
    portfolio_id: Option<&str>,
    relations: &ProcessRelations,
) -> Result<(), AdapterError> {
    let mut details = Vec::new();
    let mut seen = HashSet::new();

    for bid in relations.bids.iter().filter(|bid| {
        bid.id_del_proceso_de_compra
            .as_deref()
            .map(str::trim)
            .is_some_and(|id| id == process_id || Some(id) == portfolio_id)
            && QualityEngine::bid_is_publishable(bid, process_id, portfolio_id)
    }) {
        let Some(id) = clean(bid.identificador_de_la_oferta.as_deref()) else {
            continue;
        };
        if !seen.insert(id.to_owned()) {
            continue;
        }

        let tenderers = bid_tenderer(bid)
            .map(|id| vec![OcdsSupplier { id }])
            .unwrap_or_default();
        details.push(OcdsBid {
            id: id.to_owned(),
            submission_type: Some("bid".to_owned()),
            date: normalize_optional_date(bid.fecha_de_registro.as_deref())?,
            tenderers,
            value: bid.valor_de_la_oferta.map(secop_value),
        });
    }

    if details.is_empty() {
        return Ok(());
    }

    let bidder_count = details
        .iter()
        .flat_map(|bid| bid.tenderers.iter().map(|tenderer| tenderer.id.as_str()))
        .collect::<HashSet<_>>()
        .len();
    let mut statistics = vec![OcdsBidStatistic {
        id: "bids-count".to_owned(),
        measure: "bids".to_owned(),
        value: details.len() as f64,
    }];
    if bidder_count > 0 {
        statistics.push(OcdsBidStatistic {
            id: "bidders-count".to_owned(),
            measure: "bidders".to_owned(),
            value: bidder_count as f64,
        });
    }

    release.bids = Some(OcdsBids {
        details,
        statistics,
    });
    Ok(())
}

fn bid_tenderer(bid: &RawSecopBid) -> Option<String> {
    let identifier = clean(bid.c_digo_proveedor.as_deref())
        .or_else(|| clean(bid.nit_del_proveedor.as_deref()))
        .or_else(|| clean(bid.nombre_proveedor.as_deref()))?;
    Some(format!("CO-PROVIDER-{identifier}"))
}

fn tenderer_identity(tenderer: &RawSecopTenderer) -> Option<(String, String, String, String)> {
    let name = clean(tenderer.proveedor.as_deref())?.to_owned();
    let (scheme, identifier) = if let Some(code) = clean(tenderer.codigo_proveedor.as_deref()) {
        ("SECOP".to_owned(), code.to_owned())
    } else if let Some(nit) = clean(tenderer.nit_proveedor.as_deref()) {
        ("CO-NIT".to_owned(), nit.to_owned())
    } else {
        ("SECOP-NAME".to_owned(), name.clone())
    };

    Some((
        format!("CO-PROVIDER-{identifier}"),
        name,
        scheme,
        identifier,
    ))
}
