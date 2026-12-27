use std::{fs, path::Path, time::Instant};

use anyhow::{Context, Result, bail};
use application::{
    PersistedImport, PopulationManifest, import_and_persist_page,
    import_and_persist_page_with_relations, import_and_persist_process_by_code_with_relations,
    import_evaluation_population, register_evaluation_population, write_process_package,
};
use cli::args::{
    parse_import_by_code_options, parse_import_options, parse_limit, parse_population_options,
};
use infrastructure::files::FilePackageWriter;
use infrastructure::postgres::PostgresRepository;
use infrastructure::secop_client::SocrataClient;
use infrastructure::socrata_config::SocrataConfig;

#[tokio::main]
async fn main() {
    if let Err(error) = run().await {
        eprintln!("cli: {error:#}");
        std::process::exit(1);
    }
}

async fn run() -> Result<()> {
    let mut arguments = std::env::args().skip(1);
    let command = arguments.next().unwrap_or_default();

    match command.as_str() {
        "fetch-processes" => fetch_processes(arguments).await,
        "fetch-contracts" => fetch_contracts(arguments).await,
        "import-processes" | "import-processes-enriched" => import_processes(arguments, true).await,
        "import-processes-basic" => import_processes(arguments, false).await,
        "import-process-by-code" | "import-process" => import_process_by_code(arguments).await,
        "register-evaluation-population" => register_evaluation_population_command(arguments).await,
        "import-evaluation-population" => import_evaluation_population_command(arguments).await,
        _ => {
            print_usage();
            bail!("unknown or missing command")
        }
    }
}

async fn fetch_processes(arguments: impl Iterator<Item = String>) -> Result<()> {
    let limit = parse_limit(arguments)?;
    let config = SocrataConfig::from_env().context("failed to load Socrata configuration")?;
    let limit = limit.unwrap_or(config.page_size());
    let client = SocrataClient::new(config).context("failed to create Socrata client")?;
    let rows = client
        .fetch_processes_page(0, limit)
        .await
        .context("failed to fetch SECOP II processes")?;

    println!("{}", serde_json::to_string_pretty(&rows)?);
    Ok(())
}

async fn fetch_contracts(arguments: impl Iterator<Item = String>) -> Result<()> {
    let limit = parse_limit(arguments)?;
    let config = SocrataConfig::from_env().context("failed to load Socrata configuration")?;
    let limit = limit.unwrap_or(config.page_size());
    let client = SocrataClient::new(config).context("failed to create Socrata client")?;
    let rows = client
        .fetch_contracts_page(0, limit)
        .await
        .context("failed to fetch SECOP II contracts")?;

    println!("{}", serde_json::to_string_pretty(&rows)?);
    Ok(())
}

async fn import_processes(arguments: impl Iterator<Item = String>, enriched: bool) -> Result<()> {
    let options = parse_import_options(arguments)?;
    let config = SocrataConfig::from_env().context("failed to load Socrata configuration")?;
    let limit = options.limit.unwrap_or(config.page_size());
    let client = SocrataClient::new(config).context("failed to create Socrata client")?;
    let repository = PostgresRepository::from_env()
        .await
        .context("failed to connect to PostgreSQL; set DATABASE_URL")?;
    let persisted = if enriched {
        import_and_persist_page_with_relations(&client, &repository, options.offset, limit).await
    } else {
        import_and_persist_page(&client, &repository, options.offset, limit).await
    }
    .context("failed to import and persist OCDS process package")?;

    write_import_outputs(persisted, options.output)
}

async fn register_evaluation_population_command(
    arguments: impl Iterator<Item = String>,
) -> Result<()> {
    let options = parse_population_options(arguments)?;
    let manifest = read_population_manifest(&options.manifest)?;
    let repository = PostgresRepository::from_env()
        .await
        .context("failed to connect to PostgreSQL; set DATABASE_URL")?;
    let registered = register_evaluation_population(&repository, manifest)
        .await
        .context("failed to register evaluation population")?;
    emit_json_report(serde_json::to_string_pretty(&registered)?, options.report)
}

