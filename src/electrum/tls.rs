//! TLS for `ssl://` servers: either a certificate from a public authority
//! for the host name, or exactly the certificate the holder pinned.

use super::CertificatePin;
use crate::script::sha256;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{verify_tls13_signature_with_raw_key, CryptoProvider, WebPkiSupportedAlgorithms};
use rustls::pki_types::{CertificateDer, ServerName, SubjectPublicKeyInfoDer, UnixTime};
use rustls::{CertificateError, ClientConfig, ClientConnection, DigitallySignedStruct, PeerMisbehaved};
use rustls::{RootCertStore, SignatureScheme, StreamOwned};
use std::net::TcpStream;
use std::sync::Arc;

/// Runs the TLS handshake on `tcp`, so that a certificate that is refused
/// fails here and not at the first request.
pub(super) fn handshake(
    host: &str,
    mut tcp: TcpStream,
    pin: Option<CertificatePin>,
) -> Result<StreamOwned<ClientConnection, TcpStream>, String> {
    // rustls deprecates this provider because its key exchange is not
    // post-quantum: a recording of the session could later show which
    // scripts were asked about. It is the provider the Esplora client
    // already uses, so no second crypto library is built. The guide says so.
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let pinned = pin.is_some();
    let builder = ClientConfig::builder_with_provider(provider.clone())
        .with_safe_default_protocol_versions()
        .map_err(|e| e.to_string())?;
    let config = match pin {
        None => {
            let roots = RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
            builder.with_root_certificates(roots).with_no_client_auth()
        }
        Some(pin) => builder
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(Pinned { pin, provider }))
            .with_no_client_auth(),
    };
    let name = ServerName::try_from(host.to_string()).map_err(|e| format!("{host}: {e}"))?;
    let mut connection = ClientConnection::new(Arc::new(config), name).map_err(|e| e.to_string())?;
    while connection.is_handshaking() {
        connection.complete_io(&mut tcp).map_err(|e| refused(e, pinned))?;
    }
    Ok(StreamOwned::new(connection, tcp))
}

/// The handshake error. A certificate refused without a pin is most often a
/// self-signed one, so the message says what to give.
fn refused(error: std::io::Error, pinned: bool) -> String {
    let certificate = matches!(
        error.get_ref().and_then(|e| e.downcast_ref::<rustls::Error>()),
        Some(rustls::Error::InvalidCertificate(_))
    );
    if certificate && !pinned {
        format!("{error}; for a self-signed certificate, give its SHA-256 fingerprint as a pin")
    } else {
        error.to_string()
    }
}

/// Accepts the pinned certificate and nothing else. Its name, dates and
/// X.509 version are not checked: the pin says which certificate the
/// holder's server has. The handshake signature is checked against the
/// certificate's public key, so the server must hold the certificate's key.
///
/// The public key is read here and not by webpki, which takes only X.509
/// version 3. Self-signed certificates made with `openssl x509 -req`, as the
/// ElectrumX guide does, are version 1.
#[derive(Debug)]
struct Pinned {
    pin: CertificatePin,
    provider: Arc<CryptoProvider>,
}

impl ServerCertVerifier for Pinned {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let found = CertificatePin(sha256(end_entity.as_ref()));
        if found == self.pin {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(rustls::Error::General(format!("the server's certificate has SHA-256 {found}, not the pinned one")))
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let algorithms = &self.provider.signature_verification_algorithms;
        verify_tls12(message, &public_key(cert)?, dss.scheme, dss.signature(), algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let key = public_key(cert)?;
        let spki = SubjectPublicKeyInfoDer::from(key.der);
        verify_tls13_signature_with_raw_key(message, &spki, dss, &self.provider.signature_verification_algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider.signature_verification_algorithms.supported_schemes()
    }
}

/// What rustls's `verify_tls12_signature` does, with the public key read
/// here: TLS 1.2 does not say the key type, so each algorithm of the scheme
/// for the key's type is tried.
fn verify_tls12(
    message: &[u8],
    key: &PublicKey<'_>,
    scheme: SignatureScheme,
    signature: &[u8],
    algorithms: &WebPkiSupportedAlgorithms,
) -> Result<HandshakeSignatureValid, rustls::Error> {
    let (_, candidates) = algorithms
        .mapping
        .iter()
        .find(|(supported, _)| *supported == scheme)
        .ok_or(rustls::Error::PeerMisbehaved(PeerMisbehaved::SignedHandshakeWithUnadvertisedSigScheme))?;
    let verified = candidates
        .iter()
        .filter(|algorithm| algorithm.public_key_alg_id().as_ref() == key.algorithm)
        .any(|algorithm| algorithm.verify_signature(key.bits, message, signature).is_ok());
    if verified {
        Ok(HandshakeSignatureValid::assertion())
    } else {
        Err(rustls::Error::InvalidCertificate(CertificateError::BadSignature))
    }
}

/// The subjectPublicKeyInfo of a certificate.
struct PublicKey<'a> {
    /// The whole DER element.
    der: &'a [u8],
    /// The contents of its AlgorithmIdentifier.
    algorithm: &'a [u8],
    /// The key, the contents of its BIT STRING.
    bits: &'a [u8],
}

/// Reads the public key of a certificate of any X.509 version (RFC 5280,
/// section 4.1). Nothing else of it is read.
fn public_key<'a>(cert: &'a CertificateDer<'_>) -> Result<PublicKey<'a>, rustls::Error> {
    read_public_key(cert.as_ref()).ok_or(rustls::Error::InvalidCertificate(CertificateError::BadEncoding))
}

fn read_public_key(cert: &[u8]) -> Option<PublicKey<'_>> {
    const SEQUENCE: u8 = 0x30;
    let certificate = expect(cert, SEQUENCE)?.contents;
    let mut tbs = expect(certificate, SEQUENCE)?.contents;
    // [0] version, absent in version 1; serialNumber, signature, issuer,
    // validity, subject.
    if tbs.first() == Some(&0xa0) {
        tbs = element(tbs)?.rest;
    }
    for _ in 0..5 {
        tbs = element(tbs)?.rest;
    }
    let info = expect(tbs, SEQUENCE)?;
    let algorithm = expect(info.contents, SEQUENCE)?;
    let bits = expect(algorithm.rest, 0x03)?;
    // A key is a whole number of bytes: no unused bits.
    let (0, key) = bits.contents.split_first()? else { return None };
    Some(PublicKey { der: info.whole, algorithm: algorithm.contents, bits: key })
}

