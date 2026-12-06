//! Opt-in scan of the vector scripts against a real Electrum server, such
//! as your own electrs or Fulcrum on mainnet.
//!
//! See `common/live.rs` for what is checked. A script whose history the
//! server will not send, or that is longer than the client reads, counts as
//! a limit and not as a failure.
//!
//! ```text
//! PQ_ELECTRUM_URL=tcp://127.0.0.1:50001 cargo test --all-features --test live_electrum -- --ignored --nocapture
//! ```
//!
//! For an `ssl://` server with a self-signed certificate, also set
//! `PQ_ELECTRUM_CERT_SHA256` to the certificate's fingerprint.

#![cfg(feature = "electrum")]

mod common;

use pq_exposure::electrum::{Connection, ElectrumSource, ServerAddress};
use pq_exposure::source::ChainSource;

#[test]
#[ignore]
fn against_the_named_server() {
    let url = std::env::var("PQ_ELECTRUM_URL").unwrap_or_else(|_| panic!("PQ_ELECTRUM_URL is not set"));
    let address: ServerAddress = url.parse().unwrap_or_else(|e| panic!("{e}"));
    let pin = std::env::var("PQ_ELECTRUM_CERT_SHA256").ok().map(|p| p.parse().unwrap_or_else(|e| panic!("{e}")));
    let connection = Connection::open(&address, pin).unwrap_or_else(|e| panic!("{e}"));
    let source = ElectrumSource::connect(connection).unwrap_or_else(|e| panic!("{e}"));
    println!("{address}: {}, block {}", source.server(), source.as_of().height);
    // An error from the server, the client's own limit, or a history that
    // Fulcrum emptied at its max_history.
    let refused = |err: &str| {
        err.contains("blockchain.scripthash.") || err.contains("the limit is") || err.contains("max_history")
    };
    common::live::check_vectors(&source, &refused);
    source.check_as_of().unwrap_or_else(|e| panic!("{e}"));
}
