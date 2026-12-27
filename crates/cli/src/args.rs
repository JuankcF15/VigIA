use std::path::PathBuf;

use anyhow::{Context, Result, bail};

#[derive(Debug, PartialEq, Eq)]
pub struct ImportByCodeOptions {
    pub code: String,
    pub output: PathBuf,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ImportOptions {
    pub offset: u64,
    pub limit: Option<u32>,
    pub output: PathBuf,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PopulationOptions {
    pub manifest: PathBuf,
    pub report: Option<PathBuf>,
}

pub fn parse_import_by_code_options(
    mut arguments: impl Iterator<Item = String>,
) -> Result<ImportByCodeOptions> {
    let mut code = None;
    let mut output = PathBuf::from("data/normalized/secop-process.json");

    while let Some(option) = arguments.next() {
        match option.as_str() {
            "--code" => {
                let value = arguments
                    .next()
                    .context("--code requires a process identifier")?;
                if value.trim().is_empty() {
                    bail!("--code cannot be empty");
                }
                code = Some(value);
            }
            "--output" => {
                let value = arguments.next().context("--output requires a file path")?;
                if value.trim().is_empty() {
                    bail!("--output cannot be empty");
                }
                output = PathBuf::from(value);
            }
            _ => bail!("unexpected option: {option}"),
        }
    }

    let code = code.context("--code is required")?;
    Ok(ImportByCodeOptions { code, output })
}

pub fn parse_population_options(
    mut arguments: impl Iterator<Item = String>,
) -> Result<PopulationOptions> {
    let mut manifest = None;
    let mut report = None;

    while let Some(option) = arguments.next() {
        match option.as_str() {
            "--manifest" => {
                let value = arguments
                    .next()
                    .context("--manifest requires a file path")?;
                if value.trim().is_empty() {
                    bail!("--manifest cannot be empty");
                }
                manifest = Some(PathBuf::from(value));
            }
            "--report" => {
                let value = arguments.next().context("--report requires a file path")?;
                if value.trim().is_empty() {
                    bail!("--report cannot be empty");
                }
                report = Some(PathBuf::from(value));
            }
            _ => bail!("unexpected option: {option}"),
        }
    }

    Ok(PopulationOptions {
        manifest: manifest.context("--manifest is required")?,
        report,
    })
}

pub fn parse_import_options(mut arguments: impl Iterator<Item = String>) -> Result<ImportOptions> {
    let mut offset = 0;
    let mut limit = None;
    let mut output = PathBuf::from("data/normalized/secop-processes-page-0.json");

    while let Some(option) = arguments.next() {
        match option.as_str() {
            "--offset" => {
                let value = arguments
                    .next()
                    .context("--offset requires a non-negative integer")?;
                offset = value
                    .parse::<u64>()
                    .with_context(|| format!("invalid --offset value: {value}"))?;
            }
            "--limit" => {
                let value = arguments
                    .next()
                    .context("--limit requires a positive integer")?;
                let parsed = value
                    .parse::<u32>()
                    .with_context(|| format!("invalid --limit value: {value}"))?;
                validate_limit(parsed)?;
                limit = Some(parsed);
            }
            "--output" => {
                let value = arguments.next().context("--output requires a file path")?;
                if value.trim().is_empty() {
                    bail!("--output cannot be empty")
                }
                output = PathBuf::from(value);
            }
            _ => bail!("unexpected option: {option}"),
        }
    }

    Ok(ImportOptions {
        offset,
        limit,
        output,
    })
}

pub fn parse_limit(mut arguments: impl Iterator<Item = String>) -> Result<Option<u32>> {
    let Some(option) = arguments.next() else {
        return Ok(None);
    };
    if option != "--limit" {
        bail!("unexpected option: {option}; expected --limit N")
    }

    let value = arguments
        .next()
        .context("--limit requires a positive integer")?;
    let limit = value
        .parse::<u32>()
        .with_context(|| format!("invalid --limit value: {value}"))?;
    validate_limit(limit)?;
    if arguments.next().is_some() {
        bail!("too many arguments")
    }

    Ok(Some(limit))
}

fn validate_limit(limit: u32) -> Result<()> {
    if limit == 0 || limit > 50_000 {
        bail!("--limit must be between 1 and 50000")
    }
    Ok(())
}
