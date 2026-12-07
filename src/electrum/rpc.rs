//! The messages of the Electrum protocol: JSON-RPC requests and responses,
//! one per line, and the answers this backend reads.

use crate::source::{server_text, SourceError};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};

/// JSON-RPC calls to an Electrum server.
///
/// [`Connection`](super::Connection) implements this over TCP or TLS. Tests
/// implement it in memory.
pub trait Rpc {
    /// Calls `method` with `params` and returns its result.
    fn call(&self, method: &str, params: Vec<Value>) -> Result<Value, SourceError>;

    /// Several calls, with their results in the same order. A connection
    /// sends them together and then reads the answers. An error in any one
    /// of them is an error of all.
    fn calls(&self, requests: &[(&str, Vec<Value>)]) -> Result<Vec<Value>, SourceError> {
        requests.iter().map(|(method, params)| self.call(method, params.clone())).collect()
    }
}

/// One request, as the line sent to the server.
pub(super) fn request_line(id: u64, method: &str, params: &[Value]) -> String {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string() + "\n"
}

/// What one line from the server is.
#[derive(Debug, PartialEq)]
pub(super) enum Message {
    /// The answer to the request with this id.
    Response { id: u64, outcome: Result<Value, String> },
    /// A message the server sends on its own, such as a new block after
    /// `blockchain.headers.subscribe`. This backend does not use them.
    Notification,
}

/// Reads one line from the server.
pub(super) fn parse_message(line: &[u8]) -> Result<Message, SourceError> {
    let value: Value = serde_json::from_slice(line)
        .map_err(|e| SourceError::Backend(format!("the server sent no JSON: {}", text(&e))))?;
    let Value::Object(object) = value else {
        return Err(SourceError::Backend("the server sent a JSON value that is not an object".into()));
    };
    match object.get("id") {
        Some(Value::Number(n)) => {
            let id = n.as_u64().ok_or_else(|| SourceError::Backend(format!("the server sent the id {}", text(n))))?;
            let outcome = match object.get("error") {
                Some(error) if !error.is_null() => Err(error_text(error)),
                _ => Ok(object.get("result").cloned().unwrap_or(Value::Null)),
            };
            Ok(Message::Response { id, outcome })
        }
        None | Some(Value::Null) if object.contains_key("method") => Ok(Message::Notification),
        None | Some(Value::Null) => Err(SourceError::Backend("the server sent an answer without an id".into())),
        Some(other) => Err(SourceError::Backend(format!("the server sent the id {}", text(other)))),
    }
}

/// The text of an error object, or of an error given as a plain value.
fn error_text(error: &Value) -> String {
    match error {
        Value::String(message) => server_text(message, 200),
        Value::Object(object) => match object.get("message") {
            Some(Value::String(message)) => server_text(message, 200),
            _ => text(error),
        },
        other => text(other),
    }
}

/// Something the server sent, written out to be shown in an error.
fn text(value: &impl std::fmt::Display) -> String {
    server_text(&value.to_string(), 200)
}

/// Reads a result as `T`, naming the method in the error.
pub(super) fn read<T: DeserializeOwned>(method: &str, value: Value) -> Result<T, SourceError> {
    serde_json::from_value(value)
        .map_err(|e| SourceError::Backend(format!("{method}: unexpected answer: {}", text(&e))))
}

/// `blockchain.headers.subscribe`: the server's tip.
#[derive(Debug, Deserialize)]
pub(super) struct Tip {
    pub height: u32,
    pub hex: String,
}

/// An entry of `blockchain.scripthash.get_history`. `height` is 0 or -1 for
/// a transaction in the mempool.
#[derive(Debug, Deserialize)]
pub(super) struct HistoryEntry {
    pub height: i64,
    pub tx_hash: String,
}

/// An entry of `blockchain.scripthash.listunspent`. `height` is 0 for an
/// output in the mempool.
#[derive(Debug, Deserialize)]
pub(super) struct UnspentEntry {
    pub height: i64,
    pub tx_hash: String,
    pub tx_pos: u32,
    pub value: u64,
}

