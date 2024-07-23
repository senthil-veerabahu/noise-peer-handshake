//! Performs Noise handshake. The module only supports XX Noise Pattern and other patterns are not supported yet. 
//! The framework uses declarative approach to perform handshake. Each handshake contains list of token actions to execute. 
//! The token and Token actions are pre declared for each handshake type  and the handshake executes each action in the given order 

use std::mem;
use bytes::BytesMut;
use futures::future::BoxFuture;
use futures::{FutureExt, StreamExt};
use quick_protobuf::{BytesReader, MessageRead, MessageWrite, Writer};
use crate::proto::identity_signature::proto::IdentityAndSignature;
use tracing::{event, span, Level, Span, trace};

use crate::crypto::{CipherState, public_from_bytes, verify};
use snow::error::StateProblem;
use crate::noiseio::*;
use snow::types::{Cipher, Dh, Hash, Random};
use snow::Error;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;
use crate::errors::NoiseError::{MissingRemoteEphemeralKey, MissingRemoteStaticKey};

use crate::constants::{CIPHERKEYLEN, TAGLEN, MAXDHLEN, MAXHASHLEN, EXTRA_ENCRYPT_SPACE};
use crate::errors::NoiseError;
use crate::noisepeer::{Config, HandshakeMode, IORequest, TransportMode};

type RemotePublicKey = [u8; MAXDHLEN];
type LocalHash = [u8; MAXHASHLEN];
type ChainingKey = [u8; MAXHASHLEN];

///Represents Token Action. Action is just function that accepts Handshake session.  Most of the handshake token operations are synchronise and does not involve IO
type Action<T: Config> = fn(&mut HandshakeSession<T>, &[u8]) -> Result<(), NoiseError>;

///Represents IO Action required during handshake. This includes reading/writing data to underlying io and the operations are async
pub type IOAction<T: Config> = fn(&mut HandshakeSession<T>) -> BoxFuture<Result<(), NoiseError>>;

#[derive(Default, Clone)]
pub struct KeypairIdentity {
    /// The public identity key.
    pub public: Option<libp2p_identity::PublicKey>,
    /// The signature over the public DH key.
    pub signature: Option<Vec<u8>>,
}

///Reads data from underlying io and places it in hanshake session read buffer
fn read_io<T: Config>(handshake_session: &mut HandshakeSession<T>) -> BoxFuture<Result<(), NoiseError>> {
    async {
        let mut buffer = Vec::<u8>::new();
        handshake_session.underlying_io.read(&mut buffer).await?;
        //trace!("read to io {:?}", buffer);
        handshake_session.read_buffer.replace(buffer);
        Ok(())
    }.boxed()
}

///decrypts remaining data in read buffer and converts it into public key and signature
fn read_identity<T: Config>(handshake_session: &mut HandshakeSession<T>) -> BoxFuture<Result<(), NoiseError>> {
    async {
        event!(Level::INFO, "reading remote identity...");
        let mut bytes = BytesMut::new();
        bytes.resize(handshake_session.read_buffer.buffer.len(), 0);
        let decrypt_length = handshake_session.symmetric_state.decrypt_and_mix_hash(handshake_session.read_buffer.get_rest_slice(), &mut bytes)?;
        bytes.truncate(decrypt_length);
        let mut reader = BytesReader::from_bytes(&bytes[..]);
        let mut pb_result = IdentityAndSignature::from_reader(&mut reader, &bytes[..])?;

        handshake_session.remote_keypair_identity.signature = Some(pb_result.identity_sig.to_vec());
        let pk = libp2p_identity::PublicKey::try_decode_protobuf(&pb_result.identity_key)?;
        event!(Level::DEBUG, "Remote Identity Public key {:?}",pk);
        handshake_session.remote_keypair_identity.public = Some(pk);
        verify_remote_static_key(handshake_session)?;
        Ok(())
    }.boxed()
}

