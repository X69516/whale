#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

pub mod acceptor;
pub mod config;
pub mod error;

pub use acceptor::TlsAcceptor;
pub use config::{TlsConfig, TlsVersion};
pub use error::TlsError;

#[cfg(test)]
mod tests {
    use std::{sync::Arc, time::Duration};

    use rustls::{ClientConfig, RootCertStore, crypto::ring::default_provider};
    use rustls_pki_types::{CertificateDer, ServerName, pem::PemObject};
    use tokio::io::{AsyncReadExt, AsyncWriteExt, duplex};
    use tokio_rustls::TlsConnector;

    use super::*;

    fn generate_test_cert() -> (Vec<u8>, Vec<u8>) {
        let cert = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
        (
            cert.cert.pem().into_bytes(),
            cert.key_pair.serialize_pem().into_bytes(),
        )
    }

    #[test]
    fn rejects_empty_certificate_pem() {
        let (_, key_pem) = generate_test_cert();

        let err = TlsAcceptor::from_pem(
            b"",
            &key_pem,
            TlsVersion::Tls12,
            Duration::from_secs(5),
            &[],
        )
        .unwrap_err();

        assert!(matches!(err, TlsError::EmptyCertificateChain));
    }

    #[tokio::test]
    async fn completes_tls_handshake_and_data_exchange() {
        let (cert_pem, key_pem) = generate_test_cert();

        let acceptor = TlsAcceptor::from_pem(
            &cert_pem,
            &key_pem,
            TlsVersion::Tls13,
            Duration::from_secs(5),
            &[b"http/1.1".to_vec()],
        )
        .unwrap();

        let mut roots = RootCertStore::empty();
        for cert in CertificateDer::pem_slice_iter(&cert_pem) {
            roots.add(cert.unwrap()).unwrap();
        }

        let client_config = ClientConfig::builder_with_provider(Arc::new(default_provider()))
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_root_certificates(roots)
            .with_no_client_auth();
        let connector = TlsConnector::from(Arc::new(client_config));

        let (client_io, server_io) = duplex(8192);
        let server_name = ServerName::try_from("localhost").unwrap();

        let server_task = tokio::spawn(async move {
            let mut stream = acceptor.accept(server_io).await.unwrap();
            let mut buf = [0u8; 5];
            stream.read_exact(&mut buf).await.unwrap();
            assert_eq!(&buf, b"hello");
            stream.write_all(b"world").await.unwrap();
            stream.shutdown().await.unwrap();
        });

        let mut client_stream = connector.connect(server_name, client_io).await.unwrap();
        client_stream.write_all(b"hello").await.unwrap();
        client_stream.flush().await.unwrap();

        let mut reply = [0u8; 5];
        client_stream.read_exact(&mut reply).await.unwrap();
        assert_eq!(&reply, b"world");

        server_task.await.unwrap();
    }

    #[tokio::test]
    async fn times_out_stalled_handshake() {
        let (cert_pem, key_pem) = generate_test_cert();
        let acceptor = TlsAcceptor::from_pem(
            &cert_pem,
            &key_pem,
            TlsVersion::Tls12,
            Duration::from_millis(30),
            &[],
        )
        .unwrap();

        let (_client_io, server_io) = duplex(1024);
        let err = acceptor.accept(server_io).await.unwrap_err();
        assert!(matches!(err, TlsError::HandshakeTimeout));
    }
}
