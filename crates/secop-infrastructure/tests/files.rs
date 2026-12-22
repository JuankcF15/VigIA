use std::fs;
use std::path::PathBuf;

use secop_application::{PackageWriter, QualityReport};
use secop_domain::{OcdsPackage, OcdsPublisher};
use secop_infrastructure::files::FilePackageWriter;

#[test]
fn writes_a_typed_ocds_package_to_disk() {
    let output = unique_test_path("package.json");
    let package = OcdsPackage {
        uri: "https://example.test/package".to_owned(),
        version: "1.1".to_owned(),
        published_date: "2026-01-01T00:00:00.000Z".to_owned(),
        publisher: OcdsPublisher {
            name: "Test publisher".to_owned(),
            uri: "https://example.test".to_owned(),
        },
        license: "https://creativecommons.org/licenses/by/4.0/".to_owned(),
        extensions: Vec::new(),
        releases: Vec::new(),
    };

    FilePackageWriter::new()
        .write(&package, &output)
        .expect("typed package should be written");

    let content = fs::read_to_string(&output).expect("written package should be readable");
    let json: serde_json::Value = serde_json::from_str(&content).expect("package should be JSON");
    assert_eq!(json["version"], "1.1");
    assert!(json["releases"].is_array());

    let _ = fs::remove_file(output);
}

#[test]
fn writes_quality_and_quarantine_sidecars_next_to_the_data_layers() {
    let root = std::env::temp_dir().join(format!("vigia-quality-{}", std::process::id()));
    let output = root.join("normalized/secop-enriched-page-0.json");
    let report = QualityReport::new("secop-processes");
    let writer = FilePackageWriter::new();

    let quality = writer
        .write_quality_report(&[report], &output)
        .expect("quality report should be written");
    let quarantine = writer
        .write_quarantine_report(&[], &output)
        .expect("quarantine report should be written");

    assert_eq!(
        quality,
        root.join("quality/secop-enriched-page-0.quality.json")
    );
    assert_eq!(
        quarantine,
        root.join("quality/secop-enriched-page-0.quarantine.json")
    );
    assert!(quality.exists());
    assert!(quarantine.exists());
    let _: serde_json::Value =
        serde_json::from_slice(&fs::read(&quality).expect("quality report should be readable"))
            .expect("quality report should be JSON");

    let _ = fs::remove_dir_all(root);
}

fn unique_test_path(file_name: &str) -> PathBuf {
    std::env::temp_dir()
        .join(format!("vigia-sec-{}", std::process::id()))
        .join(file_name)
}