///verifies remote static received by matching it signature
fn verify_remote_static_key<T: Config>(handshake_session: &HandshakeSession<T>) -> Result<bool, NoiseError> {
    event!(Level::INFO, "Verifying remote identity ");
    match &handshake_session.remote_static_key {
        None => {
            return Err(NoiseError::MissingRemoteStaticKey);
        }
        Some(remote_static_key) => {
            if let Some(remote_id_public_key) = &handshake_session.remote_keypair_identity.public {
                /*if let Some(remote_static_key_sign) = handshake_session.remote_keypair_identity.signature {*/
                if (!verify(&remote_id_public_key, &public_from_bytes(&remote_static_key[..handshake_session.dh_len()])?, &handshake_session.remote_keypair_identity.signature)) {
                    event!(Level::INFO, "remote identity verification failed");
                    return Err(NoiseError::RemoteStaticKeySignatureVerificaitonFailed);
                }
                event!(Level::INFO, "remote identity verfied succcessfully");
                return Ok(true);
            } else {
                return Err(NoiseError::MissingRemoteStaticKey);
            }
        }
    }
}


///Writes local identity data(pubkey and signature) into write buffer and flushes it into underlying IO
fn write_identity<T: Config>(handshake_session: &mut HandshakeSession<T>) -> BoxFuture<Result<(), NoiseError>> {
    async {
        event!(Level::INFO, "writing local identity");
        let mut pb = IdentityAndSignature {
            identity_key: handshake_session.local_keypair_identity.public.as_ref().unwrap().encode_protobuf().into(),
            ..Default::default()
        };

        if let Some(ref sig) = handshake_session.local_keypair_identity.signature {
            pb.identity_sig = sig.clone().into()
        }
        let mut identity_message = Vec::with_capacity(pb.get_size());
        let mut writer = Writer::new(&mut identity_message);
        pb.write_message(&mut writer).expect("Encoding to succeed");

        let length = handshake_session.symmetric_state.encrypt_and_mix_hash(identity_message.as_slice(), &mut handshake_session.write_buffer.get_rest_mut_slice(identity_message.len() + EXTRA_ENCRYPT_SPACE))?;
        handshake_session.write_buffer.increment_index(length);

        write_io(handshake_session).await?;

        event!(Level::INFO, "local identity sent to peer successfully");
        Ok(())
    }.boxed()
}

///Writes local identity data(pubkey and signature) into write buffer and flushes it into underlying IO
fn write_io<T: Config>(handshake_session: &mut HandshakeSession<T>) -> BoxFuture<Result<(), NoiseError>> {
    async {

        trace!("writing to io data of length {}", handshake_session.write_buffer.get_filled_data_as_slice().len());
        trace!("write to io {:?}", handshake_session.write_buffer.get_filled_data_as_slice());
        handshake_session.underlying_io.write(handshake_session.write_buffer.get_filled_data_as_slice()).await?;
        handshake_session.underlying_io.flush().await?;
        handshake_session.write_buffer.clear();
        Ok(())
    }.boxed()
}

fn clear_read_buffer<T: Config>(handshake_session: &mut HandshakeSession<T>) -> BoxFuture<Result<(), NoiseError>> {
    async {
        handshake_session.read_buffer.clear();
        Ok(())
    }.boxed()
}

///Represents Noise Token Action. Action represents to work to be performed when encountering the token. 
/// Action is split into Optional PreAction(Usually IO), Token Action(Encryption/Decryption etc) and Optional Post IOAction
pub struct NoiseTokenAction<T: Config>(Option<IOAction<T>>, Action<T>, Option<IOAction<T>>);

///Noise Token represents the enumeration of various possible tokens in Noise protocol
enum NoiseToken<T: Config> {
    E {
        action: NoiseTokenAction<T>
    },
    EE {
        action: NoiseTokenAction<T>
    },
    S {
        action: NoiseTokenAction<T>
    },
    SS {
        action: NoiseTokenAction<T>
    },
    ES {
        action: NoiseTokenAction<T>
    },
    SE {
        action: NoiseTokenAction<T>
    },
}

impl<T: Config> NoiseToken<T> {
    ///Returns action associated with Token
    fn get_action(&self) -> &NoiseTokenAction<T> {
        match self {
            NoiseToken::E { action } => { action }
            NoiseToken::EE { action } => { action }
            NoiseToken::S { action } => { action }
            NoiseToken::SS { action } => { action }
            NoiseToken::ES { action } => { action }
            NoiseToken::SE { action } => { action }
        }
    }
}

///Buffer that maintains the current position of the read/write pointer.
struct NoiseBuffer<T> {
    buffer: Vec<T>,
    index: usize,
}


