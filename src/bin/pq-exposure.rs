//! Scan Bitcoin addresses, scripts or whole wallets and print an exposure report.

#![forbid(unsafe_code)]

use clap::{Parser, Subcommand, ValueEnum};
use pq_exposure::esplora::{EsploraSource, UreqClient};
use pq_exposure::input::{parse_declaration, parse_item, parse_lines, Declared, Item};
use pq_exposure::render;
use pq_exposure::source::CachedSource;
use pq_exposure::wallet::{AccountSpec, WalletError, DEFAULT_GAP_LIMIT};
use pq_exposure::{scan, Account, Declaration, ScanRequest, Target};
use std::collections::BTreeMap;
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
    /// Scan addresses, scripts or wallets and print an exposure report.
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
    /// Unused scripts in a row that end the search along one derivation path
    /// of a descriptor or extended public key.
    #[arg(long, default_value_t = DEFAULT_GAP_LIMIT)]
    gap: u32,
    /// A declaration for everything scanned: a code, and a note where one is
    /// needed. Can be given more than once.
    #[arg(long, value_name = "CODE [NOTE]")]
    declare: Vec<String>,
    /// json is the report as specified. markdown is the same report for
    /// people to read.
    #[arg(long, value_enum, default_value_t = Format::Json)]
    format: Format,
    /// Also write the report as Markdown to this file, from the same scan.
    #[arg(long, value_name = "FILE")]
    markdown: Option<String>,
    /// File with one item per line, and declare lines for the item above
    /// them. Use - for standard input.
    #[arg(long)]
    input: Option<String>,
    /// Addresses, script:<hex>, output descriptors or extended public keys.
    items: Vec<String>,
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Json,
    Markdown,
}

enum Fail {
    Usage(String),
    Run(String),
}

/// An item, where it was given, and what was declared for it.
struct Given<T> {
    place: String,
    item: T,
    declarations: Vec<Declared>,
}

enum Parsed {
    Script(Vec<u8>),
    Account(AccountSpec),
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

    // Everything given is read before the first request.
    let mut everything = Vec::new();
    for text in &args.declare {
        everything.push(parse_declaration(text).map_err(|e| Fail::Usage(format!("--declare: {e}")))?);
    }
    let mut given = Vec::new();
    for g in read_items(&args)? {
        let item = match g.item {
            Item::Script(script) => Parsed::Script(script),
            Item::Account(text) => Parsed::Account(
                AccountSpec::parse(&text).map_err(|e| Fail::Usage(format!("{}: {e}", g.place)))?,
            ),
        };
        given.push(Given { place: g.place, item, declarations: g.declarations });
    }

    let client = UreqClient::with_delay(&args.esplora, Duration::from_millis(args.delay_ms))
        .map_err(run_err)?;
    let esplora = EsploraSource::connect(client)
        .map_err(run_err)?
        .with_max_pages(args.max_pages);
    // Finding a wallet's scripts and scanning them read the same scripts.
    let source = CachedSource::new(&esplora);

    let mut request = ScanRequest::default();
    let mut accounts: BTreeMap<String, Account> = BTreeMap::new();
    for g in given {
        let target = match g.item {
            Parsed::Script(script) => {
                request.scripts.push(script.clone());
                Target::Script(script)
            }
            Parsed::Account(spec) => {
                let id = spec.id().map_err(|e| wallet_fail(&g.place, e))?;
                if !accounts.contains_key(&id) {
                    eprintln!("{}: account {id}, searching {} derivation path(s)", g.place, spec.chains());
                    let account = spec.discover(&source, args.gap).map_err(|e| wallet_fail(&g.place, e))?;
                    match account.scripts_checked {
                        Some(checked) => eprintln!(
                            "{}: account {id}, {} of {checked} derived scripts used",
                            g.place,
                            account.scripts.len()
                        ),
                        None => eprintln!("{}: account {id}, {} script(s)", g.place, account.scripts.len()),
                    }
                    accounts.insert(id.clone(), account);
                }
                Target::Account(id)
            }
        };
        for d in g.declarations {
            request.declarations.push(Declaration { code: d.code, target: target.clone(), note: d.note });
        }
    }
    for d in everything {
        request.declarations.push(Declaration { code: d.code, target: Target::ScanSet, note: d.note });
    }
    request.accounts = accounts.into_values().collect();

    let report = scan(&request, &source).map_err(run_err)?;
    esplora.check_as_of().map_err(run_err)?;
    let added = esplora.blocks_since_as_of().map_err(run_err)?;
    if added > 0 {
        eprintln!(
            "note: the server added {added} block(s) during the scan. \
             An output spent in them can be missing from the report."
        );
    }
    if let Some(path) = &args.markdown {
        std::fs::write(path, render::markdown(&report)).map_err(|e| Fail::Run(format!("{path}: {e}")))?;
    }
    let text = match args.format {
        Format::Json => serde_json::to_string_pretty(&report).map_err(run_err)? + "\n",
        Format::Markdown => render::markdown(&report),
    };
    std::io::stdout().lock().write_all(text.as_bytes()).map_err(|e| Fail::Run(format!("stdout: {e}")))
}

fn read_items(args: &ScanArgs) -> Result<Vec<Given<Item>>, Fail> {
    let mut given = Vec::new();
    for (index, text) in args.items.iter().enumerate() {
        let place = format!("argument {}", index + 1);
        let item = parse_item(text).map_err(|e| Fail::Usage(format!("{place}: {e}")))?;
        given.push(Given { place, item, declarations: Vec::new() });
    }
    if let Some(path) = &args.input {
        let (name, text) = if path == "-" {
            let mut buf = String::new();
            std::io::stdin()
                .read_to_string(&mut buf)
                .map_err(|e| Fail::Run(format!("stdin: {e}")))?;
            ("standard input".to_string(), buf)
        } else {
            let text = std::fs::read_to_string(path).map_err(|e| Fail::Run(format!("{path}: {e}")))?;
            (path.clone(), text)
        };
        for entry in parse_lines(&text).map_err(|e| Fail::Usage(format!("{name}: {e}")))? {
            given.push(Given {
                place: format!("{name} line {}", entry.line),
                item: entry.item,
                declarations: entry.declarations,
            });
        }
    }
    if given.is_empty() {
        return Err(Fail::Usage(
            "give at least one address, script:<hex>, descriptor or extended public key, or --input FILE".into(),
        ));
    }
    Ok(given)
}

fn wallet_fail(place: &str, err: WalletError) -> Fail {
    match err {
        WalletError::Descriptor(message) => Fail::Usage(format!("{place}: {message}")),
        WalletError::Source(e) => Fail::Run(format!("{place}: {e}")),
    }
}

fn run_err(err: impl std::fmt::Display) -> Fail {
    Fail::Run(err.to_string())
}
