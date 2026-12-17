use std::cell::Cell;
use std::path::Path;

use secop_application::import_processes::{
    build_process_package, import_process_page, write_process_package,
};
use secop_application::{PackageWriter, ProcessSource, SourceError, StorageError};
use secop_domain::{OcdsPackage, RawSecopProcess};
use serde_json::json;

fn process(value: serde_json::Value) -> RawSecopProcess {
    serde_json::from_value(value).expect("test process should be valid")
}

#[test]
fn combines_valid_rows_and_reports_rejected_rows() {
    let rows = vec![
        process(json!({
            "id_del_proceso": "P-1",
            "id_del_portafolio": "B-1",
            "entidad": "Entidad 1",
            "nit_entidad": "900123456",
            "nombre_del_procedimiento": "Compra 1",
            "fecha_de_publicacion_del": "2026-01-01"
        })),
        process(json!({
            "entidad": "Entidad sin identificador",
            "nit_entidad": "900123456",
            "nombre_del_procedimiento": "Compra inválida",
            "fecha_de_publicacion_del": "2026-01-01"
        })),
    ];

    let import = build_process_package(&rows).expect("one valid row should be enough");

    assert_eq!(import.package.version, "1.1");
    assert_eq!(import.package.releases.len(), 1);
    assert_eq!(import.package.releases[0].id, "B-1");
    assert_eq!(import.rejections.len(), 1);
    assert_eq!(import.rejections[0].row_index, 1);
}

struct FakeSource {
    rows: Vec<RawSecopProcess>,
}

impl ProcessSource for FakeSource {
    fn fetch_page(&self, _offset: u64, _limit: u32) -> Result<Vec<RawSecopProcess>, SourceError> {
        Ok(self.rows.clone())
    }
}

struct FakeWriter {
    writes: Cell<usize>,
}

impl PackageWriter for FakeWriter {
    fn write(&self, package: &OcdsPackage, _path: &Path) -> Result<(), StorageError> {
        assert_eq!(package.version, "1.1");
        self.writes.set(self.writes.get() + 1);
        Ok(())
    }
}

#[test]
fn runs_the_import_and_storage_ports_without_infrastructure_types() {
    let source = FakeSource {
        rows: vec![process(json!({
            "id_del_proceso": "P-PORT",
            "entidad": "Entidad",
            "nit_entidad": "900123456",
            "nombre_del_procedimiento": "Compra",
            "fecha_de_publicacion_del": "2026-01-01"
        }))],
    };
    let writer = FakeWriter {
        writes: Cell::new(0),
    };

    let import = import_process_page(&source, 25, 10).expect("source port should be used");
    write_process_package(&writer, &import, Path::new("ignored.json"))
        .expect("writer port should be used");

    assert_eq!(import.imported_rows, 1);
    assert_eq!(writer.writes.get(), 1);
}

#[test]
fn rejects_an_empty_page_without_creating_an_invalid_package() {
    let error = build_process_package(&[]).expect_err("empty pages should be rejected");

    assert!(error.to_string().contains("no process rows"));
}

#[test]
fn rejects_a_page_when_all_rows_are_invalid() {
    let rows = vec![process(json!({"entidad": "Sin proceso"}))];

    let error = build_process_package(&rows).expect_err("invalid pages should be rejected");

    assert!(error.to_string().contains("no valid process rows"));
}
