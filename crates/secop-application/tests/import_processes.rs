use std::cell::Cell;
use std::path::Path;

use async_trait::async_trait;
use secop_application::import_processes::{
    build_process_package, build_process_package_with_relations, import_process_page,
    write_process_package,
};
use secop_application::{PackageWriter, ProcessSource, SourceError, StorageError};
use secop_domain::{OcdsPackage, RawSecopBid, RawSecopProcess};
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
    assert_eq!(import.package.releases[0].id, "secop-P-1-snapshot");
    assert_eq!(import.rejections.len(), 1);
    assert_eq!(import.rejections[0].row_index, 1);
    assert_eq!(import.raw.processes.len(), 2);
}

struct FakeSource {
    rows: Vec<RawSecopProcess>,
}

#[async_trait]
impl ProcessSource for FakeSource {
    async fn fetch_page(
        &self,
        _offset: u64,
        _limit: u32,
    ) -> Result<Vec<RawSecopProcess>, SourceError> {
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

#[tokio::test]
async fn runs_the_import_and_storage_ports_without_infrastructure_types() {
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

    let import = import_process_page(&source, 25, 10)
        .await
        .expect("source port should be used");
    write_process_package(&writer, &import, Path::new("ignored.json"))
        .expect("writer port should be used");

    assert_eq!(import.imported_rows, 1);
    assert_eq!(writer.writes.get(), 1);
}

#[test]
fn declares_the_bids_extension_only_when_bids_are_present() {
    let rows = vec![process(json!({
        "id_del_proceso": "P-BIDS",
        "entidad": "Entidad",
        "nit_entidad": "900123456",
        "nombre_del_procedimiento": "Compra con ofertas",
        "fecha_de_publicacion_del": "2026-01-01"
    }))];
    let relations = secop_application::ProcessRelations {
        bids: vec![RawSecopBid {
            id_del_proceso_de_compra: Some("P-BIDS".to_owned()),
            identificador_de_la_oferta: Some("BID-1".to_owned()),
            nombre_proveedor: Some("Proveedor".to_owned()),
            ..Default::default()
        }],
        ..Default::default()
    };

    let import = build_process_package_with_relations(&rows, &relations)
        .expect("process with a bid should be adapted");

    assert_eq!(
        import.package.extensions,
        vec![
            "https://raw.githubusercontent.com/open-contracting-extensions/ocds_bid_extension/v1.1.5/extension.json"
        ]
    );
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
