//! Error types for the whole library.
//!
//! C# mindset: "throw an exception, catch it somewhere up the stack".
//! Rust mindset: errors are just *values*. A function that can fail returns
//! `Result<T, E>`, and the compiler forces the caller to deal with it
//! (handle it, or pass it up with `?`). Nothing is hidden.
//!
//! Instead of an exception class hierarchy, we use an `enum`: one variant per
//! failure kind. Callers can `match` on it like a `switch` over exception types,
//! and the compiler tells them if they forgot a case.
//!
//! NOTE: in real projects people usually derive all the boilerplate below with
//! the `thiserror` crate. It is written by hand here so you can see what is
//! actually going on underneath.

use std::fmt;
use std::io;
use std::path::PathBuf;
use std::string::FromUtf8Error;

/// A crate-wide alias so signatures stay short:
/// `Result<String>` means `std::result::Result<String, BitcaskError>`.
/// The standard library does the same thing with `std::io::Result`.
pub type Result<T> = std::result::Result<T, BitcaskError>;

/// Everything that can go wrong when using `Bitcask`.
#[derive(Debug)]
pub enum BitcaskError {
    /// The key was empty. This is a *validation* error: the caller did something wrong.
    EmptyKey,

    /// Tried to delete a key that does not exist.
    KeyNotFound(String),

    /// A key or value is too big to fit in the on-disk `u32` length field.
    EntryTooLarge { len: usize },

    /// Could not open the data file. Holds the path so the message is useful
    /// ("could not open data.db: permission denied" beats "permission denied").
    Open { path: PathBuf, source: io::Error },

    /// Any other I/O failure (disk full, file removed, ...).
    Io(io::Error),

    /// A record on disk could not be decoded: the file is probably corrupted.
    /// It wraps a lower-level `DecodeError`, so callers can find the root cause
    /// through `std::error::Error::source()`. This is like C#'s `InnerException`.
    Corrupted { offset: u64, source: DecodeError },
}

/// `Display` is the human-readable message (like `Exception.Message`).
/// `Debug` (derived above) is the developer-facing dump.
impl fmt::Display for BitcaskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BitcaskError::EmptyKey => write!(f, "key must not be empty"),
            BitcaskError::KeyNotFound(key) => write!(f, "key '{key}' not found"),
            BitcaskError::EntryTooLarge { len } => {
                write!(f, "entry of {len} bytes exceeds the maximum of {} bytes", u32::MAX)
            }
            BitcaskError::Open { path, .. } => write!(f, "could not open '{}'", path.display()),
            BitcaskError::Io(_) => write!(f, "I/O error"),
            BitcaskError::Corrupted { offset, .. } => {
                write!(f, "corrupted record at offset {offset}")
            }
        }
    }
}

/// Implementing `std::error::Error` makes our type work with the rest of the
/// ecosystem: `Box<dyn Error>`, `anyhow`, `?` in `main`, and so on.
/// `source()` returns the inner error, if there is one.
impl std::error::Error for BitcaskError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            BitcaskError::Open { source, .. } => Some(source),
            BitcaskError::Io(source) => Some(source),
            BitcaskError::Corrupted { source, .. } => Some(source),
            BitcaskError::EmptyKey
            | BitcaskError::KeyNotFound(_)
            | BitcaskError::EntryTooLarge { .. } => None,
        }
    }
}

/// `From` is what makes `?` convenient. When a function returns
/// `Result<_, BitcaskError>` and you write `file.write_all(..)?`, the
/// `io::Error` is converted into `BitcaskError` automatically through this impl.
impl From<io::Error> for BitcaskError {
    fn from(err: io::Error) -> Self {
        BitcaskError::Io(err)
    }
}

// ---------------------------------------------------------------------------

/// A low-level error: "these bytes are not a valid record".
///
/// It is a separate type because decoding is a small, self-contained job that
/// does not know about files or offsets. The caller (`FileStorage`) adds that
/// context by wrapping it in `BitcaskError::Corrupted { offset, source }`.
/// Errors get *layered* like this as they travel up through the code.
#[derive(Debug)]
pub enum DecodeError {
    /// Reading the bytes failed, for example the file ended in the middle of a record.
    Io(io::Error),
    /// The first byte was neither the "live" flag nor the "tombstone" flag.
    InvalidFlag(u8),
    /// The key or value bytes are not valid UTF-8.
    InvalidUtf8(FromUtf8Error),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::Io(_) => write!(f, "could not read record bytes"),
            DecodeError::InvalidFlag(flag) => write!(f, "invalid record flag 0x{flag:02x}"),
            DecodeError::InvalidUtf8(_) => write!(f, "record contains invalid UTF-8"),
        }
    }
}

impl std::error::Error for DecodeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            DecodeError::Io(e) => Some(e),
            DecodeError::InvalidUtf8(e) => Some(e),
            DecodeError::InvalidFlag(_) => None,
        }
    }
}

impl From<io::Error> for DecodeError {
    fn from(err: io::Error) -> Self {
        DecodeError::Io(err)
    }
}

impl From<FromUtf8Error> for DecodeError {
    fn from(err: FromUtf8Error) -> Self {
        DecodeError::InvalidUtf8(err)
    }
}
