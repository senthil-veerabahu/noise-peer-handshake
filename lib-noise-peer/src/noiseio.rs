//! Performs Async Noise IO Operations on the underlying IO Stream
use std::future::Future;
use std::io::{Error, Read};
use std::marker::PhantomData;
use std::pin::Pin;
use std::task::{Context, Poll};

use futures::future::BoxFuture;
use futures::FutureExt;
use libp2p_identity::{DecodingError, SigningError};
use multistream_select::NegotiationError;
use pin_project::pin_project;
use snow::{HandshakeState, TransportState};
use tokio::fs::File;
use tokio::io;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, ReadBuf};
use tokio::time::sleep;
use tracing::{Level, trace};
use crate::constants::EXTRA_ENCRYPT_SPACE;
use crate::errors::NoiseError;
use crate::noiseio::NoiseError::{*};
use crate::noisepeer::{Config, HandshakeMode, IORequest, TCPConfig, TransportMode};


// /NoiseStream encapsulates the underlying IO stream for async read/write operation
/// T is the Config object used. I is the underlying IO type and S is the Noise Stream Mode(It can be either Handshake mode or Transport mode
#[pin_project]
pub struct NoiseStream<T: Config, I, S>(#[pin]pub I, pub S, pub PhantomData<T>);


/// Implements IORequest for noise stream for Handshake mode.
impl<T: Config, I> IORequest for NoiseStream<T, I, HandshakeMode> where I: AsyncRead + AsyncWrite + Unpin {
    /// Reads data from IO into `bytes`
    async fn read<'a>(&'a mut self, bytes: &'a mut Vec<u8>) -> Result<(), NoiseError> {
        let mut length_bytes = vec![0; 2 as usize];
        let read_buf = ReadBuf::new(&mut length_bytes);
        NoiseLengthRead(&mut self.0, read_buf, PhantomData::<T>).await?;

        let length = u16::from_be_bytes(length_bytes.try_into().unwrap());
        bytes.resize(length as usize, 0);
        NoiseFrameRead(&mut self.0, length as usize, ReadBuf::new(bytes), PhantomData::<T>).await?;
        Ok(())
    }

    /// Writes data `bytes` into IO into 
    async fn write<'a>(&'a mut self, bytes: &'a [u8]) -> Result<(), NoiseError> {
        let x = &mut self.0;
        NoiseLengthWrite(x, bytes.len() as u16).await?;
        //x.flush().await?;
        NoiseFrameWrite(x, bytes).await?;
        Ok(())
    }

    /// flushes IO Stream
    async fn flush<'a>(&'a mut self) -> Result<(), NoiseError> {
        self.0.flush().await?;
        Ok(())
    }
}

/// Implements IORequest for noise stream for transport  mode. In transport mode, the data needs to encrypted and decrypted while sending and receiving on the wire
impl<T: Config, I> IORequest for NoiseStream<T, I, TransportMode> where I: AsyncWrite + Unpin + AsyncRead {
    ///Reads underlying IO data and decrypts it into `bytes` 
    async fn read<'a>(&'a mut self, bytes: &'a mut Vec<u8>) -> Result<(), NoiseError> {
        let mut length_bytes = vec![0; 2 as usize];
        let read_buf = ReadBuf::new(&mut length_bytes);
        crate::noiseio::NoiseLengthRead(&mut self.0, read_buf, PhantomData::<T>).await?;
        let length = u16::from_be_bytes(length_bytes.try_into().unwrap());
        bytes.resize(length as usize, 0);
        let mut encrypted_data = vec![0; length as usize];
        encrypted_data.resize(length as usize, 0);
        crate::noiseio::NoiseFrameRead(&mut self.0, length as usize, ReadBuf::new(&mut encrypted_data), PhantomData::<T>).await?;
        bytes.resize(length as usize, 0);

        let decrypted_data_len = if self.1.initiator {
            self.1.responder_cipher_state.decrypt(&encrypted_data, &mut bytes[..])?
        } else {
            self.1.initiator_cipher_state.decrypt(&encrypted_data, &mut bytes[..])?
        };
        bytes.truncate(decrypted_data_len);
        Ok(())
    }

    ///encrypts data and writes into underlying IO 
    async fn write<'a>(&'a mut self, bytes: &'a [u8]) -> Result<(), NoiseError> {
        let mut encrypted_buffer = vec![0; bytes.len() + EXTRA_ENCRYPT_SPACE];
        let encrypted_data_len = if self.1.initiator {
            self.1.initiator_cipher_state.encrypt(&bytes, &mut encrypted_buffer[..])?
        } else {
            self.1.responder_cipher_state.encrypt(&bytes, &mut encrypted_buffer[..])?
        };
        encrypted_buffer.truncate(encrypted_data_len);
        //let io: &'static T::IO = &mut self.0;
        NoiseLengthWrite(&mut self.0, encrypted_data_len as u16).await?;
        NoiseFrameWrite(&mut self.0, &encrypted_buffer[..]).await?;
        Ok(())
    }

    /// flushes underlying io
    async fn flush<'a>(&'a mut self) -> Result<(), NoiseError> {
        self.0.flush().await?;
        Ok(())
    }
}