/// One DER element and what follows it.
struct Element<'a> {
    tag: u8,
    whole: &'a [u8],
    contents: &'a [u8],
    rest: &'a [u8],
}

/// The element at the start of `der`, if its length is in DER form and fits.
fn element(der: &[u8]) -> Option<Element<'_>> {
    let (&tag, after_tag) = der.split_first()?;
    let (&first, after) = after_tag.split_first()?;
    let (length, body) = if first < 0x80 {
        (usize::from(first), after)
    } else {
        let count = usize::from(first & 0x7f);
        if !(1..=4).contains(&count) || after.len() < count || after[0] == 0 {
            return None;
        }
        let length = after[..count].iter().fold(0usize, |n, byte| n << 8 | usize::from(*byte));
        if length < 0x80 {
            return None;
        }
        (length, &after[count..])
    };
    if body.len() < length {
        return None;
    }
    let header = der.len() - body.len();
    Some(Element { tag, whole: &der[..header + length], contents: &body[..length], rest: &body[length..] })
}

/// The element at the start of `der` if it has this tag.
fn expect(der: &[u8], tag: u8) -> Option<Element<'_>> {
    element(der).filter(|e| e.tag == tag)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_public_key_is_the_certificates_and_a_cut_certificate_has_none() {
        let certified = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
        let cert = certified.cert.der();
        let key = public_key(cert).unwrap();
        assert_eq!(key.der, certified.key_pair.public_key_der());
        let info = expect(key.der, 0x30).unwrap();
        assert_eq!(expect(info.contents, 0x30).unwrap().contents, key.algorithm);
        assert!(key.bits.len() == 65 && key.bits[0] == 4, "an uncompressed P-256 point");
        for end in 0..cert.len() {
            assert!(read_public_key(&cert[..end]).is_none(), "cut at {end}");
        }
    }

    /// TLS 1.2 does not tie the curve to the scheme: a P-256 key may sign
    /// with SHA-384, a scheme rustls maps to the P-384 algorithm first. The
    /// key and the signature were made once with OpenSSL, `openssl dgst
    /// -sha384 -sign`, and the private key thrown away.
    #[test]
    fn tls12_takes_the_algorithm_for_the_key_type() {
        let spki = hex::decode(concat!(
            "3059301306072a8648ce3d020106082a8648ce3d030107034200044db80fb28dda706047bb6b1f8f41b8d25d9bb0",
            "0260f4c25ea43958b6c860edee172987c7edc91e475b26f3699ab21e3cb189c26bf0d37b108f253d0662127301"
        ))
        .unwrap();
        let signature = hex::decode(concat!(
            "304402200f7a0c92fc9c0caaea5031d3c61ef3172294b01a0cc3f458d94c2e07c4f36e870220112f03da89e194",
            "d675396b1c737fcc1eb30a0022c61442ff0cb8d533dd32fcbb"
        ))
        .unwrap();
        let info = expect(&spki, 0x30).unwrap();
        let algorithm = expect(info.contents, 0x30).unwrap();
        let bits = &expect(algorithm.rest, 0x03).unwrap().contents[1..];
        let key = PublicKey { der: &spki, algorithm: algorithm.contents, bits };
        #[allow(deprecated)]
        let provider = rustls::crypto::ring::default_provider();
        let algorithms = &provider.signature_verification_algorithms;
        let verify = |scheme, message: &[u8]| verify_tls12(message, &key, scheme, &signature, algorithms);
        assert!(verify(SignatureScheme::ECDSA_NISTP384_SHA384, b"the handshake").is_ok());
        assert!(verify(SignatureScheme::ECDSA_NISTP384_SHA384, b"another message").is_err());
        assert!(verify(SignatureScheme::ECDSA_NISTP256_SHA256, b"the handshake").is_err());
        assert!(verify(SignatureScheme::RSA_PSS_SHA384, b"the handshake").is_err());
    }

    #[test]
    fn lengths_must_be_der() {
        assert_eq!(element(&[0x04, 0x01, 0xaa, 0xbb]).map(|e| (e.contents, e.rest)), Some((&[0xaa][..], &[0xbb][..])));
        let long = [&[0x04, 0x81, 0x80][..], &[0; 0x80]].concat();
        assert_eq!(element(&long).unwrap().contents.len(), 0x80);
        // A short length in long form, a leading zero, too many length bytes.
        assert!(element(&[0x04, 0x81, 0x01, 0xaa]).is_none());
        assert!(element(&[0x04, 0x82, 0x00, 0x80]).is_none());
        assert!(element(&[0x04, 0x85, 1, 0, 0, 0, 0]).is_none());
        assert!(element(&[0x04, 0x80]).is_none());
        assert!(element(&[0x04, 0x02, 0xaa]).is_none());
    }
}
