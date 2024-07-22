use std::env;
use futures::future::BoxFuture;
use futures::FutureExt;
use tokio::net::TcpStream;
use lib_noise_peer::errors::NoiseError;
use lib_noise_peer::noisepeer::{AuthenticatedNoisePeer, IORequest, NoisePeer, TCPConfig};
use libp2p_tcp::tokio::TcpStream as FutureIOTcpStream;
use tracing::{error, info, Level, trace, warn};

use tracing_subscriber::{EnvFilter, fmt, prelude::*};

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(EnvFilter::from_default_env().add_directive(Level::TRACE.into()))
        .init();

    let mut args: Vec<String> = env::args().collect();
    let program_args = &args[1..];
    
    info!("host is {:?}", args);
    if let Some(host) = program_args.first() {
        info!("connecting to host  {}", host);


        let connection: BoxFuture<Result<(), NoiseError>> = async {
            let id_keys = libp2p_identity::Keypair::generate_ed25519();
            let mut stream = TcpStream::connect(host).await?;
            //let mut stream = TcpStream::connect("127.0.0.1:30333").await?;
            let mut future_io_tcpstream = FutureIOTcpStream(stream);
            NoisePeer::<TCPConfig>::negotiate(&mut future_io_tcpstream).await?;
            let init_data: lib_noise_peer::noisepeer::NoiseInitData<TCPConfig> = (future_io_tcpstream.0, id_keys, "Noise_XX_25519_ChaChaPoly_SHA256".to_owned());
            let mut noise_peer: NoisePeer<TCPConfig> = init_data.try_into()?;
            noise_peer.execute_handshake(true).await?;
            trace!("===============================");
            trace!("Handshake succesfully completed");
            trace!("===============================");

            let mut authenticated_peer: AuthenticatedNoisePeer<TCPConfig> = noise_peer.try_into()?;
            loop {
                trace!("trying to send hello to polkadot peer");
                authenticated_peer.noise_stream.write(b"Hello").await?;
                authenticated_peer.noise_stream.flush().await?;

                let mut v = vec![0; 2014];
                authenticated_peer.noise_stream.read(&mut v).await?;
                println!("{:?}", v);
            }
            Ok(())
        }.boxed();
        connection.await.unwrap();
    } else {
        error!("Provide program args histname:ip");
    }
}

