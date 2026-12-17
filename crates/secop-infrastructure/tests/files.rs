use std::fs;
use std::path::PathBuf;

use secop_application::PackageWriter;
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

fn unique_test_path(file_name: &str) -> PathBuf {
    std::env::temp_dir()
        .join(format!("vigia-sec-{}", std::process::id()))
        .join(file_name)
}
