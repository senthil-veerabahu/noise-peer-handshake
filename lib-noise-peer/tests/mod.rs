use std::env;
use futures::future::BoxFuture;
use futures::FutureExt;
use libp2p_tcp::tokio::TcpStream;
use tokio::io::DuplexStream;
//use tokio::net::TcpStream;
use tracing::{debug, info, Level, trace};
use tracing_subscriber::{EnvFilter, fmt, prelude::*};
use tracing_subscriber::util::SubscriberInitExt;
use lib_noise_peer::errors::NoiseError;
use lib_noise_peer::noisepeer::{AuthenticatedNoisePeer, Config, IORequest, NoisePeer, TCPConfig};


struct InMemoryStreamConfig;

impl Config for InMemoryStreamConfig {
    type IO = DuplexStream;
    type FutureIO = TcpStream;
}

fn create_noise_peer(stream: DuplexStream, initiator: bool) -> Result<NoisePeer<InMemoryStreamConfig>, NoiseError> {
    let id_keys = libp2p_identity::Keypair::generate_ed25519();
    let init_data: lib_noise_peer::noisepeer::NoiseInitData<InMemoryStreamConfig> = (stream, id_keys, "Noise_XX_25519_ChaChaPoly_SHA256".to_owned(), initiator);
    let mut noise_peer: NoisePeer<InMemoryStreamConfig> = init_data.try_into()?;
    Ok(noise_peer)
}


#[tokio::test]
async fn test_e2e_noise_handshake() {
    let (mut client, mut server) = tokio::io::duplex(2048);
    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(EnvFilter::from_default_env().add_directive(Level::DEBUG.into()))
        .init();


    let (mut client, mut server) = tokio::io::duplex(2048);

    let connection: BoxFuture<Result<(), NoiseError>> = async {
        let mut initiator = create_noise_peer(client, true)?;
        let mut respoder = create_noise_peer(server, false)?;
        //initiator.execute_handshake(true).await?;
        let result = tokio::join!(initiator.execute_handshake(true), respoder.execute_handshake(false));
        result.0?;
        result.1?;

        debug!("===============================");
        debug!("Handshake succesfully completed");
        debug!("===============================");

        let mut authenticated_initiator: AuthenticatedNoisePeer<InMemoryStreamConfig> = initiator.try_into()?;
        let mut authenticated_responder: AuthenticatedNoisePeer<InMemoryStreamConfig> = respoder.try_into()?;

        let mut read_data = Vec::default();
        let initiator_hello = b"hello from initiator";
        authenticated_initiator.noise_stream.write(initiator_hello).await?;
        authenticated_responder.noise_stream.read(&mut read_data).await?;
        assert_eq!(initiator_hello, &read_data[..]);


        let mut read_data = Vec::default();
        let mut responder_hello = b"hello from responder";
        authenticated_responder.noise_stream.write(responder_hello).await?;
        authenticated_initiator.noise_stream.read(&mut read_data).await?;
        assert_eq!(responder_hello, &read_data[..]);
        Ok(())
    }.boxed();
    connection.await.unwrap();
}