async fn import_evaluation_population_command(
    arguments: impl Iterator<Item = String>,
) -> Result<()> {
    let options = parse_population_options(arguments)?;
    let manifest = read_population_manifest(&options.manifest)?;
    let config = SocrataConfig::from_env().context("failed to load Socrata configuration")?;
    let client = SocrataClient::new(config).context("failed to create Socrata client")?;
    let repository = PostgresRepository::from_env()
        .await
        .context("failed to connect to PostgreSQL; set DATABASE_URL")?;
    let receipt = import_evaluation_population(&client, &repository, &repository, manifest)
        .await
        .context("failed to import evaluation population")?;
    emit_json_report(serde_json::to_string_pretty(&receipt)?, options.report)
}

fn read_population_manifest(path: &Path) -> Result<PopulationManifest> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("failed to read population manifest {}", path.display()))?;
    serde_json::from_str(&content)
        .with_context(|| format!("invalid population manifest JSON {}", path.display()))
}

fn emit_json_report(content: String, report: Option<std::path::PathBuf>) -> Result<()> {
    if let Some(path) = report {
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            fs::create_dir_all(parent).with_context(|| {
                format!("failed to create report directory {}", parent.display())
            })?;
        }
        fs::write(&path, format!("{content}\n"))
            .with_context(|| format!("failed to write report {}", path.display()))?;
    }
    println!("{content}");
    Ok(())
}

async fn import_process_by_code(arguments: impl Iterator<Item = String>) -> Result<()> {
    let options = parse_import_by_code_options(arguments)?;
    let config = SocrataConfig::from_env().context("failed to load Socrata configuration")?;
    let client = SocrataClient::new(config).context("failed to create Socrata client")?;
    let repository = PostgresRepository::from_env()
        .await
        .context("failed to connect to PostgreSQL; set DATABASE_URL")?;
    let persisted =
        import_and_persist_process_by_code_with_relations(&client, &repository, &options.code)
            .await
            .context("failed to import and persist OCDS process package by code")?;

    write_import_outputs(persisted, options.output)
}

fn write_import_outputs(persisted: PersistedImport, output: std::path::PathBuf) -> Result<()> {
    let PersistedImport { import, receipt } = persisted;
    let database = receipt;
    let imported_rows = import.imported_rows;
    let rejected_rows = import.rejections.len();
    let mut timings = import.timings.clone();
    let write_started = Instant::now();
    let writer = FilePackageWriter::new();

    let operation_started = Instant::now();
    write_process_package(&writer, &import, &output)
        .context("failed to persist OCDS process package")?;
    timings.package_write_us = operation_started.elapsed().as_micros() as u64;

    let operation_started = Instant::now();
    let quality_path = writer
        .write_quality_report(&import.quality_reports, &output)
        .map_err(|error| anyhow::anyhow!(error))?;
    timings.quality_write_us = operation_started.elapsed().as_micros() as u64;

    let operation_started = Instant::now();
    let quarantine_path = writer
        .write_quarantine_report(&import.quarantine, &output)
        .map_err(|error| anyhow::anyhow!(error))?;
    timings.quarantine_write_us = operation_started.elapsed().as_micros() as u64;

    let rejection_path = if import.rejections.is_empty() {
        None
    } else {
        let operation_started = Instant::now();
        let path = writer
            .write_rejection_report(&import.rejections, &output)
            .map_err(|error| anyhow::anyhow!(error))?;
        timings.rejection_write_us = operation_started.elapsed().as_micros() as u64;
        Some(path)
    };
    timings.total_us = timings
        .total_us
        .saturating_add(write_started.elapsed().as_micros() as u64);

    println!(
        "{}",
        serde_json::json!({
            "output": output,
            "database": database,
            "imported_rows": imported_rows,
            "rejected_rows": rejected_rows,
            "rejection_report": rejection_path,
            "quality_report": quality_path,
            "quarantine_report": quarantine_path,
            "timings_us": timings,
        })
    );
    Ok(())
}

fn print_usage() {
    eprintln!("Usage: secop fetch-processes [--limit N]");
    eprintln!("       secop fetch-contracts [--limit N]");
    eprintln!("       import-processes [--offset N] [--limit N] [--output PATH]");
    eprintln!("       import-processes-basic [--offset N] [--limit N] [--output PATH]");
    eprintln!("       import-process-by-code --code CO1.REQ.ID [--output PATH]");
    eprintln!("       import-process --code CO1.REQ.ID [--output PATH]");
    eprintln!("       register-evaluation-population --manifest PATH [--report PATH]");
    eprintln!("       import-evaluation-population --manifest PATH [--report PATH]");
}
