//! The on-disk record format used by `FileStorage`.
//!
//! Layout (all integers big-endian):
//! ```text
//! [ flag: 1B ][ key_len: u32 ][ key bytes ][ val_len: u32 ][ value bytes ]
//! ```
//! flag = 0x00 -> live record, 0x01 -> tombstone (the key was deleted)

use std::io::Read;

use crate::error::{BitcaskError, DecodeError};

const FLAG_LIVE: u8 = 0x00;
const FLAG_TOMBSTONE: u8 = 0x01;

/// Size in bytes of the flag field (one `u8`).
/// `size_of` is computed at compile time, so these cost nothing at runtime.
const FLAG_SIZE: usize = size_of::<u8>(); // 1
/// Size in bytes of a length field (one `u32`). Used for both key_len and val_len.
const LEN_SIZE: usize = size_of::<u32>(); // 4

/// A single entry in the log.
///
/// The old version was a struct `{ is_deleted: bool, key, value }`, which allows
/// nonsense like "deleted but with a value". An `enum` whose variants carry
/// different data rules that out. A tombstone simply *has no* value.
/// ("Make illegal states unrepresentable.")
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Record {
    Live { key: String, value: String },
    Tombstone { key: String },
}

impl Record {
    pub fn key(&self) -> &str {
        // One match arm can bind the same name from several variants.
        match self {
            Record::Live { key, .. } | Record::Tombstone { key } => key,
        }
    }

    /// Serialize to bytes. Fails if a key or value is longer than `u32::MAX`.
    pub fn encode(&self) -> Result<Vec<u8>, BitcaskError> {
        let (flag, value) = match self {
            Record::Live { value, .. } => (FLAG_LIVE, value.as_str()),
            Record::Tombstone { .. } => (FLAG_TOMBSTONE, ""),
        };

        let mut buf = Vec::with_capacity(FLAG_SIZE + LEN_SIZE + self.key().len() + LEN_SIZE + value.len());
        buf.push(flag);
        write_bytes(&mut buf, self.key().as_bytes())?;
        write_bytes(&mut buf, value.as_bytes())?;
        Ok(buf)
    }

    /// Deserialize one record from *anything that implements `Read`*: a `File`,
    /// a `TcpStream`, or an in-memory `&[u8]` slice in tests. That is the
    /// "program to an interface" idea again, using a standard library trait.
    pub fn decode<R: Read>(reader: &mut R) -> Result<Self, DecodeError> {
        // Check the flag *before* reading lengths. If the flag is garbage we
        // are probably at a bad offset and the lengths would be garbage too.
        let flag = read_u8(reader)?;
        if flag != FLAG_LIVE && flag != FLAG_TOMBSTONE {
            return Err(DecodeError::InvalidFlag(flag));
        }

        let key = read_string(reader)?;
        let value = read_string(reader)?;

        Ok(if flag == FLAG_LIVE {
            Record::Live { key, value }
        } else {
            Record::Tombstone { key }
        })
    }
}

fn write_bytes(buf: &mut Vec<u8>, bytes: &[u8]) -> Result<(), BitcaskError> {
    // `bytes.len() as u32` would *silently truncate* anything over 4 GiB.
    // `u32::try_from` returns a Result, so the overflow becomes a real error.
    let len = u32::try_from(bytes.len())
        .map_err(|_| BitcaskError::EntryTooLarge { len: bytes.len() })?;
    buf.extend_from_slice(&len.to_be_bytes());
    buf.extend_from_slice(bytes);
    Ok(())
}

fn read_u8<R: Read>(reader: &mut R) -> Result<u8, DecodeError> {
    let mut b = [0u8; FLAG_SIZE];
    reader.read_exact(&mut b)?; // io::Error -> DecodeError::Io via `From`
    Ok(b[0])
}

fn read_string<R: Read>(reader: &mut R) -> Result<String, DecodeError> {
    let mut len = [0u8; LEN_SIZE];
    reader.read_exact(&mut len)?;
    let len = u32::from_be_bytes(len) as usize; // u32 -> usize never loses data on 32/64-bit

    let mut bytes = vec![0u8; len];
    reader.read_exact(&mut bytes)?;
    Ok(String::from_utf8(bytes)?) // FromUtf8Error -> DecodeError::InvalidUtf8 via `From`
}
