

use std::marker::PhantomData;

use multistream_select::{dialer_select_proto, Version};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;
use tracing::{Instrument, trace_span};

use crate::builder::build_handshake_session;
use crate::crypto::{AuthenticKeypair, CipherState, X25519Spec};
use crate::errors::NoiseError;
use crate::handshake::{get_initiator_xx_pattern, get_responder_xx_pattern, HandshakeSession};
use crate::noiseio::NoiseStream;

pub struct NoisePeer<T: Config> {
    handshake: HandshakeSession<T>,
}

impl<T: Config> NoisePeer<T> {
    fn initialize() {}
}

pub trait Config: Send {
    type IO: AsyncRead + AsyncWrite + Send + Sync + Unpin + 'static;

    type FutureIO: futures::io::AsyncRead + futures::io::AsyncWrite + Send + Sync + Unpin;
}

pub struct TCPConfig;

impl Config for TCPConfig {
    type IO = TcpStream;
    type FutureIO = libp2p_tcp::tokio::TcpStream;
}

pub struct AuthenticatedNoisePeer<T: Config> {
    pub noise_stream: NoiseStream<T, T::IO, TransportMode>,
}


impl<T: Config> NoisePeer<T> {
    pub async fn negotiate(io: &mut T::FutureIO) -> Result<(), NoiseError> {
        let noise_name: std::iter::Once<&'static str> = std::iter::once("/noise");
        dialer_select_proto(io, noise_name, Version::V1).await?;
        Ok(())
    }
    pub async fn execute_handshake(&mut self, initiator: bool) -> Result<(), NoiseError> {
        let span = if initiator {
            trace_span!("initiator::")
        } else {
            trace_span!("responder::")
        };

        async move {
            if initiator {
                self.handshake.execute(get_initiator_xx_pattern()).await?;
            } else {
                self.handshake.execute(get_responder_xx_pattern()).await?;
            }

            Ok::<(), NoiseError>(())
        }.instrument(span).await?;
        Ok(())
    }

    pub fn finish_handshake(self) -> Result<AuthenticatedNoisePeer<T>, NoiseError> {
        //let  io = self.handshake.underlying_io;
        let initiator = self.handshake.initiator;
        let mut result = self.handshake.complete_handshake_and_get_keys()?;
        let keys = result.0;
        let io = result.1;
        Ok(AuthenticatedNoisePeer {
            noise_stream: NoiseStream(io.0, TransportMode {
                initiator_cipher_state: keys.0,
                responder_cipher_state: keys.1,
                initiator,
            }, PhantomData::<T>)
        })


        /*let stream1 = NoiseStream(*io, TransportMode {
            responder_cipher_state: keys.1,
            initiator_cipher_state: keys.0
        });
        let stream: Box<dyn IORequest> = Box::new(stream1);
        AuthenticatedNoisePeer{
            noise_stream: stream
        }*/
    }
}

impl<T: Config> TryInto<AuthenticatedNoisePeer<T>> for NoisePeer<T> {
    type Error = NoiseError;

    fn try_into(self) -> Result<AuthenticatedNoisePeer<T>, Self::Error> {
        Ok(self.finish_handshake()?)
    }
}



pub trait IORequest {
    async fn read<'a>(&'a mut self, bytes: &'a mut Vec<u8>) -> Result<(), NoiseError>;
    async fn write<'a>(&'a mut self, bytes: &'a [u8]) -> Result<(), NoiseError>;

    async fn flush<'a>(&'a mut self) -> Result<(), NoiseError>;
}

impl <T:Config> IORequest for AuthenticatedNoisePeer<T>{
    async fn read<'a>(&'a mut self, bytes: &'a mut Vec<u8>) -> Result<(), NoiseError> {
        self.noise_stream.read(bytes).await?;
        Ok(())
    }

    async fn write<'a>(&'a mut self, bytes: &'a [u8]) -> Result<(), NoiseError> {
        self.noise_stream.write(bytes).await?;
        Ok(())
    }

    async fn flush<'a>(&'a mut self) -> Result<(), NoiseError> {
        self.noise_stream.flush().await?;
        Ok(())
    }
}

///Represents handshake  mode of noise peer
pub struct HandshakeMode;

///Represents transport mode mode of noise peer
pub struct TransportMode {
    pub initiator_cipher_state: CipherState,
    pub responder_cipher_state: CipherState,
    pub initiator: bool,
}

pub type NoiseInitData<'a, T> = (<T as Config>::IO, libp2p_identity::Keypair, String, bool);

/// Converts NoiseInitData into NoisePeer in Handshake mode
impl<'a, T: Config> TryFrom<NoiseInitData<'a, T>> for NoisePeer<T> {
    type Error = NoiseError;

    fn try_from(value: NoiseInitData<'a, T>) -> Result<Self, Self::Error> {
        let dh_keys = crate::crypto::Keypair::<X25519Spec>::new();
        let auth_keypair: AuthenticKeypair<X25519Spec> = dh_keys.into_authentic(&value.1).unwrap();
        let noise_stream = NoiseStream(value.0, HandshakeMode, PhantomData::<T>);
        //let secret_key  = value.1.keypair.secret().clone();
        //let auth_keypair = value.1;
        let result = build_handshake_session(
            Vec::default(),
            auth_keypair.keypair.secret(),
            auth_keypair.identity.clone(),
            noise_stream,
            value.2,
            value.3,
        )?;
        Ok(NoisePeer {
            handshake: result,
        })
    }
}