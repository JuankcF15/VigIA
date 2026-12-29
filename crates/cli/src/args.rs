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

#[derive(Debug, PartialEq, Eq)]
pub struct AnalyzeIndicatorsOptions {
    pub input: PathBuf,
    pub engine: String,
    pub population_id: Option<i64>,
    pub import_run_id: Option<i64>,
    pub data_snapshot_hash: Option<String>,
    pub configuration_hash: Option<String>,
    pub code_version: Option<String>,
    pub report: Option<PathBuf>,
}

pub fn parse_analyze_indicators_options(
    mut arguments: impl Iterator<Item = String>,
) -> Result<AnalyzeIndicatorsOptions> {
    let mut input = None;
    let mut engine = "native".to_owned();
    let mut population_id = None;
    let mut import_run_id = None;
    let mut data_snapshot_hash = None;
    let mut configuration_hash = None;
    let mut code_version = None;
    let mut report = None;

    while let Some(option) = arguments.next() {
        let mut value = || {
            arguments
                .next()
                .ok_or_else(|| anyhow::anyhow!("{option} requires a value"))
        };
        match option.as_str() {
            "--input" => {
                let value = value()?;
                if value.trim().is_empty() {
                    bail!("--input cannot be empty");
                }
                input = Some(PathBuf::from(value));
            }
            "--engine" => {
                engine = value()?;
                if !matches!(engine.as_str(), "native" | "cardinal") {
                    bail!("--engine must be native or cardinal");
                }
            }
            "--population-id" => {
                let value = value()?;
                population_id = Some(
                    value
                        .parse::<i64>()
                        .with_context(|| format!("invalid --population-id value: {value}"))?,
                );
            }
            "--import-run-id" => {
                let value = value()?;
                import_run_id = Some(
                    value
                        .parse::<i64>()
                        .with_context(|| format!("invalid --import-run-id value: {value}"))?,
                );
            }
            "--data-snapshot-hash" => data_snapshot_hash = Some(value()?),
            "--configuration-hash" => configuration_hash = Some(value()?),
            "--code-version" => code_version = Some(value()?),
            "--report" => report = Some(PathBuf::from(value()?)),
            _ => bail!("unexpected option: {option}"),
        }
    }

    Ok(AnalyzeIndicatorsOptions {
        input: input.context("--input is required")?,
        engine,
        population_id,
        import_run_id,
        data_snapshot_hash,
        configuration_hash,
        code_version,
        report,
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analyze_indicators_defaults_to_native_engine() {
        let options = parse_analyze_indicators_options(
            ["--input", "package.json"].into_iter().map(str::to_owned),
        )
        .expect("valid analysis options");

        assert_eq!(options.input, PathBuf::from("package.json"));
        assert_eq!(options.engine, "native");
        assert_eq!(options.population_id, None);
    }

    #[test]
    fn analyze_indicators_accepts_persistence_context() {
        let options = parse_analyze_indicators_options(
            [
                "--input",
                "package.json",
                "--engine",
                "cardinal",
                "--population-id",
                "42",
                "--import-run-id",
                "7",
                "--data-snapshot-hash",
                "sha256:input",
                "--configuration-hash",
                "sha256:config",
                "--code-version",
                "test",
                "--report",
                "report.json",
            ]
            .into_iter()
            .map(str::to_owned),
        )
        .expect("valid analysis options");

        assert_eq!(options.engine, "cardinal");
        assert_eq!(options.population_id, Some(42));
        assert_eq!(options.import_run_id, Some(7));
        assert_eq!(options.data_snapshot_hash.as_deref(), Some("sha256:input"));
        assert_eq!(options.configuration_hash.as_deref(), Some("sha256:config"));
        assert_eq!(options.code_version.as_deref(), Some("test"));
        assert_eq!(options.report, Some(PathBuf::from("report.json")));
    }

    #[test]
    fn analyze_indicators_rejects_unknown_engine() {
        let error = parse_analyze_indicators_options(
            ["--input", "package.json", "--engine", "other"]
                .into_iter()
                .map(str::to_owned),
        )
        .expect_err("unknown engine should fail");

        assert!(error.to_string().contains("native or cardinal"));
    }
}
