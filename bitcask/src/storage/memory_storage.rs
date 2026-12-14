use std::collections::HashMap;

use super::Storage;
use crate::error::Result;

/// The simplest possible backend: a `HashMap`. Good for tests and caching.
///
/// `#[derive(Default)]` generates `InMemoryStorage::default()`, which builds an
/// empty map. `Debug` lets you print it with `{:?}`.
#[derive(Debug, Default)]
pub struct InMemoryStorage {
    map: HashMap<String, String>,
}

impl InMemoryStorage {
    pub fn new() -> Self {
        Self::default()
    }
}

// This is the `class InMemoryStorage : IStorage` part.
// In Rust the data (`struct`) and the interface implementations (`impl Trait for`)
// are kept separate. You can add trait impls to a type later, in another file.
impl Storage for InMemoryStorage {
    // `init` is not written here, so the trait's default (do nothing) is used.

    fn put(&mut self, key: String, value: String) -> Result<()> {
        self.map.insert(key, value);
        Ok(())
    }

    fn get(&mut self, key: &str) -> Result<Option<String>> {
        // `HashMap::get` returns `Option<&String>` (a borrowed reference into the map).
        // We have to return an owned `String`, so `.cloned()` copies it.
        Ok(self.map.get(key).cloned())
    }

    fn delete(&mut self, key: &str) -> Result<bool> {
        // `remove` returns `Option<String>`: `Some` if the key was there.
        Ok(self.map.remove(key).is_some())
    }
}
