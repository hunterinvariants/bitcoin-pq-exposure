//! Scan Bitcoin addresses, scripts or whole wallets and print an exposure
//! report. With --to, also write the plan's transactions as unsigned PSBTs.

#![forbid(unsafe_code)]

use clap::{ArgGroup, Parser, Subcommand, ValueEnum};
use pq_exposure::build::{self, Batch, BuildRequest, Destination};
use pq_exposure::electrum::{CertificatePin, Connection, ElectrumSource, ServerAddress, DEFAULT_MAX_TXS};
use pq_exposure::esplora::{EsploraSource, UreqClient};
use pq_exposure::input::{parse_declaration, parse_item, parse_lines, Declared, Item};
use pq_exposure::plan::{Feerate, Planning, Registry};
use pq_exposure::render;
use pq_exposure::source::{server_text, CachedSource, ChainSource, TransactionSource};
use pq_exposure::taxonomy::Reason;
use pq_exposure::wallet::{AccountSpec, WalletError, DEFAULT_GAP_LIMIT};
use pq_exposure::{scan_with_data, Account, Declaration, Report, ScanRequest, Target};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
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
#[command(group(ArgGroup::new("server").required(true).args(["esplora", "electrum"])))]
struct ScanArgs {
    /// Esplora HTTP API root. There is no default.
    #[arg(long, value_name = "URL")]
    esplora: Option<String>,
    /// Electrum server, such as your own electrs or Fulcrum:
    /// tcp://HOST:PORT, or ssl://HOST:PORT for TLS.
    #[arg(long, value_name = "URL")]
    electrum: Option<String>,
    /// For an ssl:// Electrum server: the SHA-256 fingerprint of its
    /// certificate, which is then accepted also if it is self-signed.
    #[arg(long = "electrum-cert-sha256", value_name = "FINGERPRINT")]
    electrum_cert_sha256: Option<String>,
    /// Pause before each request to Esplora, or each group of requests to
    /// Electrum, in milliseconds. 500 for Esplora, 0 for Electrum unless
    /// given.
    #[arg(long = "delay-ms")]
    delay_ms: Option<u64>,
    /// Esplora: history pages to read for one script before giving up (40
    /// unless given).
    #[arg(long = "max-pages")]
    max_pages: Option<usize>,
    /// Electrum: transactions of one script's history to read for its first
    /// spend and to check its unspent outputs, or all of them up to the
    /// as-of block with Fulcrum, before giving up (1000 unless given).
    #[arg(long = "max-txs")]
    max_txs: Option<usize>,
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
    /// 2026-12, which is built in. A file of an older version is refused.
    /// Needs --feerate.
    #[arg(long, value_name = "FILE")]
    registry: Option<String>,
    /// json is the report as specified. markdown is the same report for
    /// people to read.
    #[arg(long, value_enum, default_value_t = Format::Json)]
    format: Format,
    /// Also write the report as Markdown to this file, from the same scan.
    #[arg(long, value_name = "FILE")]
    markdown: Option<String>,
    /// Write the plan's sweeps as unsigned transactions (PSBTs) paying to
    /// this watch-only descriptor: wpkh(KEY/0/*) for single-key groups,
    /// wsh(...) with ranged keys for any group. At most one of each. Needs
    /// --feerate, --max-fee and --psbt-dir. Nothing is signed.
    #[arg(long, value_name = "DESCRIPTOR")]
    to: Vec<String>,
    /// The first index tried in each --to descriptor.
    #[arg(long = "to-start", value_name = "INDEX", default_value_t = 0)]
    to_start: u32,
    /// The most one transaction may pay in fees, in sat. A group whose
    /// transactions would pay more is not built.
    #[arg(long = "max-fee", value_name = "SAT")]
    max_fee: Option<u64>,
    /// An empty or new directory for batch.json and one .psbt file per
    /// transaction.
    #[arg(long = "psbt-dir", value_name = "DIR")]
    psbt_dir: Option<String>,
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

/// The server to read and how.
enum Server {
    Esplora { url: String, delay: Duration, max_pages: usize },
    Electrum { address: ServerAddress, pin: Option<CertificatePin>, delay: Duration, max_txs: usize },
}

/// A connected server.
enum Backend {
    Esplora(EsploraSource<UreqClient>),
    Electrum(ElectrumSource<Connection>),
}

impl Backend {
    fn chain(&self) -> &dyn ChainSource {
        match self {
            Self::Esplora(source) => source,
            Self::Electrum(source) => source,
        }
    }