///struct to represent reading of length of data from io(i.e first two bytes of noise data)
#[pin_project]
struct NoiseLengthRead<'a, T, I>(#[pin]&'a mut I, ReadBuf<'a>, PhantomData<T>);

///struct to represent reading of frame data from io
#[pin_project]
struct NoiseFrameRead<'a, T, I>(#[pin]&'a mut I, usize, ReadBuf<'a>, PhantomData<T>);


///struct to represent writing of frame data into io
#[pin_project]
struct NoiseFrameWrite<'a, I>(#[pin] &'a mut I, &'a [u8]);

///struct to represent writing of frame length data into io(i.e first two bytes of noise data)
#[pin_project]
struct NoiseLengthWrite<'a, I>(#[pin]  &'a mut I, u16) /*where T: Config<IO=I>*/;


///Implements future for NoiseFrameWrite
impl<'a, I> Future for NoiseFrameWrite<'a, I> where I: AsyncWrite + Unpin {
    type Output = Result<(), Error>;


    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        tracing::debug!("try writing noiseframe data... ");
        //(&self).write_payload_length(cx);
        let this = self.project();
        let async_writer = this.0;


        let result = (async_writer).poll_write(cx, this.1);
        loop {
            match result {
                Poll::Ready(Ok(written_size)) => {
                    tracing::debug!("succesfully writter noise frame  data of length {}", written_size);
                    if (written_size == this.1.len()) {
                        return Poll::Ready(Ok(()));
                    } else {
                        //cx.waker().wake_by_ref();
                        return Poll::Pending;
                    }
                }
                Poll::Ready(Err(e)) => {
                    tracing::error!("Error while noise frame writing data {}",e );
                    return Poll::Ready(Err(e));
                }
                Poll::Pending => {
                    tracing::trace!("waiting to read length bytes...");
                    //cx.waker().wake_by_ref();
                    return Poll::Pending;
                }
            }
        }
    }
}


///Implements future for NoiseLengthWrite
impl<'a, I> Future for NoiseLengthWrite<'a, I> where I: AsyncWrite + Unpin {
    type Output = Result<(), Error>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        tracing::debug!("try writing noise frame data length... ");
        let this = self.project();
        let async_writer = this.0;
        let length_bytes = (*this.1).to_be_bytes();
        let result = (async_writer).poll_write(cx, &length_bytes);
        loop {
            match result {
                Poll::Ready(Ok(written_size)) => {
                    tracing::debug!("successfully written noise frame metadata(length {})", written_size);

                    if (written_size >= length_bytes.len()) {
                        return Poll::Ready(Ok(()));
                    } else {
                        cx.waker().wake_by_ref();
                        return Poll::Pending;
                    }
                }
                Poll::Ready(Err(e)) => {
                    tracing::error!("Error while writing noise frame metadata data {}",e );

                    return Poll::Ready(Err(e));
                }
                Poll::Pending => {
                    tracing::trace!("waiting to write length bytes...");
                    return Poll::Pending;
                }
            }
        }
    }
}


///Implements future for NoiseLengthRead
impl<'a, T, I> Future for NoiseLengthRead<'a, T, I> where I: AsyncRead + Unpin {
    type Output = Result<(), Error>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        tracing::info!("reading  noise frame  data length...");

        let this = self.project();
        let read_buf = this.1;
        let result = (this).0.poll_read(cx, read_buf);

        loop {
            match result {
                Poll::Ready(Ok(_)) => {
                    tracing::info!("read bytes of length {}", read_buf.filled().len());
                    if (read_buf.remaining() > 0) {
                        //cx.waker().wake_by_ref();
                        return Poll::Pending;
                    } else {
                        //read_buf.truncate(length);
                        return Poll::Ready(Ok(()));
                    }
                }
                Poll::Ready(Err(e)) => {
                    tracing::error!("Error while reading noise frame data length {}",e );
                    return Poll::Ready(Err(e));
                }
                Poll::Pending => {
                    tracing::trace!("waiting to read  noise frame data length...");
                    return Poll::Pending;
                }
            }
        }
    }
}


