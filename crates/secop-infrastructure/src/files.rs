use std::fs;
use std::path::{Path, PathBuf};

use secop_application::{PackageWriter, RejectedProcess, StorageError};
use secop_domain::OcdsPackage;
use serde::Serialize;

#[derive(Debug, Default, Clone, Copy)]
pub struct FilePackageWriter;

impl FilePackageWriter {
    pub fn new() -> Self {
        Self
    }

    pub fn write_rejection_report(
        &self,
        rejections: &[RejectedProcess],
        output_path: &Path,
    ) -> Result<PathBuf, StorageError> {
        let rejection_path = rejection_path(output_path);
        let report = RejectionReport {
            source: "SECOP II / Datos Abiertos Colombia",
            rejections,
        };
        let content = serde_json::to_vec_pretty(&report).map_err(|error| {
            StorageError::new(format!("failed to serialize rejection report: {error}"))
        })?;
        write_bytes(&rejection_path, &content).map_err(|error| {
            StorageError::new(format!("failed to write rejection report: {error}"))
        })?;
        Ok(rejection_path)
    }
}

impl PackageWriter for FilePackageWriter {
    fn write(&self, package: &OcdsPackage, path: &Path) -> Result<(), StorageError> {
        let content = serde_json::to_vec_pretty(package).map_err(|error| {
            StorageError::new(format!("failed to serialize OCDS package: {error}"))
        })?;
        write_bytes(path, &content)
            .map_err(|error| StorageError::new(format!("failed to write OCDS package: {error}")))
    }
}

#[derive(Debug, Serialize)]
struct RejectionReport<'a> {
    source: &'static str,
    rejections: &'a [RejectedProcess],
}

fn write_bytes(path: &Path, content: &[u8]) -> std::io::Result<()> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty());
    if let Some(parent) = parent {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, content)
}

fn rejection_path(output_path: &Path) -> PathBuf {
    let mut path = output_path.to_owned();
    path.set_extension("errors.json");
    path
}

pub type JsonPackageWriter = FilePackageWriter;
