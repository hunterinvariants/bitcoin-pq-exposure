//! The connection to an Electrum server: TCP or TLS, one JSON-RPC message
//! per line, requests sent together and their answers matched by id.

use super::rpc::{parse_message, request_line, Message, Rpc};
use super::tls;
use crate::source::SourceError;
use serde_json::Value;
use std::collections::HashMap;
use std::fmt;
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::str::FromStr;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
/// How long the answers to one group of requests may take, all of them. A
/// server can take a while for a long history. The time counts from the
/// send to the last byte, so a server that sends a few bytes at a time
/// cannot hold the scan.
const ANSWER_TIME: Duration = Duration::from_secs(300);
const WRITE_TIMEOUT: Duration = Duration::from_secs(60);
/// The longest line that is read. The history of a script with many
/// transactions can be several megabytes.
const MAX_LINE: u64 = 64 * 1024 * 1024;
/// Requests sent before their answers are read. Few enough that the
/// requests fit the socket buffers while the server answers.
const BURST: usize = 50;

/// Where an Electrum server listens: `tcp://host:port` or `ssl://host:port`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerAddress {
    /// The host name or IP address.
    pub host: String,
    /// The port.
    pub port: u16,
    /// `true` for `ssl://`: the connection uses TLS.
    pub tls: bool,
}

impl FromStr for ServerAddress {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let (tls, rest) = if let Some(rest) = text.strip_prefix("tcp://") {
            (false, rest)
        } else if let Some(rest) = text.strip_prefix("ssl://") {
            (true, rest)
        } else {
            return Err(format!("{text}: give tcp://HOST:PORT or ssl://HOST:PORT"));
        };
        let (host, port) = match rest.strip_prefix('[') {
            // An IPv6 address, such as [::1]:50001.
            Some(inner) => {
                let (host, after) = inner.split_once(']').ok_or_else(|| format!("{text}: no closing ]"))?;
                (host, after.strip_prefix(':').ok_or_else(|| format!("{text}: no port"))?)
            }
            None => rest.rsplit_once(':').ok_or_else(|| format!("{text}: no port"))?,
        };
        if host.is_empty() || host.contains(['/', '[', ']']) || (host.contains(':') && !rest.starts_with('[')) {
            return Err(format!("{text}: not a host and port"));
        }
        let port: u16 = port.parse().map_err(|_| format!("{text}: {port:?} is not a port"))?;
        if port == 0 {
            return Err(format!("{text}: port 0"));
        }
        Ok(Self { host: host.to_string(), port, tls })
    }
}

impl fmt::Display for ServerAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let scheme = if self.tls { "ssl" } else { "tcp" };
        if self.host.contains(':') {
            write!(f, "{scheme}://[{}]:{}", self.host, self.port)
        } else {
            write!(f, "{scheme}://{}:{}", self.host, self.port)
        }
    }
}

/// The SHA-256 of a server certificate in DER form, as
/// `openssl x509 -noout -fingerprint -sha256` prints it. With a pin the
/// client accepts that certificate and no other, also when it is
/// self-signed, as the certificates of most self-hosted servers are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CertificatePin(pub [u8; 32]);

impl FromStr for CertificatePin {
    type Err = String;

    /// 64 hex digits, with or without colons between the bytes.
    fn from_str(text: &str) -> Result<Self, String> {
        let digits: String = text.trim().chars().filter(|c| *c != ':').collect();
        let bytes = hex::decode(&digits).map_err(|_| format!("{text}: not hex"))?;
        let bytes: [u8; 32] = bytes.try_into().map_err(|_| format!("{text}: not 32 bytes"))?;
        Ok(Self(bytes))
    }
}

impl fmt::Display for CertificatePin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let parts: Vec<String> = self.0.iter().map(|b| format!("{b:02X}")).collect();
        f.write_str(&parts.join(":"))
    }
}

/// A plain or a TLS stream.
enum Stream {
    Plain(TcpStream),
    Tls(Box<rustls::StreamOwned<rustls::ClientConnection, TcpStream>>),
}

impl Stream {
    fn socket(&self) -> &TcpStream {
        match self {
            Self::Plain(s) => s,
            Self::Tls(s) => &s.sock,
        }
    }
}

impl Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Self::Plain(s) => s.read(buf),
            Self::Tls(s) => s.read(buf),
        }
    }
}

impl Write for Stream {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            Self::Plain(s) => s.write(buf),
            Self::Tls(s) => s.write(buf),
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Self::Plain(s) => s.flush(),
            Self::Tls(s) => s.flush(),
        }
    }
}

struct Inner {
    reader: BufReader<Stream>,
    next_id: u64,
    /// Set after an error that leaves the stream in an unknown state.
    broken: bool,
}

/// A connection to one Electrum server.
pub struct Connection {
    address: ServerAddress,
    delay: Duration,
    inner: Mutex<Inner>,
}

