use std::net::SocketAddr;
use shared::network::{get_or_generate_certs, create_server_endpoint, create_client_endpoint};
use shared::protocol::framing::{write_frame_finish, read_frame_required};

#[tokio::test]
async fn test_quic_network_and_framing() {
    // Install default crypto provider for rustls
    let _ = rustls::crypto::ring::default_provider().install_default();

    // 1. Initialise endpoints
    let server_addr: SocketAddr = "127.0.0.1:0".parse().unwrap();
    let server_endpoint = create_server_endpoint(server_addr).expect("Failed to create server endpoint");
    let bound_addr = server_endpoint.local_addr().expect("Failed to get local addr");

    // Make sure certs are on disk and read them
    let _certs = get_or_generate_certs().expect("Failed to get certs");
    let ca_cert = std::fs::read("certs/ca_cert.der").expect("Failed to read ca cert");
    let client_cert = std::fs::read("certs/client_cert.der").expect("Failed to read client cert");
    let client_key = std::fs::read("certs/client_key.der").expect("Failed to read client key");

    let client_bind_addr: SocketAddr = "127.0.0.1:0".parse().unwrap();
    let client_endpoint = create_client_endpoint(
        client_bind_addr,
        &ca_cert,
        &client_cert,
        &client_key,
    ).expect("Failed to create client endpoint");

    // 2. Connect client and accept server
    let server_handle = tokio::spawn(async move {
        let incoming = server_endpoint.accept().await.expect("Failed to accept connection");
        let connection = incoming.await.expect("Failed to establish server connection");
        
        // Accept a unidirectional stream
        let mut recv_stream = connection.accept_uni().await.expect("Failed to accept uni stream");
        let received_payload = read_frame_required(&mut recv_stream).await.expect("Failed to read frame");
        
        (connection, received_payload)
    });

    let client_connection = client_endpoint
        .connect(bound_addr, "localhost")
        .expect("Failed to initiate connect")
        .await
        .expect("Failed to establish client connection");

    // Open unidirectional stream
    let mut send_stream = client_connection.open_uni().await.expect("Failed to open uni stream");
    
    // Write frame
    let payload = b"Hello, Cumster QUIC framing!";
    write_frame_finish(&mut send_stream, payload).await.expect("Failed to write frame");

    // Wait for server to receive
    let (server_conn, received_payload) = server_handle.await.expect("Server task panicked");

    assert_eq!(received_payload, payload);

    // Clean up
    client_connection.close(0u32.into(), b"done");
    server_conn.close(0u32.into(), b"done");
}
