use anyhow::Result;
use quinn::{ClientConfig, Endpoint, ServerConfig, TransportConfig};
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use std::fs;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

pub struct Certificates {
    pub ca_cert: CertificateDer<'static>,
    pub server_cert: CertificateDer<'static>,
    pub server_key: PrivateKeyDer<'static>,
    pub client_cert: CertificateDer<'static>,
    pub client_key: PrivateKeyDer<'static>,
}

pub fn get_or_generate_certs() -> Result<Certificates> {
    let cert_dir = Path::new("certs");
    if !cert_dir.exists() {
        fs::create_dir_all(cert_dir)?;
    }

    let ca_cert_path = cert_dir.join("ca_cert.der");
    let server_cert_path = cert_dir.join("server_cert.der");
    let server_key_path = cert_dir.join("server_key.der");
    let client_cert_path = cert_dir.join("client_cert.der");
    let client_key_path = cert_dir.join("client_key.der");

    if ca_cert_path.exists() && server_cert_path.exists() && client_cert_path.exists() {
        let ca_cert_bytes = fs::read(&ca_cert_path)?;
        let server_cert_bytes = fs::read(&server_cert_path)?;
        let server_key_bytes = fs::read(&server_key_path)?;
        let client_cert_bytes = fs::read(&client_cert_path)?;
        let client_key_bytes = fs::read(&client_key_path)?;

        Ok(Certificates {
            ca_cert: ca_cert_bytes.into(),
            server_cert: server_cert_bytes.into(),
            server_key: PrivateKeyDer::Pkcs8(server_key_bytes.into()),
            client_cert: client_cert_bytes.into(),
            client_key: PrivateKeyDer::Pkcs8(client_key_bytes.into()),
        })
    } else {
        use rcgen::{BasicConstraints, CertificateParams, IsCa, KeyPair};

        // 1. Generate CA
        let mut ca_params = CertificateParams::new(vec!["CumsterCA".to_string()])?;
        ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        let ca_key = KeyPair::generate()?;
        let ca_cert = ca_params.self_signed(&ca_key)?;
        let ca_cert_der: CertificateDer<'static> = ca_cert.der().clone();

        // 2. Generate Server Cert
        let server_params = CertificateParams::new(vec![
            "cumster.local".to_string(),
            "127.0.0.1".to_string(),
            "localhost".to_string(),
        ])?;
        let server_key = KeyPair::generate()?;
        let server_cert = server_params.signed_by(&server_key, &ca_cert, &ca_key)?;
        let server_cert_der: CertificateDer<'static> = server_cert.der().clone();
        let server_key_der = server_key.serialize_der();

        // 3. Generate Client Cert
        let client_params = CertificateParams::new(vec!["cumster.client".to_string()])?;
        let client_key = KeyPair::generate()?;
        let client_cert = client_params.signed_by(&client_key, &ca_cert, &ca_key)?;
        let client_cert_der: CertificateDer<'static> = client_cert.der().clone();
        let client_key_der = client_key.serialize_der();

        // Save to disk
        fs::write(&ca_cert_path, ca_cert_der.as_ref())?;
        fs::write(&server_cert_path, server_cert_der.as_ref())?;
        fs::write(&server_key_path, &server_key_der)?;
        fs::write(&client_cert_path, client_cert_der.as_ref())?;
        fs::write(&client_key_path, &client_key_der)?;

        Ok(Certificates {
            ca_cert: ca_cert_der,
            server_cert: server_cert_der,
            server_key: PrivateKeyDer::Pkcs8(server_key_der.into()),
            client_cert: client_cert_der,
            client_key: PrivateKeyDer::Pkcs8(client_key_der.into()),
        })
    }
}

#[must_use] 
pub fn create_server_transport_config() -> Arc<TransportConfig> {
    let mut transport_config = TransportConfig::default();
    transport_config.max_idle_timeout(Some(Duration::from_mins(1).try_into().unwrap()));
    transport_config.keep_alive_interval(Some(Duration::from_secs(15)));
    // Optimize receive windows for high-throughput benchmarking/data transfer
    transport_config.stream_receive_window((2u32 * 1024 * 1024).into());
    transport_config.receive_window((8u32 * 1024 * 1024).into());
    Arc::new(transport_config)
}