impl<T: Copy + Default> NoiseBuffer<T> {
    //Empties the buffer and set the index to 0
    pub fn clear(&mut self) {
        self.buffer.clear();
        self.index = 0;
    }

    //Replaces the buffer with given content and reset the index to 0. This is used during noise read operation from underlying io
    pub fn replace(&mut self, buffer: Vec<T>) {
        self.buffer.clear();
        self.buffer = buffer;
        self.index = 0;
    }

    //Initialized buffer
    pub fn new() -> Self {
        NoiseBuffer::<T> {
            buffer: vec![],
            index: 0,
        }
    }

    //Reads the next length bytes from buffer and returns it as slice. Index is moved to the new length position
    pub fn read_next(&mut self, length: usize) -> &[T] {
        self.ensure_additional_capacity(length);
        let result = &self.buffer[self.index..self.index + length];
        self.index = self.index + length;
        result
    }

    //writes `data` into buffer. The method expands the buffer if required and copied `data` into current buffer
    pub fn write_next(&mut self, data: &[T]) {
        self.ensure_additional_capacity(data.len());
        self.buffer[self.index..data.len()].copy_from_slice(data);
        self.index = self.index + data.len();
    }

    //ensures additional capacityin the buffer. rust copy_slice operation requires both source and target to be of same length and this method tries to achieve that.
    fn ensure_additional_capacity(&mut self, additional_capacity: usize) {
        if (self.buffer.len() < self.index + additional_capacity) {
            self.buffer.resize(self.index + additional_capacity, T::default());
        }
    }

    //Gets the next n data from buffer where n is the length of data requested. This is used during read operation.
    pub fn get_next_slice(&mut self, length: usize) -> &[T] {
        self.ensure_additional_capacity(length);
        &self.buffer[self.index..self.index + length]
    }

    //Gets rest of the data as immutable slice
    pub fn get_rest_slice(&mut self) -> &[T] {
        &self.buffer[self.index..]
    }

    //Gets rest of the data as mutable slice. It ensure that the slice returned is at least as big as length. This is used during write operation
    pub fn get_rest_mut_slice(&mut self, length: usize) -> &mut [T] {
        self.ensure_additional_capacity(length);
        &mut self.buffer[self.index..]
    }

    //Trims the buffer to index+length size

    pub fn trim_to_length_from_index(&mut self, length: usize) {
        self.buffer.truncate(self.index + length);
    }

    //increments the buffer index to index+length
    pub fn increment_index(&mut self, length: usize) {
        self.index = self.index + length;
    }

    pub fn get_filled_data_as_slice(&self)->&[T]{
        &self.buffer[..self.index ]
    }
}

/// Perform EE(local ephemeral with remote ephemeral) DH operation
fn initiator_dh_operation_ee<T: Config>(handshake_session: &mut HandshakeSession<T>,
                                        payload: &[u8]) -> Result<(), NoiseError> {
    event!(Level::INFO, "performing ee dh operation...");
    let mut this = handshake_session;
    let mut dh_out = [0u8; MAXDHLEN];
    this.local_ephemeral_key.dh(&this.remote_ephemeral_key.unwrap(), &mut dh_out);
    this.symmetric_state.mix_key(&dh_out[..this.dh_len()]);

    Ok(())
}

/// Perform ES(local ephemeral with remote static) DH operation
fn initiator_dh_operation_es<T: Config>(handshake_session: &mut HandshakeSession<T>,
                                        payload: &[u8]) -> Result<(), NoiseError> {
    event!(Level::INFO, "performing initiator es dh operation...");
    let mut this = handshake_session;
    let mut dh_out = [0u8; MAXDHLEN];
    this.local_ephemeral_key.dh(&this.remote_static_key.unwrap(), &mut dh_out);
    this.symmetric_state.mix_key(&dh_out[..this.dh_len()]);
    Ok(())
}

/// Perform ES(local static with remote ephemeral) DH operation. This is used for responder

fn responder_dh_operation_es<T: Config>(handshake_session: &mut HandshakeSession<T>,
                                        payload: &[u8],
)-> Result<(), NoiseError>  {
    event!(Level::INFO, "performing responder es dh operation...");
    let mut this = handshake_session;
    let mut dh_out = [0u8; MAXDHLEN];
    this.local_static_key.dh(&this.remote_ephemeral_key.unwrap(), &mut dh_out);
    this.symmetric_state.mix_key(&dh_out[..this.dh_len()]);
    Ok(())
}

