//! Scan input: items and declarations.
//!
//! An item is a mainnet address, `script:` followed by the scriptPubKey in
//! hex, an output descriptor, or an extended public key. Parsing checks the
//! form of an address or script. Descriptors and keys are passed on as text
//! and read by the `wallet` module (feature `descriptors`).
//!
//! In a file, a line `declare CODE [NOTE]` states a declaration (spec
//! section 5.3) for the item on the closest line above it.

use crate::taxonomy::{ExposureClass, Reason};
use bitcoin::{base58, Address, Network, PrivateKey};
use std::fmt;
use std::str::FromStr;

/// What one item names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// An address or a raw script: one scriptPubKey.
    Script(Vec<u8>),
    /// An output descriptor or an extended public key, as given.
    Account(String),
}

/// A declaration without its target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declared {
    /// The reason code.
    pub code: Reason,
    /// The rest of the line, if any.
    pub note: Option<String>,
}

/// An item from a file, with its line number and the declarations made for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The line number, counted from 1.
    pub line: usize,
    /// The item.
    pub item: Item,
    /// The declarations on the lines below it.
    pub declarations: Vec<Declared>,
}

/// One item could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputError {
    line: Option<usize>,
    message: String,
}

impl InputError {
    fn new(message: impl Into<String>) -> Self {
        Self { line: None, message: message.into() }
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

/// A mainnet address, `script:` and a scriptPubKey in hex, an output
/// descriptor, or an extended public key. Text with a private key in it is
/// refused.
///
/// An error does not repeat the text. Text that cannot be read may still
/// be secret: seed words, a raw key in hex, a key with a typo. The caller
/// names the argument or the line instead.
pub fn parse_item(text: &str) -> Result<Item, InputError> {
    let text = text.trim();
    if contains_private_key(text) {
        return Err(InputError::new("this contains a private key. The scan needs public keys only"));
    }
    if let Some(hex_text) = text.strip_prefix("script:") {
        return parse_script_hex(hex_text.trim()).map(Item::Script);
    }
    if looks_like_account(text) {
        return Ok(Item::Account(text.to_string()));
    }
    let unchecked = Address::from_str(text)
        .map_err(|_| InputError::new("not a valid address, script:<hex>, descriptor or extended public key"))?;
    let address = unchecked.require_network(Network::Bitcoin).map_err(|_| InputError::new("not a mainnet address"))?;
    Ok(Item::Script(address.script_pubkey().as_bytes().to_vec()))
}

/// A descriptor, a key with an origin, or an extended key with or without a
/// path after it. No address has any of these forms.
fn looks_like_account(text: &str) -> bool {
    let key = text.split('/').next().unwrap_or_default();
    text.contains('(') || text.starts_with('[') || extended_key_bytes(key).is_some()
}

/// The four bytes of checksum at the end of base58 text.
const CHECKSUM: usize = 4;

/// Can base58 text of this length decode to `bytes` bytes? A character
/// carries less than 5.86 bits and a leading `1` stands for one zero byte,
/// so `bytes` bytes take from `bytes` up to 1.37 times as many characters.
/// Decoding takes time quadratic in the length: a word that cannot be a
/// key is not decoded.
fn base58_fits(word: &str, bytes: usize) -> bool {
    (bytes..=bytes * 137 / 100 + 1).contains(&word.len())
}

/// The 78 bytes of an extended key of any version, if the text is one.
pub(crate) fn extended_key_bytes(text: &str) -> Option<Vec<u8>> {
    if !base58_fits(text, 78 + CHECKSUM) {
        return None;
    }
    base58::decode_check(text).ok().filter(|d| d.len() == 78)
}

/// `CODE` or `CODE NOTE`, where the code is one of the declared codes.
pub fn parse_declaration(text: &str) -> Result<Declared, InputError> {
    let text = text.trim();
    let (code_text, note) = match text.split_once(char::is_whitespace) {
        Some((code, note)) => (code, Some(note.trim().to_string())),
        None => (text, None),
    };
    if code_text.is_empty() {
        return Err(InputError::new("a declaration needs a code"));
    }
    let declared: Vec<&str> =
        Reason::ALL.iter().filter(|r| r.class() == ExposureClass::AtRestDeclared).map(|r| r.as_str()).collect();
    let code =
        code_text.parse::<Reason>().ok().filter(|r| r.class() == ExposureClass::AtRestDeclared).ok_or_else(|| {
            // Only a word written like a code is repeated.
            let name = if looks_like_code(code_text) { code_text } else { "this code" };
            InputError::new(format!("{name} cannot be declared. The codes are {}", declared.join(", ")))
        })?;
    let note = note.filter(|n| !n.is_empty());
    if code == Reason::DeclaredOther && note.is_none() {
        return Err(InputError::new("DECLARED_OTHER needs a note after the code"));
    }
    Ok(Declared { code, note })
}

/// Capital letters, digits and `_`, starting with a letter, as the codes
/// are written.
fn looks_like_code(text: &str) -> bool {
    text.len() <= 32
        && text.starts_with(|c: char| c.is_ascii_uppercase())
        && text.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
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
        let extended_private = extended_key_bytes(word).is_some_and(|d| d[45] == 0);
        // A WIF key is a version byte, the key, and a byte 1 if compressed.
        let wif_length = base58_fits(word, 33 + CHECKSUM) || base58_fits(word, 34 + CHECKSUM);
        extended_private || (wif_length && PrivateKey::from_wif(word).is_ok())
    })
}

/// One item per line, and `declare` lines for the item above them. Blank
/// lines and lines starting with `#` are skipped. A bad line is reported
/// with its line number, counting from 1.
pub fn parse_lines(text: &str) -> Result<Vec<Entry>, InputError> {
    let mut entries: Vec<Entry> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("declare").filter(|r| r.is_empty() || r.starts_with(char::is_whitespace))
        {
            let declared = parse_declaration(rest).map_err(|e| e.at(number))?;
            let entry = entries.last_mut().ok_or_else(|| {
                InputError::new("a declaration applies to the item above it, and there is none").at(number)
            })?;
            entry.declarations.push(declared);
            continue;
        }
        let item = parse_item(line).map_err(|e| e.at(number))?;
        entries.push(Entry { line: number, item, declarations: Vec::new() });
    }
    Ok(entries)
}
