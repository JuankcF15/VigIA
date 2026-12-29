use std::sync::Mutex;

use application::{
    AmendmentSource, BidSource, ContractSource, DocumentSource, EvaluationPopulationMember,
    ExecutionSource, ImportReceipt, ImportRepository, PaaSource, PaymentSource,
    PopulationImportStatus, PopulationManifest, PopulationRepository, ProcessSource, SourceError,
    StorageError, TendererSource, import_evaluation_population, register_evaluation_population,
};
use async_trait::async_trait;
use domain::{
    RawSecopAmendment, RawSecopBid, RawSecopContract, RawSecopDocument, RawSecopExecution,
    RawSecopPaa, RawSecopPayment, RawSecopProcess, RawSecopTenderer,
};
use serde_json::{Value, json};

fn manifest(ids: &[&str]) -> PopulationManifest {
    PopulationManifest {
        name: "population-test".to_owned(),
        version: "v1".to_owned(),
        description: Some("test population".to_owned()),
        criteria: json!({"publication_window": {"start": "2024-01-01"}}),
        population_definition: None,
        summary: None,
        valid_from: Some("2024-01-01".to_owned()),
        valid_to: Some("2025-12-31".to_owned()),
        metadata: json!({"source": "fixture"}),
        members: ids
            .iter()
            .map(|id| EvaluationPopulationMember {
                process_id: (*id).to_owned(),
                inclusion_status: "included".to_owned(),
                modality_raw: Some("Licitación pública".to_owned()),
                modality_normalized: Some("licitacion_publica_general".to_owned()),
                subtype: Some("Obra".to_owned()),
                contract_type: Some("Obra".to_owned()),
                entity: Some("Entidad de prueba".to_owned()),
                nit_entity: Some("900123456".to_owned()),
                status: Some("Publicado".to_owned()),
                phase: Some("Selección".to_owned()),
                adjudicated: Some("No".to_owned()),
                publication_date: Some("2025-01-01T00:00:00".to_owned()),
                metadata: json!({}),
            })
            .collect(),
    }
}

#[derive(Default)]
struct RecordingPopulationRepository {
    registered: Mutex<Vec<(String, String, String)>>,
    members: Mutex<Vec<String>>,
    statuses: Mutex<Vec<(String, String)>>,
}

#[async_trait]
impl PopulationRepository for RecordingPopulationRepository {
    async fn register_population(
        &self,
        name: &str,
        version: &str,
        _description: Option<&str>,
        _criteria: Value,
        _valid_from: Option<&str>,
        _valid_to: Option<&str>,
        manifest_hash: &str,
        _metadata: Value,
    ) -> Result<i64, StorageError> {
        self.registered.lock().unwrap().push((
            name.to_owned(),
            version.to_owned(),
            manifest_hash.to_owned(),
        ));
        Ok(7)
    }

    async fn register_population_member(
        &self,
        _population_id: i64,
        process_id: &str,
        _inclusion_status: &str,
        _modality_raw: Option<&str>,
        _modality_normalized: Option<&str>,
        _subtype: Option<&str>,
        _publication_date: Option<&str>,
        _metadata: Value,
    ) -> Result<(), StorageError> {
        self.members.lock().unwrap().push(process_id.to_owned());
        Ok(())
    }

    async fn update_population_member_import_status(
        &self,
        _population_id: i64,
        process_id: &str,
        import_status: &str,
        _quality_status: Option<&str>,
        _reason: Option<&str>,
        _metadata: Value,
    ) -> Result<(), StorageError> {
        self.statuses
            .lock()
            .unwrap()
            .push((process_id.to_owned(), import_status.to_owned()));
        Ok(())
    }
}

#[derive(Default)]
struct RecordingImportRepository {
    calls: Mutex<usize>,
}

