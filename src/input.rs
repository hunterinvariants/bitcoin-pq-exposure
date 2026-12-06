//! Addresses and raw scripts as scan input.
//!
//! An item is a mainnet address, or `script:` followed by the scriptPubKey in
//! hex. Parsing checks the form of the item. It does not classify it.

use bitcoin::{base58, Address, Network, PrivateKey};
use std::fmt;
use std::str::FromStr;

/// One item could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputError {
    line: Option<usize>,
    message: String,
}

impl InputError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            line: None,
            message: message.into(),
        }
    }

    fn at(mut self, line: usize) -> Self {
        self.line = Some(line);
        self
    }
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "line {line}: {}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

impl std::error::Error for InputError {}

/// A mainnet address, or `script:` and a scriptPubKey in hex.
pub fn parse_item(text: &str) -> Result<Vec<u8>, InputError> {
    let text = text.trim();
    if let Some(hex_text) = text.strip_prefix("script:") {
        return parse_script_hex(hex_text.trim());
    }
    let unchecked = Address::from_str(text)
        .map_err(|e| InputError::new(format!("{text}: not a valid address ({e})")))?;
    let address = unchecked
        .require_network(Network::Bitcoin)
        .map_err(|_| InputError::new(format!("{text}: not a mainnet address")))?;
    Ok(address.script_pubkey().as_bytes().to_vec())
}

fn parse_script_hex(hex_text: &str) -> Result<Vec<u8>, InputError> {
    if hex_text.is_empty() {
        return Err(InputError::new("script hex is empty"));
    }
    if hex_text.len() % 2 != 0 {
        return Err(InputError::new("script hex has an odd length"));
    }
    hex::decode(hex_text).map_err(|_| InputError::new("script hex is not valid"))
}

/// Does the text contain a private key: a WIF key or an extended private key,
/// of any network? Such input is refused without being repeated.
pub fn contains_private_key(text: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric()).any(|word| {
        // An extended key is 78 bytes. A private one has a zero byte in front
        // of its 32-byte key, where a public key starts with 2 or 3.
        let extended_private = base58::decode_check(word).is_ok_and(|d| d.len() == 78 && d[45] == 0);
        extended_private || PrivateKey::from_wif(word).is_ok()
    })
}

/// One item per line. Blank lines and lines starting with `#` are skipped.
/// A bad line is reported with its line number, counting from 1.
pub fn parse_lines(text: &str) -> Result<Vec<Vec<u8>>, InputError> {
    let mut scripts = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        scripts.push(parse_item(line).map_err(|e| e.at(index + 1))?);
    }
    Ok(scripts)
}