/// Perform ES(local static with remote ephemeral) DH operation. This is used for initiator

fn initiator_dh_operation_se<T: Config>(handshake_session: &mut HandshakeSession<T>,
                                        payload: &[u8]) -> Result<(), NoiseError> {
    event!(Level::INFO, "performing se dh operation...");
    let mut this = handshake_session;
    let mut dh_out = [0u8; MAXDHLEN];
    this.local_static_key.dh(&this.remote_ephemeral_key.unwrap(), &mut dh_out);
    this.symmetric_state.mix_key(&dh_out[..this.dh_len()]);
    return Ok(());
}

/// Perform SE(local ephemeral with remote static) DH operation. This is used for responder

fn responder_dh_operation_se<T: Config>(handshake_session: &mut HandshakeSession<T>,
                                        payload: &[u8],
) -> Result<(), NoiseError> {
    event!(Level::INFO, "performing responder se dh operation...");
    let mut this = handshake_session;
    let mut dh_out = [0u8; MAXDHLEN];
    this.local_ephemeral_key.dh(&this.remote_static_key.unwrap(), &mut dh_out);
    this.symmetric_state.mix_key(&dh_out[..this.dh_len()]);
    Ok(())
}

/// writes local ephemeral key into handshake buffer

fn write_ephemeral<T: Config>(
    handshake_session: &mut HandshakeSession<T>,
    payload: &[u8],
) -> Result<(), NoiseError> {
    event!(Level::INFO, "writing local ephermral key...");
    handshake_session
        .local_ephemeral_key
        .generate(&mut *handshake_session.rng);
    let pubkey = handshake_session.local_ephemeral_key.pubkey();
    handshake_session.write_buffer.write_next(&pubkey);
    handshake_session.symmetric_state.mix_hash(&pubkey);
    encrypt_payload_and_mix_hash_initator(handshake_session, payload)?;
    Ok(())
}

fn encrypt_payload_and_mix_hash_initator<T: Config>(handshake_session: &mut HandshakeSession<T>, payload: &[u8]) -> Result<(), NoiseError> {
    if (handshake_session.initiator) {
        let length = handshake_session.symmetric_state.encrypt_and_mix_hash(payload, handshake_session.write_buffer.get_rest_mut_slice(payload.len() + EXTRA_ENCRYPT_SPACE))?;
        handshake_session.write_buffer.trim_to_length_from_index(length);
    }
    Ok(())
}


/// writes local static key into handshake buffer
fn write_static_key<T: Config>(handshake_session: &mut HandshakeSession<T>,
                               payload: &[u8],
) -> Result<(), NoiseError> {
    event!(Level::INFO, "writing local static key...");
    let pub_key = handshake_session.local_static_key.pubkey();
    let pub_key: [u8; CIPHERKEYLEN] = pub_key.try_into().unwrap();
    let write_bytes = handshake_session.write_buffer.get_rest_mut_slice(pub_key.len() + EXTRA_ENCRYPT_SPACE);
    let length = handshake_session.symmetric_state.encrypt_and_mix_hash(&pub_key, write_bytes)?;
    handshake_session.write_buffer.trim_to_length_from_index(length);
    handshake_session.write_buffer.increment_index(length);
    Ok(())
}

/// reads remote static key from handshake buffer and updates the symmetric hash

fn read_static_key<T: Config>(
    handshake_session: &mut HandshakeSession<T>,
    payload: &[u8],
) -> Result<(), NoiseError> {
    event!(Level::INFO, "reading remote static key...");
    let dh_len = handshake_session.dh_len();
    let data = if handshake_session.symmetric_state.has_key {
        let temp = handshake_session.read_buffer.read_next(dh_len + TAGLEN);
        temp
    } else {
        if handshake_session.read_buffer.buffer.len() < dh_len {
            return Err(NoiseError::InsufficientReadBufferSize);
        }
        let temp = handshake_session.read_buffer.read_next(dh_len);
        temp
    };
    if (handshake_session.remote_static_key.is_none()) {
        let mut remote_key: [u8; MAXDHLEN] = [0; MAXDHLEN];
        handshake_session.symmetric_state
            .decrypt_and_mix_hash(data, &mut remote_key[..dh_len])?;
        handshake_session.remote_static_key = Some(remote_key);
        Ok(())
    } else {
        Err(NoiseError::MissingRemoteStaticKey)
    }
}