#[async_trait]
impl ImportRepository for RecordingImportRepository {
    async fn create_import_batch(
        &self,
        _population_id: Option<i64>,
        _command: &str,
    ) -> Result<i64, StorageError> {
        Ok(99)
    }

    async fn persist_import(
        &self,
        import: &application::ProcessImport,
        import_batch_id: i64,
    ) -> Result<ImportReceipt, StorageError> {
        let mut calls = self.calls.lock().unwrap();
        *calls += 1;
        Ok(ImportReceipt {
            import_id: *calls as i64,
            import_batch_id,
            status: "completed".to_owned(),
            raw_records: import.raw.processes.len(),
            release_count: import.package.releases.len(),
            quality_report_count: import.quality_reports.len(),
            rejection_count: import.rejections.len(),
        })
    }

    async fn complete_import_batch(
        &self,
        _import_batch_id: i64,
        _status: &str,
    ) -> Result<(), StorageError> {
        Ok(())
    }
}

struct FixtureSource {
    failing_id: Option<String>,
    paa_failure: bool,
}

fn fixture_process(id: &str) -> RawSecopProcess {
    serde_json::from_value(json!({
        "id_del_proceso": id,
        "entidad": "Entidad de prueba",
        "nit_entidad": "900123456",
        "nombre_del_procedimiento": "Proceso de prueba",
        "fecha_de_publicacion_del": "2025-01-01"
    }))
    .expect("fixture process should deserialize")
}

#[async_trait]
impl ProcessSource for FixtureSource {
    async fn fetch_page(
        &self,
        _offset: u64,
        _limit: u32,
    ) -> Result<Vec<RawSecopProcess>, SourceError> {
        Ok(Vec::new())
    }

    async fn fetch_by_id(&self, process_id: &str) -> Result<Option<RawSecopProcess>, SourceError> {
        if self.failing_id.as_deref() == Some(process_id) {
            return Err(SourceError::new("fixture source failure"));
        }
        Ok(Some(fixture_process(process_id)))
    }
}

#[async_trait]
impl BidSource for FixtureSource {
    async fn fetch_for_processes(&self, _ids: &[String]) -> Result<Vec<RawSecopBid>, SourceError> {
        Ok(Vec::new())
    }
}

#[async_trait]
impl ContractSource for FixtureSource {
    async fn fetch_for_processes(
        &self,
        _ids: &[String],
    ) -> Result<Vec<RawSecopContract>, SourceError> {
        Ok(Vec::new())
    }
}

#[async_trait]
impl TendererSource for FixtureSource {
    async fn fetch_for_processes(
        &self,
        _ids: &[String],
    ) -> Result<Vec<RawSecopTenderer>, SourceError> {
        Ok(Vec::new())
    }
}

#[async_trait]
impl AmendmentSource for FixtureSource {
    async fn fetch_for_contracts(
        &self,
        _ids: &[String],
    ) -> Result<Vec<RawSecopAmendment>, SourceError> {
        Ok(Vec::new())
    }
}

#[async_trait]
impl ExecutionSource for FixtureSource {
    async fn fetch_for_contracts(
        &self,
        _ids: &[String],
    ) -> Result<Vec<RawSecopExecution>, SourceError> {
        Ok(Vec::new())
    }
}

#[async_trait]
impl PaymentSource for FixtureSource {
    async fn fetch_for_contracts(
        &self,
        _ids: &[String],
    ) -> Result<Vec<RawSecopPayment>, SourceError> {
        Ok(Vec::new())
    }
}

#[async_trait]
impl PaaSource for FixtureSource {
    async fn fetch_for_processes(&self, _ids: &[String]) -> Result<Vec<RawSecopPaa>, SourceError> {
        Ok(Vec::new())
    }

    async fn fetch_for_process_contexts(
        &self,
        _processes: &[RawSecopProcess],
    ) -> Result<Vec<RawSecopPaa>, SourceError> {
        if self.paa_failure {
            return Err(SourceError::new("PAA fixture timeout"));
        }
        Ok(Vec::new())
    }
}

