//! Opt-in scan of the vector scripts against a real Esplora server.
//!
//! See `common/live.rs` for what is checked. Public servers refuse a few of
//! the scripts, for example one with thousands of unspent outputs: the
//! server answering 400 to the request for the unspent outputs counts as
//! that server's limit.
//!
//! ```text
//! PQ_ESPLORA_URL=https://blockstream.info/api cargo test --all-features --test live_esplora -- --ignored --nocapture
//! ```

#![cfg(feature = "esplora")]

mod common;

use pq_exposure::esplora::{EsploraSource, UreqClient};

#[test]
#[ignore]
fn against_the_named_server() {
    let url = std::env::var("PQ_ESPLORA_URL").unwrap_or_else(|_| panic!("PQ_ESPLORA_URL is not set"));
    let client = UreqClient::new(url).unwrap_or_else(|e| panic!("{e}"));
    let source = EsploraSource::connect(client).unwrap_or_else(|e| panic!("{e}"));
    common::live::check_vectors(&source, &|err| err.contains("/utxo: HTTP 400"));
}
