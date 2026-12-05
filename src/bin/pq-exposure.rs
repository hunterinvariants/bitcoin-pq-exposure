//! Scan Bitcoin addresses or raw scripts and print an exposure report.

#![forbid(unsafe_code)]

use clap::{Parser, Subcommand};
use pq_exposure::esplora::{EsploraSource, UreqClient};
use pq_exposure::input::{parse_item, parse_lines};
use pq_exposure::{scan, ScanRequest};
use std::io::{Read, Write};
use std::process::ExitCode;
use std::time::Duration;

#[derive(Parser)]
#[command(
    name = "pq-exposure",
    version,
    about = "Classify Bitcoin outputs by public-key exposure"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Scan addresses or scripts and print an exposure report.
    Scan(ScanArgs),
}

#[derive(Parser)]
struct ScanArgs {
    /// Esplora HTTP API root. There is no default.
    #[arg(long)]
    esplora: String,
    /// Pause before each request, in milliseconds.
    #[arg(long = "delay-ms", default_value_t = 500)]
    delay_ms: u64,
    /// History pages to read for one script before giving up.
    #[arg(long = "max-pages", default_value_t = 40)]
    max_pages: usize,
    /// File with one address or script:<hex> per line. Use - for standard input.
    #[arg(long)]
    input: Option<String>,
    /// Addresses or script:<hex> items.
    items: Vec<String>,
}

enum Fail {
    Usage(String),
    Run(String),
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(Fail::Usage(message)) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
        Err(Fail::Run(message)) => {
            eprintln!("{message}");
            ExitCode::from(1)
        }
    }
}

fn run() -> Result<(), Fail> {
    let cli = Cli::try_parse().unwrap_or_else(|err| err.exit());
    let Command::Scan(args) = cli.command;
    let scripts = read_items(&args)?;
    let client = UreqClient::with_delay(&args.esplora, Duration::from_millis(args.delay_ms))
        .map_err(run_err)?;
    let source = EsploraSource::connect(client)
        .map_err(run_err)?
        .with_max_pages(args.max_pages);
    let report = scan(
        &ScanRequest {
            scripts,
            declarations: vec![],
        },
        &source,
    )
    .map_err(run_err)?;
    source.check_as_of().map_err(run_err)?;
    let added = source.blocks_since_as_of().map_err(run_err)?;
    if added > 0 {
        eprintln!(
            "note: the server added {added} block(s) during the scan. \
             An output spent in them can be missing from the report."
        );
    }
    let json = serde_json::to_string_pretty(&report).map_err(run_err)?;
    writeln!(std::io::stdout().lock(), "{json}").map_err(|e| Fail::Run(format!("stdout: {e}")))
}

fn read_items(args: &ScanArgs) -> Result<Vec<Vec<u8>>, Fail> {
    let mut scripts = Vec::new();
    for item in &args.items {
        scripts.push(parse_item(item).map_err(|e| Fail::Usage(e.to_string()))?);
    }
    if let Some(path) = &args.input {
        let text = if path == "-" {
            let mut buf = String::new();
            std::io::stdin()
                .read_to_string(&mut buf)
                .map_err(|e| Fail::Run(format!("stdin: {e}")))?;
            buf
        } else {
            std::fs::read_to_string(path).map_err(|e| Fail::Run(format!("{path}: {e}")))?
        };
        scripts.extend(parse_lines(&text).map_err(|e| Fail::Usage(e.to_string()))?);
    }
    if scripts.is_empty() {
        return Err(Fail::Usage(
            "give at least one address, script:<hex>, or --input file".into(),
        ));
    }
    Ok(scripts)
}

fn run_err(err: impl std::fmt::Display) -> Fail {
    Fail::Run(err.to_string())
}
