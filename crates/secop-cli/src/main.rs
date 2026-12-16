use anyhow::{Context, Result, bail};
use secop_application::import_processes::{build_process_package, write_process_package};
use secop_cli::args::{parse_import_options, parse_limit};
use secop_infrastructure::secop_client::SocrataClient;
use secop_infrastructure::socrata_config::SocrataConfig;

fn main() {
    if let Err(error) = run() {
        eprintln!("secop-cli: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let mut arguments = std::env::args().skip(1);
    let command = arguments.next().unwrap_or_default();

    match command.as_str() {
        "fetch-processes" => fetch_processes(arguments),
        "fetch-contracts" => fetch_contracts(arguments),
        "import-processes" => import_processes(arguments),
        _ => {
            print_usage();
            bail!("unknown or missing command")
        }
    }
}

fn fetch_processes(arguments: impl Iterator<Item = String>) -> Result<()> {
    let limit = parse_limit(arguments)?;
    let config = SocrataConfig::from_env().context("failed to load Socrata configuration")?;
    let limit = limit.unwrap_or(config.page_size());
    let client = SocrataClient::new(config).context("failed to create Socrata client")?;
    let rows = client
        .fetch_processes_page(0, limit)
        .context("failed to fetch SECOP II processes")?;

    println!("{}", serde_json::to_string_pretty(&rows)?);
    Ok(())
}

fn fetch_contracts(arguments: impl Iterator<Item = String>) -> Result<()> {
    let limit = parse_limit(arguments)?;
    let config = SocrataConfig::from_env().context("failed to load Socrata configuration")?;
    let limit = limit.unwrap_or(config.page_size());
    let client = SocrataClient::new(config).context("failed to create Socrata client")?;
    let rows = client
        .fetch_contracts_page(0, limit)
        .context("failed to fetch SECOP II contracts")?;

    println!("{}", serde_json::to_string_pretty(&rows)?);
    Ok(())
}

fn import_processes(arguments: impl Iterator<Item = String>) -> Result<()> {
    let options = parse_import_options(arguments)?;
    let config = SocrataConfig::from_env().context("failed to load Socrata configuration")?;
    let limit = options.limit.unwrap_or(config.page_size());
    let client = SocrataClient::new(config).context("failed to create Socrata client")?;
    let rows = client
        .fetch_processes_page(options.offset, limit)
        .context("failed to fetch SECOP II processes")?;
    let import = build_process_package(&rows).context("failed to build OCDS process package")?;
    let imported_rows = import.imported_rows;
    let rejected_rows = import.rejections.len();
    let rejection_path = write_process_package(&import, &options.output)
        .context("failed to persist OCDS process package")?;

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
    eprintln!("       secop import-processes [--offset N] [--limit N] [--output PATH]");
}
