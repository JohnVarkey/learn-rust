use crate::error::{BitcaskError, Result};
use crate::storage::Storage;

/// The public database API. It doesn't know or care *how* data is stored.
///
/// This is constructor injection, as in C#:
/// ```csharp
/// public class Bitcask { public Bitcask(IStorage storage) { ... } }
/// ```
/// Here `S` is a generic type parameter, so `Bitcask<InMemoryStorage>` and
/// `Bitcask<FileStorage>` are separate types, each compiled with direct
/// (non-virtual) calls. `Bitcask<Box<dyn Storage>>` gives you runtime choice instead.
///
/// No DI container needed: you build the dependency and pass it in. That's it.
///
/// Idiom: put trait bounds on the `impl`, not on the struct definition, so
/// the bound is only required where it's actually used.
#[derive(Debug)]
pub struct Bitcask<S> {
    storage: S,
}

impl<S: Storage> Bitcask<S> {
    /// Take ownership of a storage backend and initialize it.
    /// Fails if `init` fails (for example the file can't be read).
    pub fn new(mut storage: S) -> Result<Self> {
        storage.init()?;
        Ok(Self { storage })
    }

    /// `impl Into<String>` lets callers pass `&str` *or* `String`.
    /// If they already have a `String`, it's moved in with no extra allocation.
    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>) -> Result<()> {
        let key = key.into();
        validate_key(&key)?;
        self.storage.put(key, value.into())
    }

    pub fn get(&mut self, key: &str) -> Result<Option<String>> {
        validate_key(key)?;
        self.storage.get(key)
    }

    /// Unlike `Storage::delete` (which returns a bool), the engine treats
    /// deleting a missing key as an error. This shows a *domain* error being
    /// created at the layer that decides the rules.
    pub fn delete(&mut self, key: &str) -> Result<()> {
        validate_key(key)?;
        if self.storage.delete(key)? {
            Ok(())
        } else {
            Err(BitcaskError::KeyNotFound(key.to_owned()))
        }
    }

    /// Give the storage back, consuming the engine (`self` by value).
    /// After this call the `Bitcask` can't be used: the compiler enforces it.
    pub fn into_inner(self) -> S {
        self.storage
    }
}

fn validate_key(key: &str) -> Result<()> {
    if key.is_empty() {
        return Err(BitcaskError::EmptyKey);
    }
    Ok(())
}
