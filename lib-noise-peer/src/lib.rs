//! The crate contains library for handshaking with Noise Peer using XX pattern
mod crypto;
mod handshake;
pub mod noiseio;
mod constants;
pub mod noisepeer;

mod proto;
pub mod builder;

pub mod errors;
mod buffer;


