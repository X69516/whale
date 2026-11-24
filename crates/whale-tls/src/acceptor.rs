use std::{fmt, sync::Arc, time::Duration};

use rustls::{
    ServerConfig,
    crypto::ring::default_provider,
    version::{TLS12, TLS13},
};
use rustls_pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    time::timeout,
};
use tokio_rustls::{TlsAcceptor as RustlsAcceptor, server::TlsStream};

use crate::{
    config::{TlsConfig, TlsVersion},
    error::TlsError,
};

/// Hardened TLS acceptor enforcing modern protocol versions and handshake timeouts.
#[derive(Clone)]
pub struct TlsAcceptor {
    inner: RustlsAcceptor,
    handshake_timeout: Duration,
}

impl fmt::Debug for TlsAcceptor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TlsAcceptor")
            .field("handshake_timeout", &self.handshake_timeout)
            .finish_non_exhaustive()
    }
}

impl TlsAcceptor {
    /// Builds a [`TlsAcceptor`] by loading PEM certificates and private key from disk.
    pub fn from_config(config: &TlsConfig) -> Result<Self, TlsError> {
        config.validate()?;

        let certs = CertificateDer::pem_file_iter(&config.cert_path)
            .map_err(|error| TlsError::CertificateLoad(error.to_string()))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| TlsError::CertificateLoad(error.to_string()))?;

        let key = PrivateKeyDer::from_pem_file(&config.key_path)
            .map_err(|error| TlsError::PrivateKeyLoad(error.to_string()))?;

        Self::from_der(
            certs,
            key,
            config.min_version,
            config.handshake_timeout,
            &config.alpn_protocols,
        )
    }

    /// Builds a [`TlsAcceptor`] from in-memory PEM-encoded certificate chain and private key.
    pub fn from_pem(
        cert_pem: &[u8],
        key_pem: &[u8],
        min_version: TlsVersion,
        handshake_timeout: Duration,
        alpn_protocols: &[Vec<u8>],
    ) -> Result<Self, TlsError> {
        if handshake_timeout.is_zero() {
            return Err(TlsError::InvalidConfig(
                "handshake_timeout must be greater than zero",
            ));
        }

        let certs = CertificateDer::pem_slice_iter(cert_pem)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| TlsError::CertificateLoad(error.to_string()))?;

        let key = PrivateKeyDer::from_pem_slice(key_pem)
            .map_err(|error| TlsError::PrivateKeyLoad(error.to_string()))?;

        Self::from_der(certs, key, min_version, handshake_timeout, alpn_protocols)
    }

    fn from_der(
        certs: Vec<CertificateDer<'static>>,
        key: PrivateKeyDer<'static>,
        min_version: TlsVersion,
        handshake_timeout: Duration,
        alpn_protocols: &[Vec<u8>],
    ) -> Result<Self, TlsError> {
        if certs.is_empty() {
            return Err(TlsError::EmptyCertificateChain);
        }

        let versions: &[&'static rustls::SupportedProtocolVersion] = match min_version {
            TlsVersion::Tls12 => &[&TLS13, &TLS12],
            TlsVersion::Tls13 => &[&TLS13],
        };

        let mut server_config = ServerConfig::builder_with_provider(Arc::new(default_provider()))
            .with_protocol_versions(versions)
            .map_err(|error| TlsError::ServerConfig(error.to_string()))?
            .with_no_client_auth()
            .with_single_cert(certs, key)
            .map_err(|error| TlsError::ServerConfig(error.to_string()))?;

        server_config.alpn_protocols = alpn_protocols.to_vec();

        Ok(Self {
            inner: RustlsAcceptor::from(Arc::new(server_config)),
            handshake_timeout,
        })
    }

    /// Performs a bounded TLS handshake on `stream`.
    pub async fn accept<S>(&self, stream: S) -> Result<TlsStream<S>, TlsError>
    where
        S: AsyncRead + AsyncWrite + Unpin,
    {
        match timeout(self.handshake_timeout, self.inner.accept(stream)).await {
            Ok(result) => Ok(result?),
            Err(_) => Err(TlsError::HandshakeTimeout),
        }
    }
}
