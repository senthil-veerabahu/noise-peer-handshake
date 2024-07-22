//! Defines constants used during handshaking

///Max DH Key  Length 
pub const MAXDHLEN: usize = 56;

///Max Hash length used
pub const MAXHASHLEN: usize = 64;

///Max Cipher Key length used
pub const CIPHERKEYLEN: usize = 32;

pub const TAGLEN: usize = 16;

///Max length of PSK Key(Preshared key). This is not used in XX pattern type
pub const PSKLEN: usize = 32;

/// Max. size of a noise message.
const MAX_NOISE_MSG_LEN: usize = 65535;

/// Max Extra space required to store encrypted data 
pub const EXTRA_ENCRYPT_SPACE: usize = 1024;

pub(crate) const MAX_FRAME_LEN: usize = MAX_NOISE_MSG_LEN - EXTRA_ENCRYPT_SPACE;