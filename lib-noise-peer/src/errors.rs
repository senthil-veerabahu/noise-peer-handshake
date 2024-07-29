//! Module contains library specific error and error conversions from third party framework error types using From trait
use std::io::Error;
use libp2p_identity::{DecodingError, SigningError};
use multistream_select::NegotiationError;


#[derive(Debug)]
pub enum NoiseError {
    CryptoInitializationError,
    IdentityDecodeError(String),
    ProtobufReadWriteError(String),
    EncryptDecryptError,
    MissingRemoteEphemeralKey,
    MissingRemoteStaticKey,
    MissingRemoteStaticSignature,
    RemoteStaticKeySignatureVerificaitonFailed,
    InsufficientReadBufferSize,
    DecryptError,
    ConnectionReset,
    IOFailure(String),
    CryptoSigningError(String),
    ProtoNegotiationError(String),
    MissingRemotePublicKeu,
    InvalidKeyLengthError,
    Unknown,
}

impl From<snow::Error> for NoiseError {
    fn from(_value: snow::Error) -> Self {

        return NoiseError::EncryptDecryptError;
    }
}


impl From<snow::error::InitStage> for NoiseError {
    fn from(#[allow(unused)] value: snow::error::InitStage) -> Self {
        return NoiseError::CryptoInitializationError;
    }
}

impl From<SigningError> for NoiseError {
    fn from(value: SigningError) -> Self {
        return NoiseError::CryptoSigningError(value.to_string());
    }
}

impl From<quick_protobuf::Error> for NoiseError {
    fn from(value: quick_protobuf::Error) -> Self {
        return NoiseError::ProtobufReadWriteError(value.to_string());
    }
}

impl From<DecodingError> for NoiseError {
    fn from(value: DecodingError) -> Self {
        return NoiseError::IdentityDecodeError(value.to_string());
    }
}

impl From<Error> for NoiseError {
    fn from(value: Error) -> Self {
        return NoiseError::IOFailure(value.to_string());
    }
}

impl From<NegotiationError> for NoiseError {
    fn from(value: NegotiationError) -> Self {
        return NoiseError::ProtoNegotiationError(value.to_string());
    }
}