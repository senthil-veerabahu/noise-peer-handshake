use std::env;
use futures::future::BoxFuture;
use futures::FutureExt;
use libp2p_tcp::tokio::TcpStream;
use tokio::io::DuplexStream;
//use tokio::net::TcpStream;
use tracing::{info, Level, trace};
use tracing_subscriber::{EnvFilter, fmt, prelude::*};
use tracing_subscriber::util::SubscriberInitExt;
use lib_noise_peer::errors::NoiseError;
use lib_noise_peer::noisepeer::{AuthenticatedNoisePeer, Config, NoisePeer, TCPConfig};

struct InMemoryStreamConfig;

impl Config for InMemoryStreamConfig {
    type IO = DuplexStream;
    type FutureIO = TcpStream;
}

fn create_noise_peer(stream: DuplexStream) -> Result<NoisePeer<InMemoryStreamConfig>, NoiseError> {
    let id_keys = libp2p_identity::Keypair::generate_ed25519();
    let init_data: lib_noise_peer::noisepeer::NoiseInitData<InMemoryStreamConfig> = (stream, id_keys, "Noise_XX_25519_ChaChaPoly_SHA256".to_owned());
    let mut noise_peer: NoisePeer<InMemoryStreamConfig> = init_data.try_into()?;
    Ok(noise_peer)
}


#[tokio::test]
async fn test_e2e_noise_handshake() {
    let (mut client, mut server) = tokio::io::duplex(2048);
    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(EnvFilter::from_default_env().add_directive(Level::TRACE.into()))
        .init();


    let (mut client, mut server) = tokio::io::duplex(2048);

    let connection: BoxFuture<Result<(), NoiseError>> = async {
        let mut initiator = create_noise_peer(client)?;
        let mut respoder = create_noise_peer(server)?;
        //initiator.execute_handshake(true).await?;
        let result = tokio::join!(initiator.execute_handshake(true), respoder.execute_handshake(false));
        result.0?;
        result.1?;
        trace!("===============================");
        trace!("Handshake succesfully completed");
        trace!("===============================");

        /*let mut authenticated_peer: AuthenticatedNoisePeer<TCPConfig> = noise_peer.try_into()?;
        loop {
            trace!("trying to send hello to polkadot peer");
            authenticated_peer.noise_stream.write(b"Hello").await?;
            authenticated_peer.noise_stream.flush().await?;

            let mut v = vec![0; 2014];
            authenticated_peer.noise_stream.read(&mut v).await?;
            println!("{:?}", v);
        }*/
        Ok(())
    }.boxed();
    connection.await.unwrap();
}

