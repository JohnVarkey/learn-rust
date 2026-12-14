use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{BufReader, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use super::Storage;

// Child module of file_storage: only FileStorage can see `Record`.
// The file lives at storage/file_storage/record.rs.
mod record;
use record::Record;
use crate::error::{BitcaskError, Result};

/// An append-only log file plus an in-memory index of `key -> byte offset`.
///
/// * Writes always append a new record to the end of the file. Nothing is overwritten.
/// * The index points at the *latest* record for each key.
/// * Deletes append a tombstone and remove the key from the index.
#[derive(Debug)]
pub struct FileStorage {
    path: PathBuf,
    file: File,
    index: HashMap<String, u64>,
}

impl FileStorage {
    /// Open (or create) the data file.
    ///
    /// `impl AsRef<Path>` means "anything that can be viewed as a path":
    /// `&str`, `String`, `&Path`, `PathBuf`, ... Callers don't need to convert first.
    ///
    /// This is a plain associated function that returns `Result<Self>`, not a
    /// constructor that throws. Rust has no constructors; `new`/`open` are just
    /// naming conventions.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();

        let file = OpenOptions::new()
            .read(true)
            .append(true) // every write goes to the end, whatever the cursor position
            .create(true)
            .open(&path)
            // Here we don't let `?` use the generic `From<io::Error>`. We use
            // `map_err` to wrap the error ourselves, so the message includes the file path.
            .map_err(|source| BitcaskError::Open { path: path.clone(), source })?;

        Ok(Self { path, file, index: HashMap::new() })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Append a record and return the offset it was written at.
    fn append(&mut self, record: &Record) -> Result<u64> {
        let bytes = record.encode()?;
        let offset = self.file.seek(SeekFrom::End(0))?;
        self.file.write_all(&bytes)?;
        // For real durability you'd call `self.file.sync_data()?` here (fsync).
        // It is much slower, so real databases make it configurable.
        Ok(offset)
    }

    /// Read the record stored at `offset`.
    fn read_at(&mut self, offset: u64) -> Result<Record> {
        self.file.seek(SeekFrom::Start(offset))?;

        // `BufReader` batches the many small `read_exact` calls into a few syscalls.
        // `&self.file` works because `&File` itself implements `Read`.
        let mut reader = BufReader::new(&self.file);

        // `DecodeError` doesn't know *where* in the file it happened, so we wrap it
        // with that context here.
        Record::decode(&mut reader).map_err(|source| BitcaskError::Corrupted { offset, source })
    }
}

impl Storage for FileStorage {
    fn init(&mut self) -> Result<()> {
        // TODO: rebuild `self.index` from the file:
        //   seek to 0, then loop { offset = current position; Record::decode(..) }
        //   Live      -> index.insert(key, offset)
        //   Tombstone -> index.remove(key)
        //   stop cleanly on UnexpectedEof at a record boundary.
        // Until this is done, data written in an earlier run is in the file
        // but can't be looked up.
        Ok(())
    }

    fn put(&mut self, key: String, value: String) -> Result<()> {
        let record = Record::Live { key, value };
        let offset = self.append(&record)?;

        // `record` owns the key, so we move it out instead of cloning.
        // Destructuring with `let ... else` handles the "can't happen" branch.
        let Record::Live { key, .. } = record else { unreachable!() };
        self.index.insert(key, offset);
        Ok(())
    }

    fn get(&mut self, key: &str) -> Result<Option<String>> {
        // `let ... else`: bind the value if the pattern matches, otherwise return early.
        // `&offset` in the pattern copies the u64 out of the `&u64` that `get` returns.
        let Some(&offset) = self.index.get(key) else {
            return Ok(None);
        };

        match self.read_at(offset)? {
            Record::Live { value, .. } => Ok(Some(value)),
            // The index never points at tombstones, so this shouldn't happen. If it
            // does, treating the key as missing is the safe answer.
            Record::Tombstone { .. } => Ok(None),
        }
    }

    fn delete(&mut self, key: &str) -> Result<bool> {
        if !self.index.contains_key(key) {
            return Ok(false);
        }
        self.append(&Record::Tombstone { key: key.to_owned() })?;
        self.index.remove(key);
        Ok(true)
    }
}
