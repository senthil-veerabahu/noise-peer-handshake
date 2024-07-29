//! Defines constants used during handshaking

#[allow(unused)]

///Max DH Key  Length 
pub const MAXDHLEN: usize = 56;

///Max Hash length used
pub const MAXHASHLEN: usize = 64;

///Max Cipher Key length used
pub const CIPHERKEYLEN: usize = 32;

pub const TAGLEN: usize = 16;

/// Max. size of a noise message.


/// Max Extra space required to store encrypted data 
pub const EXTRA_ENCRYPT_SPACE: usize = 1024;

