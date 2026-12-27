use std::collections::HashSet;

use serde_json::json;
use sha2::{Digest, Sha256};

use crate::ports::PopulationRepository;

use super::errors::{PopulationManifestError, PopulationRegistrationError};
use super::types::{PopulationManifest, RegisteredEvaluationPopulation};

fn validate_manifest(manifest: &PopulationManifest) -> Result<(), PopulationManifestError> {
    if manifest.name.trim().is_empty() {
        return Err(PopulationManifestError::EmptyName);
    }
    if manifest.version.trim().is_empty() {
        return Err(PopulationManifestError::EmptyVersion);
    }
    if manifest.members.is_empty() {
        return Err(PopulationManifestError::EmptyMembers);
    }

    let mut process_ids = HashSet::with_capacity(manifest.members.len());
    for (index, member) in manifest.members.iter().enumerate() {
        let process_id = member.process_id.trim();
        if process_id.is_empty() {
            return Err(PopulationManifestError::EmptyProcessId { index });
        }
        if !process_ids.insert(process_id.to_owned()) {
            return Err(PopulationManifestError::DuplicateProcessId {
                process_id: process_id.to_owned(),
            });
        }
    }
    Ok(())
}

pub(crate) fn manifest_hash(
    manifest: &PopulationManifest,
) -> Result<String, PopulationManifestError> {
    let bytes = serde_json::to_vec(manifest)?;
    let digest = Sha256::digest(bytes);
    Ok(format!("{digest:x}"))
}

pub async fn register_evaluation_population<P: PopulationRepository + ?Sized>(
    repository: &P,
    manifest: PopulationManifest,
) -> Result<RegisteredEvaluationPopulation, PopulationRegistrationError> {
    validate_manifest(&manifest)?;
    let hash = manifest_hash(&manifest)?;
    let criteria = manifest.effective_criteria();
    let metadata = if manifest.metadata.is_null() {
        json!({})
    } else {
        manifest.metadata.clone()
    };

    let population_id = repository
        .register_population(
            &manifest.name,
            &manifest.version,
            manifest.description.as_deref(),
            criteria,
            manifest.valid_from.as_deref(),
            manifest.valid_to.as_deref(),
            &hash,
            metadata,
        )
        .await?;

    for member in &manifest.members {
        let metadata = json!({
            "contract_type": member.contract_type.clone(),
            "entity": member.entity.clone(),
            "nit_entity": member.nit_entity.clone(),
            "status": member.status.clone(),
            "phase": member.phase.clone(),
            "adjudicated": member.adjudicated.clone(),
            "source_metadata": member.metadata.clone(),
        });
        repository
            .register_population_member(
                population_id,
                member.process_id.trim(),
                &member.inclusion_status,
                member.modality_raw.as_deref(),
                member.modality_normalized.as_deref(),
                member.subtype.as_deref(),
                member.publication_date.as_deref(),
                metadata,
            )
            .await?;
    }

    Ok(RegisteredEvaluationPopulation {
        population_id,
        manifest_hash: hash,
    })
}
