mod awards;
mod competition;
mod contracts;
mod documents;
mod helpers;
mod milestones;
mod normalization;
mod payments;
mod planning;

use domain::{
    OcdsRelease, RawSecopAmendment, RawSecopBid, RawSecopContract, RawSecopDocument,
    RawSecopExecution, RawSecopPaa, RawSecopPayment, RawSecopProcess, RawSecopTenderer,
};

use crate::adapt_process::{AdapterError, adapt_process};

#[derive(Debug, Clone, Default)]
pub struct ProcessRelations {
    pub tenderers: Vec<RawSecopTenderer>,
    pub bids: Vec<RawSecopBid>,
    pub contracts: Vec<RawSecopContract>,
    pub amendments: Vec<RawSecopAmendment>,
    pub executions: Vec<RawSecopExecution>,
    pub payments: Vec<RawSecopPayment>,
    pub paa: Vec<RawSecopPaa>,
    pub related_processes: Vec<RawSecopProcess>,
    pub documents: Vec<RawSecopDocument>,
}

/// Enriches one process release with related SECOP rows already fetched in batch.
///
/// This function only uses verified relationships: process IDs for tenderers,
/// documents and PAA items, portfolio-linked process versions for award
/// resolution, contract IDs for amendments and execution rows, and the
/// contract's process reference for contracts. Missing relationships remain
/// absent rather than being inferred.
pub fn adapt_process_with_relations(
    process: &RawSecopProcess,
    relations: &ProcessRelations,
) -> Result<OcdsRelease, AdapterError> {
    let process = awards::process_with_related_award(process, &relations.related_processes);
    let mut release = adapt_process(&process)?;
    let process_id = helpers::required_process_id(&process)?;
    let portfolio_id = helpers::first_text(&[
        process.id_del_portafolio.as_deref(),
        process.id_portafolio.as_deref(),
    ]);
    let process_reference = helpers::first_text(&[
        process.referencia_del_proceso.as_deref(),
        process.referencia.as_deref(),
    ]);

    competition::enrich_tenderers(&mut release, &process_id, relations);
    planning::enrich_planning(
        &mut release,
        &process_id,
        portfolio_id.as_deref(),
        process_reference.as_deref(),
        relations,
    )?;
    competition::enrich_bids(
        &mut release,
        &process_id,
        portfolio_id.as_deref(),
        relations,
    )?;
    contracts::enrich_contracts(
        &mut release,
        &process_id,
        portfolio_id.as_deref(),
        relations,
    )?;
    documents::attach_process_documents(
        &mut release,
        &process_id,
        portfolio_id.as_deref(),
        relations,
    )?;
    awards::refresh_release_tags(&mut release);

    Ok(release)
}