/// The answer of Fulcrum's `blockchain.scripthash.get_first_use`, when the
/// script was used: the first transaction that pays to it, and its height,
/// 0 for the mempool.
#[derive(Debug, Deserialize)]
pub(super) struct FirstUse {
    pub height: i64,
    pub tx_hash: String,
}

/// A height of a confirmed transaction, or `None` for the mempool.
pub(super) fn confirmed(method: &str, height: i64) -> Result<Option<u32>, SourceError> {
    if height <= 0 {
        return Ok(None);
    }
    u32::try_from(height).map(Some).map_err(|_| SourceError::Backend(format!("{method}: height {height}")))
}

/// A transaction id as the server writes it: 64 hex digits, in lower case.
pub(super) fn txid(method: &str, text: &str) -> Result<String, SourceError> {
    if text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(text.to_ascii_lowercase())
    } else {
        Err(SourceError::Backend(format!("{method}: expected a transaction id")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_is_one_line_of_json() {
        let line = request_line(7, "blockchain.transaction.get", &[json!("ab")]);
        assert!(line.ends_with('\n') && line.matches('\n').count() == 1);
        let value: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(value, json!({"jsonrpc": "2.0", "id": 7, "method": "blockchain.transaction.get", "params": ["ab"]}));
    }

    #[test]
    fn answers_errors_and_notifications_are_told_apart() {
        let ok = parse_message(br#"{"jsonrpc":"2.0","id":3,"result":[1,2]}"#).unwrap();
        assert_eq!(ok, Message::Response { id: 3, outcome: Ok(json!([1, 2])) });
        let error = parse_message(br#"{"jsonrpc":"2.0","id":4,"error":{"code":1,"message":"history too large"}}"#);
        assert_eq!(error.unwrap(), Message::Response { id: 4, outcome: Err("history too large".into()) });
        let plain = parse_message(br#"{"id":5,"error":"unknown method"}"#).unwrap();
        assert_eq!(plain, Message::Response { id: 5, outcome: Err("unknown method".into()) });
        let null_result = parse_message(br#"{"id":6,"result":null,"error":null}"#).unwrap();
        assert_eq!(null_result, Message::Response { id: 6, outcome: Ok(Value::Null) });
        let pushed = parse_message(br#"{"jsonrpc":"2.0","method":"blockchain.headers.subscribe","params":[{}]}"#);
        assert_eq!(pushed.unwrap(), Message::Notification);
    }

    #[test]
    fn an_error_is_kept_without_control_characters() {
        let error = parse_message(b"{\"id\":4,\"error\":{\"code\":1,\"message\":\"gone\\u001b[2J\\r\\n\"}}");
        assert_eq!(error.unwrap(), Message::Response { id: 4, outcome: Err("gone[2J".into()) });
        let error = parse_message(b"{\"id\":5,\"error\":\"x\\u0007y\"}").unwrap();
        assert_eq!(error, Message::Response { id: 5, outcome: Err("xy".into()) });
        let long = parse_message(format!("{{\"id\":6,\"error\":\"{}\"}}", "a".repeat(1000)).as_bytes()).unwrap();
        assert_eq!(long, Message::Response { id: 6, outcome: Err("a".repeat(200)) });
    }

    #[test]
    fn a_line_that_is_no_answer_is_an_error() {
        for line in [&b"not json"[..], b"[1]", br#"{"result":1}"#, br#"{"id":"x","result":1}"#, br#"{"id":-1}"#] {
            assert!(parse_message(line).is_err(), "{}", String::from_utf8_lossy(line));
        }
    }

    #[test]
    fn heights_and_ids_are_checked() {
        assert_eq!(confirmed("m", -1).unwrap(), None);
        assert_eq!(confirmed("m", 0).unwrap(), None);
        assert_eq!(confirmed("m", 840_000).unwrap(), Some(840_000));
        assert!(confirmed("m", 1 << 40).is_err());
        assert_eq!(txid("m", &"AB".repeat(32)).unwrap(), "ab".repeat(32));
        assert!(txid("m", "ab").is_err());
        assert!(txid("m", &"zz".repeat(32)).is_err());
    }
}