/// reads remote ephemeral key from handshake buffer and updates the symmetric hash

pub fn read_ephemeral<T: Config>(handshake_session: &mut HandshakeSession<T>, payload: &[u8]) -> Result<(), NoiseError> {
    event!(Level::INFO, "reading remote ephemeral key...");
    let ephimeral_key_len = handshake_session.dh_len();

    let mut key: [u8; MAXDHLEN] = [0; MAXDHLEN];
    key[..ephimeral_key_len]
        .copy_from_slice(&mut handshake_session.read_buffer.get_next_slice(ephimeral_key_len));
    handshake_session.read_buffer.increment_index(ephimeral_key_len);


    handshake_session.remote_ephemeral_key = Some(key);
    if (handshake_session.remote_ephemeral_key.is_some()) {
        handshake_session.symmetric_state.mix_hash(&handshake_session.remote_ephemeral_key.unwrap()[..ephimeral_key_len]);
    } else {
        return Err(NoiseError::MissingRemoteEphemeralKey);
    }
    decrypt_payload_and_mix_hash_for_responder(handshake_session, payload)?;
    Ok(())
}

fn decrypt_payload_and_mix_hash_for_responder<T: Config>(handshake_session: &mut HandshakeSession<T>, payload: &[u8]) -> Result<(), NoiseError> {
    if (!handshake_session.initiator) {
        let length = handshake_session.symmetric_state.decrypt_and_mix_hash(payload, handshake_session.write_buffer.get_rest_mut_slice(payload.len()))?;
        handshake_session.write_buffer.trim_to_length_from_index(length);
    }
    Ok(())
}


struct MessagePattern<T: Config> {
    patterns: Vec<NoiseToken<T>>,
}


pub struct NoiseHandshakeType<T: Config> {
    patterns: Vec<NoiseToken<T>>,
}

/// Gets the XX pattern tokens and associated actions for initiator
pub fn get_initiator_xx_pattern<'a, T: Config>() -> NoiseHandshakeType<T> {
    NoiseHandshakeType {
        patterns: vec![
            NoiseToken::E {
                action: NoiseTokenAction(None, write_ephemeral, Some(write_io))
            },
            NoiseToken::E {
                action: NoiseTokenAction(Some(read_io), read_ephemeral, None)
            },
            NoiseToken::EE {
                action: NoiseTokenAction(None, initiator_dh_operation_ee, None)
            },
            NoiseToken::S {
                action: NoiseTokenAction(None, read_static_key, None)
            },
            NoiseToken::ES {
                action: NoiseTokenAction(None, initiator_dh_operation_es, Some(read_identity))
            },
            NoiseToken::S {
                action: NoiseTokenAction(None, write_static_key, None)
            },
            NoiseToken::SE {
                action: NoiseTokenAction(None, initiator_dh_operation_se, Some(write_identity))
            },
        ]
    }
}

/// Gets the XX pattern tokens and associated actions for initiator
pub fn get_responder_xx_pattern<'a, T: Config>() -> NoiseHandshakeType<T> {
    NoiseHandshakeType {
        patterns: vec![
            NoiseToken::E {
                action: NoiseTokenAction(Some(read_io), read_ephemeral, Some(clear_read_buffer))
            },
            NoiseToken::E {
                action: NoiseTokenAction(None, write_ephemeral, None)
            },
            NoiseToken::EE {
                action: NoiseTokenAction(None, initiator_dh_operation_ee, None)
            },
            NoiseToken::S {
                action: NoiseTokenAction(None, write_static_key, None)
            },
            NoiseToken::ES {
                action: NoiseTokenAction(None, responder_dh_operation_es, Some(write_identity))
            },
            NoiseToken::S {
                action: NoiseTokenAction(Some(read_io), read_static_key, None)
            },
            NoiseToken::SE {
                action: NoiseTokenAction(None, responder_dh_operation_se, Some(read_identity))
            },
        ]
    }
}


