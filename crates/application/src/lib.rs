pub mod evaluation_populations;
pub mod import_processes;
pub mod ports;

// Compatibility re-exports: the implementation now belongs to the import
// pipeline, while existing consumers keep their public module paths.
pub use import_processes::adaptation::process as adapt_process;
pub use import_processes::adaptation::relations as adapt_relations;
pub use import_processes::quality;

pub use adapt_process::{AdapterError, adapt_process};
pub use adapt_relations::{ProcessRelations, adapt_process_with_relations};
pub use evaluation_populations::{
    EvaluationPopulationMember, PopulationImportError, PopulationImportReceipt,
    PopulationImportStatus, PopulationManifest, PopulationManifestError,
    PopulationMemberImportReceipt, PopulationRegistrationError, RegisteredEvaluationPopulation,
    import_evaluation_population, register_evaluation_population,
};
pub use import_processes::{
    ImportPersistenceError, ImportTimings, PersistedImport, ProcessImport, RawImportData,
    RejectedProcess, build_process_package, build_process_package_with_relations,
    import_and_persist_page, import_and_persist_page_with_relations,
    import_and_persist_process_by_code_with_relations, import_and_persist_rows_with_relations,
    import_process_by_code_with_relations, import_process_page, import_process_page_with_relations,
    import_process_rows_with_relations, persist_import, write_process_package,
};
pub use ports::{
    AmendmentSource, AnalysisRepository, BidSource, ContractSource, DocumentSource,
    ExecutionSource, ImportReceipt, ImportRepository, PaaSource, PackageWriter, PaymentSource,
    PopulationRepository, ProcessSource, SourceError, StorageError, TendererSource,
};
pub use quality::{
    DateQuality, QualityDisposition, QualityEngine, QualityIssue, QualityRecord, QualityReport,
    QualitySeverity,
};