    fn transactions(&self) -> &dyn TransactionSource {
        match self {
            Self::Esplora(source) => source,
            Self::Electrum(source) => source,
        }
    }
}

/// What --to and the options with it ask for.
struct Building {
    destinations: Vec<Destination>,
    max_fee_sat: u64,
    dir: PathBuf,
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
            eprintln!("{}", printable(&message));
            ExitCode::from(2)
        }
        Err(Fail::Run(message)) => {
            eprintln!("{}", printable(&message));
            ExitCode::from(1)
        }
    }
}

/// An error can quote a server. Its lines are kept, its other control
/// characters left out, so that nothing it says can rewrite the terminal.
fn printable(message: &str) -> String {
    message.lines().map(|line| server_text(line, usize::MAX)).collect::<Vec<_>>().join("\n")
}

fn run() -> Result<(), Fail> {
    let cli = Cli::try_parse().unwrap_or_else(|err| err.exit());
    let Command::Scan(args) = cli.command;

    // Everything given is read before the first request.
    let server = read_server(&args)?;
    let planning = read_planning(&args)?;
    let building = read_building(&args)?;
    let everything = read_declarations(&args)?;
    let given = parse_accounts(read_items(&args)?)?;
    if let Some(building) = &building {
        check_not_shared(building, &given, &everything)?;
    }

    let backend = connect(server)?;
    // Finding a wallet's scripts and scanning them read the same scripts.
    let source = CachedSource::new(backend.chain());
    let mut request = ScanRequest { plan: planning.clone(), ..Default::default() };
    add_items(&mut request, given, &source, args.gap)?;
    for d in everything {
        request.declarations.push(Declaration { code: d.code, target: Target::ScanSet, note: d.note });
    }

    let (report, data) = scan_with_data(&request, &source).map_err(run_err)?;
    let batch = match (building, planning) {
        (Some(building), Some(planning)) => {
            let request = BuildRequest {
                planning,
                destinations: building.destinations,
                first_index: args.to_start,
                max_fee_sat: building.max_fee_sat,
            };
            let sweeps = build::sweeps(&report, &data);
            let batch = build::build(&sweeps, &data, &request, &source, backend.transactions()).map_err(run_err)?;
            Some((batch, building.dir))
        }
        _ => None,
    };
    check_as_of(&backend)?;
    write_report(&args, &report)?;
    match batch {
        Some((batch, dir)) => write_batch(&batch, &dir),
        None => Ok(()),
    }
}

/// `--to` and the options that go with it.
fn read_building(args: &ScanArgs) -> Result<Option<Building>, Fail> {
    if args.to.is_empty() {
        let stray = [
            (args.max_fee.is_some(), "--max-fee"),
            (args.psbt_dir.is_some(), "--psbt-dir"),
            (args.to_start != 0, "--to-start"),
        ];
        return match stray.iter().find(|(given, _)| *given) {
            Some((_, flag)) => Err(Fail::Usage(format!("{flag} needs --to"))),
            None => Ok(None),
        };
    }
    if args.feerate.is_none() {
        return Err(Fail::Usage("--to needs --feerate: the fees are part of the transactions".into()));
    }
    let max_fee_sat = match args.max_fee {
        None => return Err(Fail::Usage("--to needs --max-fee, the most one transaction may pay in fees".into())),
        Some(0) => return Err(Fail::Usage("--max-fee: a cap of 0 sat builds nothing".into())),
        Some(sat) => sat,
    };
    let dir = PathBuf::from(args.psbt_dir.as_deref().ok_or_else(|| Fail::Usage("--to needs --psbt-dir".into()))?);
    if dir.exists() {
        let mut entries = std::fs::read_dir(&dir).map_err(|e| Fail::Usage(format!("--psbt-dir: {e}")))?;
        if entries.next().is_some() {
            return Err(Fail::Usage(format!("--psbt-dir: {} is not empty", dir.display())));
        }
    }
    let mut destinations = Vec::new();
    for text in &args.to {
        destinations.push(Destination::parse(text).map_err(|e| Fail::Usage(format!("--to: {e}")))?);
    }
    Ok(Some(Building { destinations, max_fee_sat, dir }))
}