///Implements future for NoiseFrameRead

impl<'a, T, I> Future for NoiseFrameRead<'a, T, I> where I: AsyncRead + Unpin {
    type Output = Result<(), Error>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        tracing::info!("reading  noise frame  data ...");
        let this = self.project();
        let read_buf = this.2;
        let result = this.0.poll_read(cx, read_buf);
        loop {
            match result {
                Poll::Ready(Ok(read_bytes)) => {
                    tracing::info!("read bytes of length {}", read_buf.filled().len());
                    if (read_buf.remaining() > 0) {
                        //cx.waker().wake_by_ref();
                        return Poll::Pending;
                    } else {
                        //read_buf.truncate(length);
                        return Poll::Ready(Ok(()));
                    }
                }
                Poll::Ready(Err(e)) => {
                    tracing::error!("Error while reading noise frame data  {}",e );

                    return Poll::Ready(Err(e));
                }
                Poll::Pending => {
                    tracing::trace!("waiting to read  noise frame data ...");
                    return Poll::Pending;
                }
            }
        }
    }
}

/*fn setup_trace(){
    use tracing_subscriber::{EnvFilter, fmt, prelude::*};
    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(EnvFilter::from_default_env().add_directive(Level::DEBUG.into()))
        .init();
}*/

#[tokio::test]
async fn test_noise_frame_reader() {
    //setup_trace();
    use tokio::io::{self, AsyncReadExt};
    let (mut sender, mut receiver) = tokio::io::duplex(2048);
    let message = b"hello";

    sender.write(&u16::to_be_bytes(message.len() as u16)).await;
    sender.write(message).await;
    sender.flush().await;
    let mut length_bytes = vec![0 as u8; 2 as usize];
    let mut body_bytes = vec![0 as u8; message.len() ];
    NoiseLengthRead(&mut receiver, ReadBuf::new(&mut length_bytes), PhantomData::<TCPConfig>).await;
    assert_eq!(message.len() as u16, u16::from_be_bytes(length_bytes.try_into().unwrap()));
    NoiseFrameRead(&mut receiver, message.len() , ReadBuf::new(&mut body_bytes), PhantomData::<TCPConfig>).await;
    body_bytes.truncate(body_bytes.len());
    assert_eq!(String::from_utf8(message.to_vec()), String::from_utf8(body_bytes));
}

#[tokio::test]
async fn test_noise_frame_reader_delayed_data_arrival_test() {

    use tokio::io::{self, AsyncReadExt};
    let (mut sender, mut receiver) = tokio::io::duplex(2048);

    //Write data
    let message = b"hello";
    sender.write(&u16::to_be_bytes(message.len() as u16)).await;
    sender.write(message).await;
    sender.flush().await;
    let mut length_bytes = vec![0 as u8; 2 as usize];
    let mut body_bytes = vec![0 as u8; message.len() + 5];


    //Read length
    NoiseLengthRead(&mut receiver, ReadBuf::new(&mut length_bytes), PhantomData::<TCPConfig>).await;
    assert_eq!(message.len() as u16, u16::from_be_bytes(length_bytes.try_into().unwrap()));


    //Send more data after 2 seconds
    let f = tokio::spawn(async move{
        sleep(tokio::time::Duration::from_millis(2000)).await;
        sender.write(b"world").await;
    });
    let expected_data = b"helloworld";
    let frame_read = NoiseFrameRead(&mut receiver, message.len() , ReadBuf::new(&mut body_bytes), PhantomData::<TCPConfig>);

    //wait for data to arrive using join
    tokio::join!(f,frame_read );

    body_bytes.truncate(body_bytes.len());
    assert_eq!(String::from_utf8(expected_data.to_vec()), String::from_utf8(body_bytes));
}

#[tokio::test]
async fn test_noise_frame_writer() {
    use tokio::io::{self, AsyncReadExt};
    let (mut sender, mut receiver) = tokio::io::duplex(2048);
    let message = b"hello";


    let mut length_bytes = vec![0 as u8; 2 as usize];
    let mut body_bytes = vec![0 as u8; message.len()];
    NoiseLengthWrite(&mut sender, message.len() as u16).await;
    NoiseFrameWrite(&mut sender, message).await;

    receiver.read(&mut length_bytes[..]).await;
    receiver.read(&mut body_bytes[..]).await;

    assert_eq!(message.len() as u16, u16::from_be_bytes(length_bytes.try_into().unwrap()));
    assert_eq!(String::from_utf8(message.to_vec()), String::from_utf8(body_bytes));
}

