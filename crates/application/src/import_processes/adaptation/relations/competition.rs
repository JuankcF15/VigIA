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

        let bid_identity = bid_tenderer_identity(bid);
        let tenderers = bid_identity
            .as_ref()
            .map(|(id, _, _, _)| vec![OcdsSupplier { id: id.clone() }])
            .unwrap_or_default();
        if let Some(identity) = bid_identity.as_ref() {
            add_bid_tenderer_party(release, identity);
            if !release
                .tender
                .tenderers
                .iter()
                .any(|tenderer| tenderer.id == identity.0)
            {
                release.tender.tenderers.push(OcdsSupplier {
                    id: identity.0.clone(),
                });
            }
        }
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
        release.tender.number_of_tenderers = Some(bidder_count as u64);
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

fn bid_tenderer_identity(bid: &RawSecopBid) -> Option<(String, String, String, String)> {
    let (scheme, identifier) = if let Some(code) = clean(bid.c_digo_proveedor.as_deref()) {
        ("SECOP".to_owned(), code.to_owned())
    } else if let Some(nit) = clean(bid.nit_del_proveedor.as_deref()) {
        ("CO-NIT".to_owned(), nit.to_owned())
    } else {
        let name = clean(bid.nombre_proveedor.as_deref())?;
        ("SECOP-NAME".to_owned(), name.to_owned())
    };
    let name = clean(bid.nombre_proveedor.as_deref())
        .unwrap_or(identifier.as_str())
        .to_owned();
    Some((
        format!("CO-PROVIDER-{identifier}"),
        name,
        scheme,
        identifier,
    ))
}

fn add_bid_tenderer_party(release: &mut OcdsRelease, identity: &(String, String, String, String)) {
    let (id, name, scheme, identifier) = identity;
    if let Some(party) = release.parties.iter_mut().find(|party| party.id == *id) {
        if !party.roles.iter().any(|role| role == "tenderer") {
            party.roles.push("tenderer".to_owned());
        }
        return;
    }
    release.parties.push(OcdsParty {
        id: id.clone(),
        name: name.clone(),
        identifier: OcdsIdentifier {
            scheme: scheme.clone(),
            id: identifier.clone(),
        },
        roles: vec!["tenderer".to_owned()],
    });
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