impl Connection {
    /// Connects to `address`. For `ssl://`, `pin` names the certificate to
    /// accept; without a pin the server needs a certificate from a public
    /// authority for its host name. A pin with `tcp://` is an error.
    pub fn open(address: &ServerAddress, pin: Option<CertificatePin>) -> Result<Self, SourceError> {
        if pin.is_some() && !address.tls {
            return Err(SourceError::Backend(format!("{address}: a certificate pin needs ssl://")));
        }
        let fail = |what: &str, e: &dyn fmt::Display| SourceError::Backend(format!("{address}: {what}: {e}"));
        let tcp = connect_tcp(address).map_err(|e| fail("cannot connect", &e))?;
        tcp.set_read_timeout(Some(ANSWER_TIME)).map_err(|e| fail("socket", &e))?;
        tcp.set_write_timeout(Some(WRITE_TIMEOUT)).map_err(|e| fail("socket", &e))?;
        let stream = if address.tls {
            Stream::Tls(Box::new(tls::handshake(&address.host, tcp, pin).map_err(|e| fail("TLS", &e))?))
        } else {
            Stream::Plain(tcp)
        };
        Ok(Self {
            address: address.clone(),
            delay: Duration::ZERO,
            inner: Mutex::new(Inner { reader: BufReader::new(stream), next_id: 0, broken: false }),
        })
    }

    /// A pause before each group of requests.
    pub fn with_delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// The server this client talks to.
    pub fn address(&self) -> &ServerAddress {
        &self.address
    }

    /// Sends one burst of requests and reads all of their answers. The
    /// first error the server answered with is returned after the rest of
    /// the burst is read, so the stream stays in order.
    fn burst(&self, inner: &mut Inner, requests: &[(&str, Vec<Value>)]) -> Result<Vec<Value>, Failure> {
        if !self.delay.is_zero() {
            std::thread::sleep(self.delay);
        }
        let mut ids: HashMap<u64, usize> = HashMap::new();
        let mut text = String::new();
        for (index, (method, params)) in requests.iter().enumerate() {
            inner.next_id += 1;
            ids.insert(inner.next_id, index);
            text.push_str(&request_line(inner.next_id, method, params));
        }
        let stream = inner.reader.get_mut();
        stream
            .write_all(text.as_bytes())
            .and_then(|()| stream.flush())
            .map_err(|e| Failure::Broken(self.error(&format!("send: {e}"))))?;

        let deadline = Instant::now() + ANSWER_TIME;
        let mut results: Vec<Value> = vec![Value::Null; requests.len()];
        let mut first_error: Option<SourceError> = None;
        while !ids.is_empty() {
            let line = read_line(&mut inner.reader, deadline).map_err(|e| Failure::Broken(self.error(&e)))?;
            if line.iter().all(u8::is_ascii_whitespace) {
                continue;
            }
            match parse_message(&line).map_err(|e| Failure::Broken(self.error(&e.to_string())))? {
                Message::Notification => {}
                Message::Response { id, outcome } => {
                    let index = ids.remove(&id).ok_or_else(|| {
                        Failure::Broken(self.error(&format!("an answer to a request it was not sent ({id})")))
                    })?;
                    match outcome {
                        Ok(value) => results[index] = value,
                        Err(message) => {
                            first_error.get_or_insert_with(|| self.error(&format!("{}: {message}", requests[index].0)));
                        }
                    }
                }
            }
        }
        match first_error {
            Some(err) => Err(Failure::Server(err)),
            None => Ok(results),
        }
    }

    fn error(&self, message: &str) -> SourceError {
        SourceError::Backend(format!("{}: {message}", self.address))
    }
}

/// Why a burst failed.
enum Failure {
    /// The server answered every request, one of them with an error.
    Server(SourceError),
    /// The stream failed or carried something else than answers. Answers
    /// may be left unread, so the connection is not used again.
    Broken(SourceError),
}

impl Rpc for Connection {
    fn call(&self, method: &str, params: Vec<Value>) -> Result<Value, SourceError> {
        Ok(self.calls(&[(method, params)])?.remove(0))
    }

    fn calls(&self, requests: &[(&str, Vec<Value>)]) -> Result<Vec<Value>, SourceError> {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if inner.broken {
            return Err(self.error("the connection failed before"));
        }
        let mut results = Vec::with_capacity(requests.len());
        for burst in requests.chunks(BURST) {
            match self.burst(&mut inner, burst) {
                Ok(values) => results.extend(values),
                Err(Failure::Server(err)) => return Err(err),
                Err(Failure::Broken(err)) => {
                    inner.broken = true;
                    return Err(err);
                }
            }
        }
        Ok(results)
    }
}

fn connect_tcp(address: &ServerAddress) -> std::io::Result<TcpStream> {
    let mut last = None;
    for socket in (address.host.as_str(), address.port).to_socket_addrs()? {
        match TcpStream::connect_timeout(&socket, CONNECT_TIMEOUT) {
            Ok(stream) => return Ok(stream),
            Err(e) => last = Some(e),
        }
    }
    Err(last.unwrap_or_else(|| std::io::Error::other("the host has no address")))
}

