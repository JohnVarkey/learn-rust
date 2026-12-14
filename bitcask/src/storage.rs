//! The storage abstraction: Rust's version of a C# `interface`.
//!
//! ```csharp
//! public interface IStorage {
//!     void Init();
//!     void Put(string key, string value);
//!     string? Get(string key);
//!     bool Delete(string key);
//! }
//! ```
//!
//! In Rust that is a `trait`. Differences worth knowing:
//!  * A trait can have **default method bodies** (see `init` below).
//!  * You can implement a trait for types you did not write, even `Box<T>` (see the bottom of this file).
//!  * There are two ways to use a trait for dependency injection:
//!      - **Generics** (`Bitcask<S: Storage>`): the compiler generates a separate
//!        copy of the code for each concrete type ("static dispatch"). No runtime cost.
//!      - **Trait objects** (`Box<dyn Storage>`): a pointer plus a vtable, picked
//!        at runtime ("dynamic dispatch"). This is closest to how C# interfaces work.
//!
//! `Bitcask` supports both. `main.rs` uses `Box<dyn Storage>` because the
//! backend is chosen from a command-line argument at runtime.

mod file_storage;
mod memory_storage;

// Re-export so users write `storage::FileStorage` instead of `storage::file_storage::FileStorage`.
pub use file_storage::FileStorage;
pub use memory_storage::InMemoryStorage;

use crate::error::Result;

/// A key-value backend that `Bitcask` can store data in.
///
/// To add a new backend (Redis, S3, SQLite, ...), write a struct and
/// `impl Storage for YourStruct`. Nothing else needs to change.
pub trait Storage {
    /// Called once when the engine starts. Backends that need to load existing
    /// state (like `FileStorage` rebuilding its index) override this.
    /// The default implementation does nothing, so `InMemoryStorage` doesn't have to.
    fn init(&mut self) -> Result<()> {
        Ok(())
    }

    /// Insert or overwrite `key`.
    ///
    /// Takes `String` by value, not `&str`, because the storage has to *own*
    /// the data it keeps. The caller hands ownership over. If the caller still
    /// needs its copy, it can `.clone()`, and that cost is visible in the code.
    fn put(&mut self, key: String, value: String) -> Result<()>;

    /// Look up `key`.
    ///
    /// Notice the return type: `Result<Option<String>>`. These are two separate questions:
    ///  * `Err(..)`       -> the lookup itself *failed* (disk error, corruption)
    ///  * `Ok(None)`      -> the lookup worked, the key just isn't there
    ///  * `Ok(Some(v))`   -> found it
    ///
    /// A missing key is a normal outcome, not an error. In C# you would return
    /// `null`, and the type system could not tell "null" apart from "broken".
    ///
    /// `&mut self` because reading a file moves the file cursor, which is a mutation.
    fn get(&mut self, key: &str) -> Result<Option<String>>;

    /// Remove `key`. Returns `Ok(true)` if it existed, `Ok(false)` if it didn't.
    fn delete(&mut self, key: &str) -> Result<bool>;
}

/// Make `Box<dyn Storage>` (or any `Box<S>`) itself a `Storage` by forwarding
/// every call to the boxed value. This lets `Bitcask<Box<dyn Storage>>` work, so
/// the same engine code handles both static and dynamic dispatch.
///
/// `?Sized` is needed because `dyn Storage` has no size known at compile time.
/// By default generic parameters must be `Sized`; `?Sized` lifts that requirement.
impl<S: Storage + ?Sized> Storage for Box<S> {
    fn init(&mut self) -> Result<()> {
        (**self).init()
    }
    fn put(&mut self, key: String, value: String) -> Result<()> {
        (**self).put(key, value)
    }
    fn get(&mut self, key: &str) -> Result<Option<String>> {
        (**self).get(key)
    }
    fn delete(&mut self, key: &str) -> Result<bool> {
        (**self).delete(key)
    }
}
