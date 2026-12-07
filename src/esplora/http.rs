//! The HTTP side of the Esplora backend: one GET per call, with a pause,
//! retries, a size limit and a cache.

use crate::source::{server_text, SourceError};
use std::collections::HashMap;
use std::io::Read;
use std::sync::Mutex;
use std::time::Duration;

const RETRIES: u32 = 5;
/// Largest response body that is read. A page of 25 large transactions can
/// pass the 10 MB that `ureq` reads by default.
const MAX_BODY: u64 = 64 * 1024 * 1024;
/// How much of an error response is read for the message.
const MAX_ERROR_BODY: u64 = 2048;

/// One GET of a path under the server root, for example `/blocks/tip/height`.
pub trait HttpGet {
    /// The body of the response, or a backend error that names the path.
    fn get(&self, path: &str) -> Result<String, SourceError>;

    /// The same request, ignoring a cached response.
    ///
    /// [`EsploraSource::check_as_of`](super::EsploraSource::check_as_of) uses this so a block hash cached at
    /// connect time cannot hide a reorg. A client without a cache inherits
    /// this and reads again.
    fn get_uncached(&self, path: &str) -> Result<String, SourceError> {
        self.get(path)
    }
}

/// `GET` against an Esplora root, with a pause, a retry and a cache.
///
/// Block and transaction responses are kept for the run. Responses under
/// `/scripthash/` are not: a scan asks for each script once, and history pages
/// are large.
pub struct UreqClient {
    base: String,
    delay: Duration,
    agent: ureq::Agent,
    cache: Mutex<HashMap<String, String>>,
}

impl UreqClient {
    /// `base` is the API root, without a trailing slash. The pause before
    /// each request is 500 ms.
    pub fn new(base: impl Into<String>) -> Result<Self, SourceError> {
        Self::with_delay(base, Duration::from_millis(500))
    }

    /// The same with another pause before each request.
    pub fn with_delay(base: impl Into<String>, delay: Duration) -> Result<Self, SourceError> {
        let base = trim_slash(base.into());
        if base.is_empty() {
            return Err(SourceError::Backend("the Esplora URL is empty".into()));
        }
        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(60))
            .user_agent(&format!("pq-exposure/{}", env!("CARGO_PKG_VERSION")))
            .build();
        Ok(Self { base, delay, agent, cache: Mutex::new(HashMap::new()) })
    }

    fn cached(&self, path: &str) -> Option<String> {
        self.cache.lock().unwrap_or_else(|e| e.into_inner()).get(path).cloned()
    }

    fn store(&self, path: &str, body: &str) {
        if path.starts_with("/scripthash/") {
            return;
        }
        self.cache.lock().unwrap_or_else(|e| e.into_inner()).insert(path.to_string(), body.to_string());
    }

    fn fetch(&self, path: &str) -> Result<String, SourceError> {
        let url = format!("{}{path}", self.base);
        let mut attempt = 0u32;
        loop {
            if attempt == 0 {
                if !self.delay.is_zero() {
                    std::thread::sleep(self.delay);
                }
            } else {
                std::thread::sleep(Duration::from_secs(2u64 << (attempt - 1)));
            }
            match self.agent.get(&url).call() {
                Ok(response) => return read_body(path, response, MAX_BODY),
                Err(ureq::Error::Status(code, response)) => {
                    // The body says why, for example "Too many unspent outputs".
                    let detail = read_body(path, response, MAX_ERROR_BODY).unwrap_or_default();
                    if retry_status(path, code) && attempt < RETRIES {
                        attempt += 1;
                        continue;
                    }
                    return Err(SourceError::Backend(status_message(path, code, &detail)));
                }
                Err(ureq::Error::Transport(err)) => {
                    // A malformed URL fails the same way every time.
                    let transient = matches!(
                        err.kind(),
                        ureq::ErrorKind::Dns | ureq::ErrorKind::ConnectionFailed | ureq::ErrorKind::Io
                    );
                    if transient && attempt < RETRIES {
                        attempt += 1;
                        continue;
                    }
                    return Err(SourceError::Backend(format!("{path}: {err}")));
                }
            }
        }
    }
}

/// Whether an error status is worth asking again.
///
/// A public server is often several servers behind one address. For some
/// seconds after a new block, one of them reports the block as the tip while
/// another does not know it yet, so a block height that is not found is asked
/// again too. The scan asks only for heights a server has reported.
fn retry_status(path: &str, code: u16) -> bool {
    matches!(code, 429 | 502 | 503) || (code == 404 && path.starts_with("/block-height/"))
}

impl HttpGet for UreqClient {
    fn get(&self, path: &str) -> Result<String, SourceError> {
        if let Some(body) = self.cached(path) {
            return Ok(body);
        }
        let body = self.fetch(path)?;
        self.store(path, &body);
        Ok(body)
    }

    fn get_uncached(&self, path: &str) -> Result<String, SourceError> {
        let body = self.fetch(path)?;
        self.store(path, &body);
        Ok(body)
    }
}

fn read_body(path: &str, response: ureq::Response, limit: u64) -> Result<String, SourceError> {
    let mut body = String::new();
    response
        .into_reader()
        .take(limit + 1)
        .read_to_string(&mut body)
        .map_err(|e| SourceError::Backend(format!("{path}: {e}")))?;
    if body.len() as u64 > limit {
        return Err(SourceError::Backend(format!("{path}: the response is larger than {limit} bytes")));
    }
    Ok(body)
}

/// `detail` is the server's own text. Only its first line is shown, cut to
/// 200 printable characters.
fn status_message(path: &str, code: u16, detail: &str) -> String {
    let line = server_text(detail.lines().next().unwrap_or(""), 200);
    let line = line.trim();
    if line.is_empty() {
        format!("{path}: HTTP {code}")
    } else {
        format!("{path}: HTTP {code}: {line}")
    }
}

fn trim_slash(mut base: String) -> String {
    while base.ends_with('/') {
        base.pop();
    }
    base
}

#[cfg(test)]
mod tests {
    use super::{retry_status, status_message};

    #[test]
    fn status_message_shows_one_clean_line_of_the_server_text() {
        assert_eq!(
            status_message("/p", 400, "Too many unspent outputs\nsecond line"),
            "/p: HTTP 400: Too many unspent outputs"
        );
        assert_eq!(status_message("/p", 502, ""), "/p: HTTP 502");
        assert_eq!(status_message("/p", 502, "  \n"), "/p: HTTP 502");
        assert_eq!(status_message("/p", 400, "a\u{1b}[31mb"), "/p: HTTP 400: a[31mb");
        let long = status_message("/p", 400, &"x".repeat(500));
        assert_eq!(long.len(), "/p: HTTP 400: ".len() + 200);
    }

    #[test]
    fn a_block_height_not_found_yet_is_asked_again() {
        assert!(retry_status("/block-height/978963", 404));
        assert!(retry_status("/blocks/tip/height", 503));
        assert!(!retry_status("/tx/ab/hex", 404));
        assert!(!retry_status("/scripthash/ab/utxo", 400));
    }
}