/// A destination must not derive from an extended key that was declared
/// shared: every key it derives counts as shown.
fn check_not_shared(building: &Building, given: &[Given<Parsed>], everything: &[Declared]) -> Result<(), Fail> {
    let shared_everywhere = everything.iter().any(|d| d.code == Reason::XpubShared);
    for g in given {
        let Parsed::Account(spec) = &g.item else { continue };
        let shared = shared_everywhere || g.declarations.iter().any(|d| d.code == Reason::XpubShared);
        if shared && building.destinations.iter().any(|d| d.shares_key_with(spec)) {
            return Err(Fail::Usage(format!(
                "--to: a destination uses an extended key of {}, which is declared XPUB_SHARED",
                g.place
            )));
        }
    }
    Ok(())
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

/// `--esplora` or `--electrum`, and the options that go with each.
fn read_server(args: &ScanArgs) -> Result<Server, Fail> {
    let usage = |m: &str| Err(Fail::Usage(m.into()));
    let delay = |default: u64| Duration::from_millis(args.delay_ms.unwrap_or(default));
    if let Some(url) = &args.esplora {
        if args.max_txs.is_some() {
            return usage("--max-txs is for --electrum; --esplora reads --max-pages");
        }
        if args.electrum_cert_sha256.is_some() {
            return usage("--electrum-cert-sha256 needs an ssl:// address in --electrum");
        }
        return Ok(Server::Esplora { url: url.clone(), delay: delay(500), max_pages: args.max_pages.unwrap_or(40) });
    }
    let text = args.electrum.as_deref().ok_or_else(|| Fail::Usage("give --esplora or --electrum".into()))?;
    if args.max_pages.is_some() {
        return usage("--max-pages is for --esplora; --electrum reads --max-txs");
    }
    let address: ServerAddress = text.parse().map_err(|e| Fail::Usage(format!("--electrum: {e}")))?;
    let pin = match &args.electrum_cert_sha256 {
        None => None,
        Some(_) if !address.tls => return usage("--electrum-cert-sha256 needs an ssl:// address in --electrum"),
        Some(text) => Some(text.parse().map_err(|e| Fail::Usage(format!("--electrum-cert-sha256: {e}")))?),
    };
    Ok(Server::Electrum { address, pin, delay: delay(0), max_txs: args.max_txs.unwrap_or(DEFAULT_MAX_TXS) })
}

fn connect(server: Server) -> Result<Backend, Fail> {
    match server {
        Server::Esplora { url, delay, max_pages } => {
            let client = UreqClient::with_delay(url, delay).map_err(run_err)?;
            Ok(Backend::Esplora(EsploraSource::connect(client).map_err(run_err)?.with_max_pages(max_pages)))
        }
        Server::Electrum { address, pin, delay, max_txs } => {
            let connection = Connection::open(&address, pin).map_err(run_err)?.with_delay(delay);
            let source = ElectrumSource::connect(connection).map_err(run_err)?.with_max_txs(max_txs);
            eprintln!("{address}: {}, block {}", source.server(), source.as_of().height);
            Ok(Backend::Electrum(source))
        }
    }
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

/// Checks that the as-of block is still on the server's chain. For Esplora,
/// also warns if blocks were added while the scan ran; the Electrum backend
/// reads every history as of the block.
fn check_as_of(backend: &Backend) -> Result<(), Fail> {
    let esplora = match backend {
        Backend::Esplora(esplora) => esplora,
        Backend::Electrum(electrum) => return electrum.check_as_of().map_err(run_err),
    };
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

/// Writes batch.json and one PSBT file per transaction, named by rank, key
/// group and number, and says on standard error what was built.
fn write_batch(batch: &Batch, dir: &Path) -> Result<(), Fail> {
    let fail = |path: &Path, e: std::io::Error| Fail::Run(format!("{}: {e}", path.display()));
    std::fs::create_dir_all(dir).map_err(|e| fail(dir, e))?;
    for t in &batch.transactions {
        let path = dir.join(format!("{:03}-{}-{}.psbt", t.rank, t.key_group, t.number));
        std::fs::write(&path, &t.psbt).map_err(|e| fail(&path, e))?;
    }
    let path = dir.join("batch.json");
    let text = serde_json::to_string_pretty(batch).map_err(run_err)? + "\n";
    std::fs::write(&path, text).map_err(|e| fail(&path, e))?;

    let mut groups: Vec<&str> = batch.transactions.iter().map(|t| t.key_group.as_str()).collect();
    groups.dedup();
    eprintln!(
        "batch: {} unsigned transaction(s) for {} key group(s) in {}",
        batch.transactions.len(),
        groups.len(),
        dir.display()
    );
    for n in &batch.not_built {
        eprintln!("batch: {} (rank {}) not built: {}", n.key_group, n.rank, n.code.as_str());
    }
    Ok(())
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
            registry.check_replaces(&Registry::builtin()).map_err(|e| Fail::Usage(format!("{path}: {e}")))?;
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