#[async_trait]
impl DocumentSource for FixtureSource {
    async fn fetch_for_processes(
        &self,
        _ids: &[String],
    ) -> Result<Vec<RawSecopDocument>, SourceError> {
        Ok(Vec::new())
    }

    async fn fetch_for_contracts(
        &self,
        _ids: &[String],
    ) -> Result<Vec<RawSecopDocument>, SourceError> {
        Ok(Vec::new())
    }
}

#[test]
fn accepts_reference_population_member_field_names() {
    let parsed: PopulationManifest = serde_json::from_value(json!({
        "name": "population-test",
        "version": "v2",
        "members": [{
            "process_id": "P-1",
            "modality_group": "licitacion_publica_general",
            "contract_type": "Obra",
            "contract_subtype": "No Definido",
            "publication_date": "2025-01-01"
        }]
    }))
    .expect("reference member shape should deserialize");

    assert_eq!(
        parsed.members[0].modality_normalized.as_deref(),
        Some("licitacion_publica_general")
    );
    assert_eq!(parsed.members[0].subtype.as_deref(), Some("No Definido"));
    assert_eq!(parsed.members[0].contract_type.as_deref(), Some("Obra"));
}

#[tokio::test]
async fn registers_the_manifest_and_members_without_using_a_process_source() {
    let repository = RecordingPopulationRepository::default();
    let result = register_evaluation_population(&repository, manifest(&["P-2", "P-1"]))
        .await
        .expect("manifest should register");

    assert_eq!(result.population_id, 7);
    assert_eq!(
        repository.members.lock().unwrap().as_slice(),
        &["P-2", "P-1"]
    );
    assert_eq!(repository.registered.lock().unwrap().len(), 1);
    assert!(!repository.registered.lock().unwrap()[0].2.is_empty());
}

#[tokio::test]
async fn imports_members_in_process_id_order_and_records_failures_per_member() {
    let population_repository = RecordingPopulationRepository::default();
    let import_repository = RecordingImportRepository::default();
    let source = FixtureSource {
        failing_id: Some("P-2".to_owned()),
        paa_failure: false,
    };

    let receipt = import_evaluation_population(
        &source,
        &import_repository,
        &population_repository,
        manifest(&["P-3", "P-2", "P-1"]),
    )
    .await
    .expect("population import should return a batch receipt");

    assert_eq!(receipt.total_members, 3);
    assert_eq!(receipt.imported_members, 2);
    assert_eq!(receipt.failed_members, 1);
    assert_eq!(receipt.statuses[0].process_id, "P-1");
    assert_eq!(receipt.statuses[1].process_id, "P-2");
    assert_eq!(receipt.statuses[1].status, PopulationImportStatus::Failed);
    assert_eq!(receipt.statuses[2].process_id, "P-3");
    assert_eq!(
        *import_repository.calls.lock().unwrap(),
        2,
        "the process importer should be reused for successful members"
    );
}

#[tokio::test]
async fn treats_a_paa_source_failure_as_a_partial_import() {
    let population_repository = RecordingPopulationRepository::default();
    let import_repository = RecordingImportRepository::default();
    let source = FixtureSource {
        failing_id: None,
        paa_failure: true,
    };

    let receipt = import_evaluation_population(
        &source,
        &import_repository,
        &population_repository,
        manifest(&["P-1"]),
    )
    .await
    .expect("a PAA failure should not abort the process import");

    assert_eq!(receipt.imported_members, 0);
    assert_eq!(receipt.partial_members, 1);
    assert_eq!(receipt.failed_members, 0);
    assert_eq!(receipt.statuses[0].status, PopulationImportStatus::Partial);
    assert_eq!(receipt.statuses[0].import_id, Some(1));
    assert!(
        receipt.statuses[0]
            .error
            .as_deref()
            .unwrap()
            .contains("PAA")
    );
}