#[must_use] 
pub fn create_client_transport_config() -> Arc<TransportConfig> {
    let mut transport_config = TransportConfig::default();
    // 60s idle timeout: streaming sessions send frames every ~33ms, but brief pauses
    // (encoder reconfig, DXGI reacquire) shouldn't kill the connection.
    transport_config.max_idle_timeout(Some(Duration::from_mins(1).try_into().unwrap()));
    // 15s keep-alive to match server config
    transport_config.keep_alive_interval(Some(Duration::from_secs(15)));
    // Optimize receive windows for high-throughput benchmarking/data transfer
    transport_config.stream_receive_window((2u32 * 1024 * 1024).into());
    transport_config.receive_window((8u32 * 1024 * 1024).into());
    Arc::new(transport_config)
}


pub fn create_server_endpoint(bind_addr: SocketAddr) -> Result<Endpoint> {
    let certs = get_or_generate_certs()?;

    // Create RootCertStore with our CA
    let mut roots = rustls::RootCertStore::empty();
    roots.add(certs.ca_cert)?;

    // Create a client cert verifier that requires clients to be signed by our CA
    let client_verifier = rustls::server::WebPkiClientVerifier::builder(Arc::new(roots))
        .build()
        .map_err(|e| anyhow::anyhow!("Failed to build client verifier: {e}"))?;

    let mut crypto = rustls::ServerConfig::builder()
        .with_client_cert_verifier(client_verifier)
        .with_single_cert(vec![certs.server_cert], certs.server_key)?;

    crypto.alpn_protocols = vec![b"cumster-c2".to_vec()];
    crypto.max_early_data_size = u32::MAX;

    let mut server_config = ServerConfig::with_crypto(Arc::new(
        quinn::crypto::rustls::QuicServerConfig::try_from(crypto)
            .expect("Failed to create QuicServerConfig"),
    ));

    server_config.transport_config(create_server_transport_config());

    let endpoint = Endpoint::server(server_config, bind_addr)?;
    Ok(endpoint)
}

#[derive(Debug)]
struct SkipServerNameVerification {
    inner: Arc<dyn rustls::client::danger::ServerCertVerifier>,
}

impl rustls::client::danger::ServerCertVerifier for SkipServerNameVerification {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        _server_name: &rustls::pki_types::ServerName<'_>,
        ocsp_response: &[u8],
        now: rustls::pki_types::UnixTime,
    ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        let dummy_name = rustls::pki_types::ServerName::try_from("localhost").unwrap();
        self.inner.verify_server_cert(end_entity, intermediates, &dummy_name, ocsp_response, now)
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        self.inner.verify_tls12_signature(message, cert, dss)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        self.inner.verify_tls13_signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        self.inner.supported_verify_schemes()
    }
}

pub fn create_client_endpoint(
    bind_addr: SocketAddr,
    ca_cert_der: &[u8],
    client_cert_der: &[u8],
    client_key_der: &[u8],
) -> Result<Endpoint> {
    // Verify Server using our CA
    let mut roots = rustls::RootCertStore::empty();
    roots.add(ca_cert_der.to_vec().into())?;

    let default_verifier = rustls::client::WebPkiServerVerifier::builder(Arc::new(roots)).build()
        .map_err(|e| anyhow::anyhow!("Failed to build WebPkiServerVerifier: {e}"))?;

    let mut crypto = rustls::ClientConfig::builder()
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(SkipServerNameVerification {
            inner: default_verifier,
        }))
        .with_client_auth_cert(
            vec![client_cert_der.to_vec().into()],
            PrivateKeyDer::Pkcs8(client_key_der.to_vec().into()),
        )?;

    crypto.alpn_protocols = vec![b"cumster-c2".to_vec()];
    crypto.enable_early_data = true;

    let mut client_config = ClientConfig::new(Arc::new(
        quinn::crypto::rustls::QuicClientConfig::try_from(crypto)
            .expect("Failed to create QuicClientConfig"),
    ));

    client_config.transport_config(create_client_transport_config());

    let mut endpoint = Endpoint::client(bind_addr)?;
    endpoint.set_default_client_config(client_config);
    Ok(endpoint)
}

