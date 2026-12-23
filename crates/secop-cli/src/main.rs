use std::time::Instant;

use anyhow::{Context, Result, bail};
use secop_application::{
    ImportRepository, ProcessImport, import_process_by_code_with_relations, import_process_page,
    import_process_page_with_relations, write_process_package,
};
use secop_cli::args::{parse_import_by_code_options, parse_import_options, parse_limit};
use secop_infrastructure::files::FilePackageWriter;
use secop_infrastructure::postgres::PostgresRepository;
use secop_infrastructure::secop_client::SocrataClient;
use secop_infrastructure::socrata_config::SocrataConfig;

#[tokio::main]
async fn main() {
    if let Err(error) = run().await {
        eprintln!("secop-cli: {error:#}");
        std::process::exit(1);
    }
}

async fn run() -> Result<()> {
    let mut arguments = std::env::args().skip(1);
    let command = arguments.next().unwrap_or_default();

    match command.as_str() {
        "fetch-processes" => fetch_processes(arguments).await,
        "fetch-contracts" => fetch_contracts(arguments).await,
        "import-processes" => import_processes(arguments, false).await,
        "import-processes-enriched" => import_processes(arguments, true).await,
        "import-process-by-code" | "import-process" => import_process_by_code(arguments).await,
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
    let import = if enriched {
        import_process_page_with_relations(&client, options.offset, limit).await
    } else {
        import_process_page(&client, options.offset, limit).await
    }
    .context("failed to build OCDS process package")?;
    let repository = PostgresRepository::from_env()
        .await
        .context("failed to connect to PostgreSQL; set DATABASE_URL")?;
    persist_import(import, options.output, &repository).await
}

async fn import_process_by_code(arguments: impl Iterator<Item = String>) -> Result<()> {
    let options = parse_import_by_code_options(arguments)?;
    let config = SocrataConfig::from_env().context("failed to load Socrata configuration")?;
    let client = SocrataClient::new(config).context("failed to create Socrata client")?;
    let import = import_process_by_code_with_relations(&client, &options.code)
        .await
        .context("failed to build OCDS process package by code")?;
    let repository = PostgresRepository::from_env()
        .await
        .context("failed to connect to PostgreSQL; set DATABASE_URL")?;
    persist_import(import, options.output, &repository).await
}

async fn persist_import(
    import: ProcessImport,
    output: std::path::PathBuf,
    repository: &PostgresRepository,
) -> Result<()> {
    let database = repository
        .persist_import(&import)
        .await
        .context("failed to persist import in PostgreSQL")?;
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
    eprintln!("       import-processes-enriched [--offset N] [--limit N] [--output PATH]");
    eprintln!("       import-process-by-code --code CO1.REQ.ID [--output PATH]");
    eprintln!("       import-process --code CO1.REQ.ID [--output PATH]");
}
