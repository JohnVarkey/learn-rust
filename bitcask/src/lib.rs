//! A tiny Bitcask-style key-value store.
//!
//! The crate is split into a **library** (`lib.rs`, this file) and a **binary**
//! (`main.rs`). `main.rs` uses this library exactly as an outside user would
//! (`use bitcask::...`), so the public API has to be good enough on its own.
//!
//! Module map:
//! ```text
//! error.rs                    BitcaskError, DecodeError, Result<T>
//! engine.rs                   Bitcask<S>       (the public API, takes any Storage)
//! storage.rs                  trait Storage    (the "interface")
//! storage/memory_storage.rs   InMemoryStorage  (impl Storage)
//! storage/file_storage.rs     FileStorage      (impl Storage)
//! storage/file_storage/record.rs  on-disk format   (private to FileStorage)
//! ```

pub mod engine;
pub mod error;
pub mod storage;

// Re-exports so users can write `bitcask::Bitcask` instead of `bitcask::engine::Bitcask`.
pub use engine::Bitcask;
pub use error::{BitcaskError, Result};
pub use storage::{FileStorage, InMemoryStorage, Storage};