///Represents data required and data derived during noise handshake 
pub struct HandshakeSession<T: Config> {
    pub rng: Box<dyn Random>,
    pub local_static_key: Box<dyn Dh>,
    pub local_ephemeral_key: Box<dyn Dh>,
    pub remote_ephemeral_key: Option<RemotePublicKey>,
    pub remote_static_key: Option<RemotePublicKey>,
    pub initiator: bool,
    pub protocol_name: String,
    pub output_cipher_states: (CipherState, CipherState),

    local_keypair_identity: KeypairIdentity,

    remote_keypair_identity: KeypairIdentity,

    pub read_buffer: NoiseBuffer<u8>,
    pub write_buffer: NoiseBuffer<u8>,
    pub underlying_io: NoiseStream<T, T::IO, HandshakeMode>,
    symmetric_state: SymmetricState,

}

///Represents Symmetric data between lcoal and remote. 
/// Both peers(dialer and responder) are supposed to contain same data values in the struct at each point during handshake

struct SymmetricState {
    pub local_hash: LocalHash,
    pub chaining_key: ChainingKey,
    pub has_key: bool,
    pub intermediate_cipher_state: CipherState,
    pub hasher: Box<dyn Hash>,
    pub key:Vec<u8>,
}

impl SymmetricState {
    /// Initialized symmetric state. handshake_name is used to create the initial hash data. It should be same in both peers
    pub fn initialize(&mut self, handshake_name: &str) {
        event!(Level::INFO, "initializing Symmetric state with remote...");
        if handshake_name.len() <= self.hasher.hash_len() {
            copy_slice(handshake_name.as_bytes(), &mut self.local_hash);
        } else {
            self.hasher.reset();
            self.hasher.input(handshake_name.as_bytes());
            self.hasher.result(&mut self.local_hash);
        }
        copy_slice(&self.local_hash, &mut self.chaining_key);
        self.has_key = false;
    }

    ///Remixes chaining key and cipher state with given data using hkdf
    pub fn mix_key(&mut self, data: &[u8]) {
        let hash_len = self.hasher.hash_len();
        let mut hkdf_output = ([0u8; MAXHASHLEN], [0u8; MAXHASHLEN]);
        self.hasher.hkdf(
            &self.chaining_key[..hash_len],
            data,
            2,
            &mut hkdf_output.0,
            &mut hkdf_output.1,
            &mut [],
        );
        copy_slice(&hkdf_output.0, &mut self.chaining_key);
        self.intermediate_cipher_state
            .set(&hkdf_output.1[..CIPHERKEYLEN], 0);
        self.key.clear();
        self.key.extend_from_slice(&hkdf_output.1[..CIPHERKEYLEN]);
        self.has_key = true;
    }

    ///Remixes hash with given data
    pub fn mix_hash(&mut self, data: &[u8]) {
        let hash_len = self.hasher.hash_len();
        self.hasher.reset();
        self.hasher.input(&self.local_hash[..hash_len]);
        self.hasher.input(data);
        self.hasher.result(&mut self.local_hash);
    }


    ///encrypts given plaintext data and remixes hash with the encrypted data
    pub fn encrypt_and_mix_hash(
        &mut self,
        plaintext: &[u8],
        out: &mut [u8],
    ) -> Result<usize, Error> {
        let hash_len = self.hasher.hash_len();
        let output_len = if self.has_key {
            trace!("encrypt using hash {:?}", &self.local_hash[..hash_len]);
            trace!("encrypt using cipher state {:?}", &self.key);
            self.intermediate_cipher_state.encrypt_ad(
                &self.local_hash[..hash_len],
                plaintext,
                out,
            )?
        } else {
            copy_slice(plaintext, out);
            plaintext.len()
        };
        self.mix_hash(&out[..output_len]);
        Ok(output_len)
    }

    ///decrypts given data and remixes hash with the decrypted data
    pub fn decrypt_and_mix_hash(&mut self, data: &[u8], out: &mut [u8]) -> Result<usize, NoiseError> {
        let hash_len = self.hasher.hash_len();
        let payload_len = if self.has_key {
            trace!("decrypt using hash {:?}", &self.local_hash[..hash_len]);
            trace!("decrypt using cipher state {:?}", &self.key);
            match self.intermediate_cipher_state.decrypt_ad(
                &self.local_hash[..hash_len],
                data,
                out,
            ){
                Ok(size) => {size}
                Err(e) => {
                    trace!("Error occured {}",e);
                    return Err(e)?;
                }
            }
        } else {
            if out.len() < data.len() {
                return Err(NoiseError::DecryptError);
            }
            copy_slice(data, out);
            data.len()
        };
        self.mix_hash(data);
        Ok(payload_len)
    }


