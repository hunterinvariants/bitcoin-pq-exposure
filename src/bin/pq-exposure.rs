//! Scan Bitcoin addresses, scripts or whole wallets and print an exposure report.

#![forbid(unsafe_code)]

use clap::{Parser, Subcommand, ValueEnum};
use pq_exposure::esplora::{EsploraSource, UreqClient};
use pq_exposure::input::{parse_declaration, parse_item, parse_lines, Declared, Item};
use pq_exposure::plan::{Feerate, Planning, Registry};
use pq_exposure::render;
use pq_exposure::source::{CachedSource, ChainSource};
use pq_exposure::wallet::{AccountSpec, WalletError, DEFAULT_GAP_LIMIT};
use pq_exposure::{scan, Account, Declaration, Report, ScanRequest, Target};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::process::ExitCode;
use std::time::Duration;

#[derive(Parser)]
#[command(name = "pq-exposure", version, about = "Classify Bitcoin outputs by public-key exposure")]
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
    /// Make a migration plan at this feerate, in sat/vB (for example 6 or
    /// 0.5): options, sizes and fees for every key group, and the order to
    /// move them in. Without it the report covers exposure only.
    #[arg(long, value_name = "SAT_PER_VB")]
    feerate: Option<String>,
    /// Plan with this migration-target registry file instead of registry
    /// 2026-12, which is built in. Needs --feerate.
    #[arg(long, value_name = "FILE")]
    registry: Option<String>,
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
    let planning = read_planning(&args)?;
    let everything = read_declarations(&args)?;
    let given = parse_accounts(read_items(&args)?)?;

    let esplora = connect(&args)?;
    // Finding a wallet's scripts and scanning them read the same scripts.
    let source = CachedSource::new(&esplora);
    let mut request = ScanRequest { plan: planning, ..Default::default() };
    add_items(&mut request, given, &source, args.gap)?;
    for d in everything {
        request.declarations.push(Declaration { code: d.code, target: Target::ScanSet, note: d.note });
    }

    let report = scan(&request, &source).map_err(run_err)?;
    check_as_of(&esplora)?;
    write_report(&args, &report)
}

/// `--declare`: declarations for everything scanned.
fn read_declarations(args: &ScanArgs) -> Result<Vec<Declared>, Fail> {
    let mut declared = Vec::new();
    for text in &args.declare {
        declared.push(parse_declaration(text).map_err(|e| Fail::Usage(format!("--declare: {e}")))?);
    }
    Ok(declared)
}

/// Reads each descriptor or extended public key, so that a bad one fails
/// before the first request.
fn parse_accounts(items: Vec<Given<Item>>) -> Result<Vec<Given<Parsed>>, Fail> {
    let mut given = Vec::new();
    for g in items {
        let item = match g.item {
            Item::Script(script) => Parsed::Script(script),
            Item::Account(text) => {
                Parsed::Account(AccountSpec::parse(&text).map_err(|e| Fail::Usage(format!("{}: {e}", g.place)))?)
            }
        };
        given.push(Given { place: g.place, item, declarations: g.declarations });
    }
    Ok(given)
}

fn connect(args: &ScanArgs) -> Result<EsploraSource<UreqClient>, Fail> {
    let client = UreqClient::with_delay(&args.esplora, Duration::from_millis(args.delay_ms)).map_err(run_err)?;
    Ok(EsploraSource::connect(client).map_err(run_err)?.with_max_pages(args.max_pages))
}

/// Adds the scripts, the accounts with their derived scripts, and the
/// declarations made for each item.
fn add_items(
    request: &mut ScanRequest,
    given: Vec<Given<Parsed>>,
    source: &dyn ChainSource,
    gap: u32,
) -> Result<(), Fail> {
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
                    let account = discover(&g.place, &id, &spec, source, gap)?;
                    accounts.insert(id.clone(), account);
                }
                Target::Account(id)
            }
        };
        for d in g.declarations {
            request.declarations.push(Declaration { code: d.code, target: target.clone(), note: d.note });
        }
    }
    request.accounts = accounts.into_values().collect();
    Ok(())
}

/// Finds the scripts of an account, and says how many there are.
fn discover(place: &str, id: &str, spec: &AccountSpec, source: &dyn ChainSource, gap: u32) -> Result<Account, Fail> {
    eprintln!("{place}: account {id}, searching {} derivation path(s)", spec.chains());
    let account = spec.discover(source, gap).map_err(|e| wallet_fail(place, e))?;
    match account.scripts_checked {
        Some(checked) => {
            eprintln!("{place}: account {id}, {} of {checked} derived scripts used", account.scripts.len())
        }
        None => eprintln!("{place}: account {id}, {} script(s)", account.scripts.len()),
    }
    Ok(account)
}

/// Checks that the as-of block is still on the server's chain, and warns if
/// blocks were added while the scan ran.
fn check_as_of(esplora: &EsploraSource<UreqClient>) -> Result<(), Fail> {
    esplora.check_as_of().map_err(run_err)?;
    let added = esplora.blocks_since_as_of().map_err(run_err)?;
    if added > 0 {
        eprintln!(
            "note: the server added {added} block(s) during the scan. \
             An output spent in them can be missing from the report."
        );
    }
    Ok(())
}

fn write_report(args: &ScanArgs, report: &Report) -> Result<(), Fail> {
    if let Some(path) = &args.markdown {
        std::fs::write(path, render::markdown(report)).map_err(|e| Fail::Run(format!("{path}: {e}")))?;
    }
    let text = match args.format {
        Format::Json => serde_json::to_string_pretty(report).map_err(run_err)? + "\n",
        Format::Markdown => render::markdown(report),
    };
    std::io::stdout().lock().write_all(text.as_bytes()).map_err(|e| Fail::Run(format!("stdout: {e}")))
}

fn read_planning(args: &ScanArgs) -> Result<Option<Planning>, Fail> {
    let Some(text) = &args.feerate else {
        return match args.registry {
            Some(_) => Err(Fail::Usage("--registry needs --feerate".into())),
            None => Ok(None),
        };
    };
    let feerate: Feerate = text.parse().map_err(|e| Fail::Usage(format!("--feerate: {e}")))?;
    let registry = match &args.registry {
        None => Registry::builtin(),
        Some(path) => {
            let text = std::fs::read_to_string(path).map_err(|e| Fail::Usage(format!("{path}: {e}")))?;
            let registry: Registry =
                serde_json::from_str(&text).map_err(|e| Fail::Usage(format!("{path}: not a registry: {e}")))?;
            registry.check().map_err(|e| Fail::Usage(format!("{path}: {e}")))?;
            registry
        }
    };
    Ok(Some(Planning { registry, feerate }))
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
            std::io::stdin().read_to_string(&mut buf).map_err(|e| Fail::Run(format!("stdin: {e}")))?;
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
