use anyhow::Result;
use shared::network::create_client_endpoint;

pub fn get_client_endpoint(bind_addr: std::net::SocketAddr) -> Result<quinn::Endpoint> {
    let ca_cert = include_bytes!("../../certs/ca_cert.der");
    let client_cert = include_bytes!("../../certs/client_cert.der");
    let client_key = include_bytes!("../../certs/client_key.der");

    create_client_endpoint(bind_addr, ca_cert, client_cert, client_key)
}
