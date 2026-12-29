pub mod adaptation;
pub mod quality;

mod fetch;
mod output;
mod package;
mod quality_helpers;
mod relations;
mod types;
mod use_case;

pub use adaptation::relations::ProcessRelations;

pub use fetch::{
    import_process_by_code_with_relations, import_process_page, import_process_page_with_relations,
};
pub use output::write_process_package;
pub use package::{build_process_package, build_process_package_with_relations};

pub use relations::import_process_rows_with_relations;
pub use types::{ImportTimings, ProcessImport, RawImportData, RejectedProcess};
pub use use_case::{
    ImportPersistenceError, PersistedImport, import_and_persist_page,
    import_and_persist_page_with_relations, import_and_persist_process_by_code_with_relations,
    import_and_persist_process_by_code_with_relations_in_batch,
    import_and_persist_rows_with_relations, persist_import, persist_import_in_batch,
};
