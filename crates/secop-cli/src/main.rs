use anyhow::{Context, Result, bail};
use secop_application::{
    import_process_page, import_process_page_with_relations, write_process_package,
};
use secop_cli::args::{parse_import_options, parse_limit};
use secop_infrastructure::files::FilePackageWriter;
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
    let imported_rows = import.imported_rows;
    let rejected_rows = import.rejections.len();
    let writer = FilePackageWriter::new();
    write_process_package(&writer, &import, &options.output)
        .context("failed to persist OCDS process package")?;
    let rejection_path = if import.rejections.is_empty() {
        None
    } else {
        Some(
            writer
                .write_rejection_report(&import.rejections, &options.output)
                .map_err(|error| anyhow::anyhow!(error))?,
        )
    };

    println!(
        "{}",
        serde_json::json!({
            "output": options.output,
            "imported_rows": imported_rows,
            "rejected_rows": rejected_rows,
            "rejection_report": rejection_path,
        })
    );
    Ok(())
}

fn print_usage() {
    eprintln!("Usage: secop fetch-processes [--limit N]");
    eprintln!("       secop fetch-contracts [--limit N]");
    eprintln!("       import-processes [--offset N] [--limit N] [--output PATH]");
    eprintln!("       import-processes-enriched [--offset N] [--limit N] [--output PATH]");
}
