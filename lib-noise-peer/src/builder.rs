 

use snow::error::InitStage;
use snow::resolvers::CryptoResolver;
use snow::types::Dh;
use zeroize::Zeroize;

use crate::crypto::{CipherState, Resolver, SecretKey};
use crate::handshake::{HandshakeSession, KeypairIdentity};
use crate::noiseio::{NoiseStream};
use crate::errors::{NoiseError};
use crate::noisepeer::{Config, HandshakeMode};

/// Initializes handshake session from given input
/// prologue - Initial data to use for hash. For polkadot peer, this should be set to empty vector
/// private_key - Local static private key
/// NoiseStream represents the underlying IO Stream
/// Name of the protocol to use. Noise params are derived from protocol name. for e.g protocl name could be "Noise_XX_25519_ChaChaPoly_SHA256"
pub fn build_handshake_session<'b, C, T, I>(prologue: Vec<u8>, private_key: &'b SecretKey<C>,
                                            local_keypair_identity: KeypairIdentity,
                                            io: NoiseStream<T, I, HandshakeMode>,
                                            protocol_name: String,
                                            initiator:bool,
) -> Result<HandshakeSession<T>, NoiseError>
    where C: Zeroize + AsRef<[u8]>, T: Config<IO=I>
{
    let noise_params: snow::params::NoiseParams = protocol_name.parse().expect("Invalid protocol name");
    let resolver = Box::new(Resolver);
    let rng = resolver.resolve_rng().ok_or(InitStage::GetRngImpl)?;
    let cipher =
        resolver.resolve_cipher(&noise_params.cipher).ok_or(InitStage::GetCipherImpl)?;
    let hash = resolver.resolve_hash(&noise_params.hash).ok_or(InitStage::GetHashImpl)?;
    let mut s_dh = resolver.resolve_dh(&noise_params.dh).ok_or(InitStage::GetDhImpl)?;
    let mut e_dh = resolver.resolve_dh(&noise_params.dh).ok_or(InitStage::GetDhImpl)?;
    let cipher1 =
        resolver.resolve_cipher(&noise_params.cipher).ok_or(InitStage::GetCipherImpl)?;
    let cipher2 =
        resolver.resolve_cipher(&noise_params.cipher).ok_or(InitStage::GetCipherImpl)?;
    let handshake_cipherstate = CipherState::new(cipher);
    let cipher1 =
        resolver.resolve_cipher(&noise_params.cipher).ok_or(InitStage::GetCipherImpl)?;
    let cipher2 =
        resolver.resolve_cipher(&noise_params.cipher).ok_or(InitStage::GetCipherImpl)?;
    let output_cipher_state = (CipherState::new(cipher1), CipherState::new(cipher2));
    let remote_keypair_identity = KeypairIdentity::default();
    (*s_dh).set(private_key.as_ref());
    let mut hs = HandshakeSession::new(
        s_dh,
        initiator,
        prologue,
        protocol_name.to_owned(),
        hash,
        e_dh,
        rng,
        handshake_cipherstate,
        local_keypair_identity,
        remote_keypair_identity,
        io,
        output_cipher_state,
    );
    Ok(hs)
}
