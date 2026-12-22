use std::fs;
use std::path::{Path, PathBuf};

use secop_application::{
    PackageWriter, QualityRecord, QualityReport, RejectedProcess, StorageError,
};
use secop_domain::OcdsPackage;
use serde::Serialize;

#[derive(Debug, Default, Clone, Copy)]
pub struct FilePackageWriter;

impl FilePackageWriter {
    pub fn new() -> Self {
        Self
    }

    pub fn write_quality_report(
        &self,
        reports: &[QualityReport],
        output_path: &Path,
    ) -> Result<PathBuf, StorageError> {
        let path = quality_path(output_path);
        let artifact = QualityArtifact {
            source: "SECOP II / Datos Abiertos Colombia",
            reports,
        };
        let content = serde_json::to_vec_pretty(&artifact).map_err(|error| {
            StorageError::new(format!("failed to serialize quality report: {error}"))
        })?;
        write_bytes(&path, &content).map_err(|error| {
            StorageError::new(format!("failed to write quality report: {error}"))
        })?;
        Ok(path)
    }

    pub fn write_quarantine_report(
        &self,
        records: &[QualityRecord],
        output_path: &Path,
    ) -> Result<PathBuf, StorageError> {
        let path = quarantine_path(output_path);
        let artifact = QuarantineArtifact {
            source: "SECOP II / Datos Abiertos Colombia",
            records,
        };
        let content = serde_json::to_vec_pretty(&artifact).map_err(|error| {
            StorageError::new(format!("failed to serialize quarantine report: {error}"))
        })?;
        write_bytes(&path, &content).map_err(|error| {
            StorageError::new(format!("failed to write quarantine report: {error}"))
        })?;
        Ok(path)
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
struct QualityArtifact<'a> {
    source: &'static str,
    reports: &'a [QualityReport],
}

#[derive(Debug, Serialize)]
struct QuarantineArtifact<'a> {
    source: &'static str,
    records: &'a [QualityRecord],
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

fn quality_path(output_path: &Path) -> PathBuf {
    sidecar_path(output_path, "quality")
}

fn quarantine_path(output_path: &Path) -> PathBuf {
    sidecar_path(output_path, "quarantine")
}

fn sidecar_path(output_path: &Path, suffix: &str) -> PathBuf {
    let stem = output_path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("secop-import");
    let parent = output_path.parent().unwrap_or_else(|| Path::new("."));
    let parent = if parent.file_name().and_then(|value| value.to_str()) == Some("normalized") {
        parent.parent().unwrap_or(parent).join("quality")
    } else {
        parent.to_owned()
    };
    parent.join(format!("{stem}.{suffix}.json"))
}

fn rejection_path(output_path: &Path) -> PathBuf {
    let mut path = output_path.to_owned();
    path.set_extension("errors.json");
    path
}

pub type JsonPackageWriter = FilePackageWriter;