/// One line, without its end. An error at the end of the stream, past
/// [`MAX_LINE`], or when the deadline has passed.
fn read_line(reader: &mut BufReader<Stream>, deadline: Instant) -> Result<Vec<u8>, String> {
    let late = || format!("no answer within {} seconds", ANSWER_TIME.as_secs());
    let mut line = Vec::new();
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(late());
        }
        // Each read waits no longer than what is left.
        reader.get_ref().socket().set_read_timeout(Some(left)).map_err(|e| e.to_string())?;
        let buffer = match reader.fill_buf() {
            Ok(buffer) => buffer,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => return Err(late()),
            Err(e) => return Err(e.to_string()),
        };
        if buffer.is_empty() {
            return Err(if line.is_empty() {
                "the server closed the connection".into()
            } else {
                "the server closed the connection in the middle of an answer".into()
            });
        }
        let end = buffer.iter().position(|b| *b == b'\n');
        let take = end.map_or(buffer.len(), |i| i + 1);
        line.extend_from_slice(&buffer[..take]);
        reader.consume(take);
        if end.is_some() {
            line.pop();
        }
        if line.len() as u64 > MAX_LINE {
            return Err(format!("an answer longer than {MAX_LINE} bytes"));
        }
        if end.is_some() {
            return Ok(line);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_name_the_scheme_the_host_and_the_port() {
        let plain: ServerAddress = "tcp://127.0.0.1:50001".parse().unwrap();
        assert_eq!(plain, ServerAddress { host: "127.0.0.1".into(), port: 50001, tls: false });
        let tls: ServerAddress = "ssl://node.local:50002".parse().unwrap();
        assert_eq!(tls, ServerAddress { host: "node.local".into(), port: 50002, tls: true });
        let v6: ServerAddress = "tcp://[::1]:50001".parse().unwrap();
        assert_eq!(v6, ServerAddress { host: "::1".into(), port: 50001, tls: false });
        for address in [plain, tls, v6] {
            assert_eq!(address.to_string().parse::<ServerAddress>().unwrap(), address);
        }
        for bad in [
            "127.0.0.1:50001",
            "http://host:80",
            "tcp://host",
            "tcp://:50001",
            "tcp://host:0",
            "tcp://host:x",
            "tcp://host:50001/path",
            "tcp://::1:50001",
            "tcp://[::1]50001",
        ] {
            assert!(bad.parse::<ServerAddress>().is_err(), "{bad}");
        }
    }

    #[test]
    fn a_pin_is_read_as_openssl_prints_it() {
        let colons = "AB:".repeat(31) + "CD";
        let pin: CertificatePin = colons.parse().unwrap();
        assert_eq!(pin.0[0], 0xab);
        assert_eq!(pin.0[31], 0xcd);
        assert_eq!(pin.to_string(), colons);
        assert_eq!("ab".repeat(31).to_string() + "cd", hex::encode(pin.0));
        assert_eq!(("ab".repeat(31) + "cd").parse::<CertificatePin>().unwrap(), pin);
        assert!("ab".repeat(31).parse::<CertificatePin>().is_err());
        assert!("zz".repeat(32).parse::<CertificatePin>().is_err());
    }

    /// A reader on a local connection whose other end `serve` writes to.
    fn served(serve: impl FnOnce(TcpStream) + Send + 'static) -> BufReader<Stream> {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        std::thread::spawn(move || serve(listener.accept().unwrap().0));
        BufReader::new(Stream::Plain(TcpStream::connect(address).unwrap()))
    }

    #[test]
    fn an_answer_sent_a_few_bytes_at_a_time_runs_out_of_time() {
        let mut reader = served(|mut stream| {
            for _ in 0..100 {
                if stream.write_all(b"{").is_err() {
                    return;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        });
        let start = Instant::now();
        let err = read_line(&mut reader, start + Duration::from_millis(300)).unwrap_err();
        assert!(err.starts_with("no answer within"), "{err}");
        assert!(start.elapsed() < Duration::from_secs(1), "{:?}", start.elapsed());
    }

    #[test]
    fn a_silent_server_runs_out_of_time() {
        let mut reader = served(|stream| {
            std::thread::sleep(Duration::from_secs(2));
            drop(stream);
        });
        let start = Instant::now();
        let err = read_line(&mut reader, start + Duration::from_millis(200)).unwrap_err();
        assert!(err.starts_with("no answer within"), "{err}");
        assert!(start.elapsed() < Duration::from_secs(1), "{:?}", start.elapsed());
    }

    #[test]
    fn lines_are_read_whole_within_the_time() {
        let mut reader = served(|mut stream| {
            for part in [&b"{\"id\":"[..], b"1}\n{\"id\"", b":2}\n", b"half"] {
                stream.write_all(part).unwrap();
                std::thread::sleep(Duration::from_millis(10));
            }
        });
        let deadline = Instant::now() + Duration::from_secs(5);
        assert_eq!(read_line(&mut reader, deadline).unwrap(), br#"{"id":1}"#);
        assert_eq!(read_line(&mut reader, deadline).unwrap(), br#"{"id":2}"#);
        let err = read_line(&mut reader, deadline).unwrap_err();
        assert_eq!(err, "the server closed the connection in the middle of an answer");
    }
}
