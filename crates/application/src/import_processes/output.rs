use anyhow::Result;
use std::path::Path;

use crate::ports::PackageWriter;

use super::types::ProcessImport;

pub fn write_process_package<W: PackageWriter>(
    writer: &W,
    import: &ProcessImport,
    output_path: &Path,
) -> Result<()> {
    writer
        .write(&import.package, output_path)
        .map_err(|error| anyhow::anyhow!(error))
}