    ///Splits chaining key into two keys with hkdf. First key is the initiator key to encrypt data. Second key is responder key to decrypt data
    pub fn split(&mut self, child1: &mut CipherState, child2: &mut CipherState) {
        let mut hkdf_output = ([0u8; MAXHASHLEN], [0u8; MAXHASHLEN]);
        self.split_raw(&mut hkdf_output.0, &mut hkdf_output.1);
        child1.set(&hkdf_output.0[..CIPHERKEYLEN], 0);
        child2.set(&hkdf_output.1[..CIPHERKEYLEN], 0);
    }

    pub fn split_raw(&mut self, out1: &mut [u8], out2: &mut [u8]) {
        let hash_len = self.hasher.hash_len();
        self.hasher.hkdf(&self.chaining_key[..hash_len], &[0u8; 0], 2, out1, out2, &mut []);
    }
}


#[inline]
pub fn copy_slice(in_slice: &[u8], out_slice: &mut [u8]) {
    out_slice[..in_slice.len()].copy_from_slice(in_slice);
}

impl<T: Config> HandshakeSession<T> {
    /// Initializes handshake session
    pub fn new(
        local_static_key: Box<dyn Dh>,
        initiator: bool,
        prologue: Vec<u8>,
        protocol_name: String,
        hasher: Box<dyn Hash>,
        local_ephemeral_key: Box<dyn Dh>,
        rng: Box<dyn Random>,
        intermediate_cipher_state: CipherState,
        local_keypair_identity: KeypairIdentity,
        remote_keypair_identity: KeypairIdentity,
        underlying_io: NoiseStream<T, T::IO, HandshakeMode>,
        output_cipher_states: (CipherState, CipherState, ),
    ) -> Self {
        let mut result = HandshakeSession {
            rng,
            local_static_key,
            initiator,
            protocol_name,

            symmetric_state: SymmetricState {
                local_hash: [0; MAXHASHLEN],
                chaining_key: [0; MAXHASHLEN],
                key:Vec::default(),
                has_key: false,
                intermediate_cipher_state: intermediate_cipher_state,
                hasher,
            },

            output_cipher_states,
            local_ephemeral_key,

            remote_ephemeral_key: None,
            remote_static_key: None,
            read_buffer: NoiseBuffer::<u8>::new(),
            write_buffer: NoiseBuffer::<u8>::new(),
            underlying_io: underlying_io,
            local_keypair_identity,
            remote_keypair_identity,
        };

        result.symmetric_state.initialize(result.protocol_name.as_str());
        result.symmetric_state.mix_hash(prologue.as_ref());

        result
    }


    /// Completes the handshake and returns the two derived cipher keys and the underlying io
    pub fn complete_handshake_and_get_keys(mut self) -> Result<((CipherState, CipherState), NoiseStream<T, T::IO, HandshakeMode>), NoiseError> {
        self.symmetric_state.split(&mut self.output_cipher_states.0, &mut self.output_cipher_states.1);
        Ok((self.output_cipher_states, self.underlying_io, ))
    }


    ///Executes the handshake for given NoiseHandshakeType
    pub async fn execute(&mut self, handshake_type: NoiseHandshakeType<T>) -> Result<(), NoiseError> {
        for pattern in handshake_type.patterns {
            let action = pattern.get_action();
            match action.0 {
                None => {}
                Some(action) => {
                    action(self).await?;
                }
            };

            let token_action = action.1;
            token_action(self, &[])?;

            match action.2 {
                None => {}
                Some(action) => {
                    action(self).await?;
                }
            };
        }
        Ok(())
    }

    pub fn dh_len(&self) -> usize {
        self.local_static_key.pub_len()
    }
}

#[test]
pub fn test_copy_slice() {
    let a = [1, 2, 3, 4, 5];
    let mut b = [0; 6];
    copy_slice(&a, &mut b);
    assert_eq!([1, 2, 3, 4, 5, 0], b);
}