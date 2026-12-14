//! Interactive command-line client.
//!
//! Run with:
//!   cargo run                    -> file storage at ./data.db
//!   cargo run -- file my.db      -> file storage at ./my.db
//!   cargo run -- memory          -> in-memory storage

use std::error::Error;
use std::io::{self, BufRead, Write};
use std::process::ExitCode;

use bitcask::{Bitcask, BitcaskError, FileStorage, InMemoryStorage, Storage};

/// `main` stays tiny: run the app, and turn any error into a message and an exit code.
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("fatal: {}", error_chain(err.as_ref()));
            ExitCode::FAILURE
        }
    }
}

/// Libraries use precise error types (`BitcaskError`), so callers can `match` on them.
/// Applications often don't care which error it was, only that it should be reported,
/// so `Box<dyn Error>` ("any error at all") is fine at this top level.
/// (The `anyhow` crate is the popular upgrade for this.)
///
/// `?` converts `BitcaskError` and `io::Error` into `Box<dyn Error>` automatically.
fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    // This is where dependency injection happens: pick an implementation and hand it over.
    let storage = build_storage(&args)?;
    let mut db = Bitcask::new(storage)?;

    repl(&mut db)?;
    Ok(())
}

/// Choose a backend at runtime. Each branch creates a different concrete type,
/// so to return "one of them" we box it as a trait object: `Box<dyn Storage>`.
/// (This is like returning `IStorage` from a factory method in C#.)
fn build_storage(args: &[String]) -> Result<Box<dyn Storage>, Box<dyn Error>> {
    // Matching on a slice pattern: very handy for simple argument parsing.
    let storage: Box<dyn Storage> = match args {
        [] => Box::new(FileStorage::open("data.db")?),
        [kind] if kind == "memory" => Box::new(InMemoryStorage::new()),
        [kind] if kind == "file" => Box::new(FileStorage::open("data.db")?),
        [kind, path] if kind == "file" => Box::new(FileStorage::open(path)?),
        // `.into()` turns a String into a Box<dyn Error>.
        _ => return Err(format!("usage: bitcask [memory | file [PATH]], got {args:?}").into()),
    };
    Ok(storage)
}

/// The read-eval-print loop. It's generic, so it works with *any* storage.
///
/// There are two kinds of error here:
///  * stdin/stdout broke -> can't continue, return `Err` (handled by `main`)
///  * a database operation failed -> print it and keep the loop running
fn repl<S: Storage>(db: &mut Bitcask<S>) -> io::Result<()> {
    loop {
        // `?` on io errors: a broken terminal is fatal.
        // `None` means EOF (Ctrl+D), which is a normal way to quit.
        let Some(choice) = prompt("\nOperation: 1) set  2) get  3) delete  4) quit")? else {
            return Ok(());
        };

        let outcome = match choice.as_str() {
            "1" | "set" => cmd_set(db),
            "2" | "get" => cmd_get(db),
            "3" | "delete" => cmd_delete(db),
            "4" | "quit" | "exit" => return Ok(()),
            other => {
                eprintln!("unknown operation '{other}'");
                continue;
            }
        };

        // Recoverable errors are reported here, in one place.
        if let Err(err) = outcome {
            eprintln!("error: {}", error_chain(&err));

            // You can still match on specific variants when you want special handling:
            if let CommandError::Db(BitcaskError::Corrupted { .. }) = err {
                eprintln!("hint: the data file may be damaged");
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

/// Errors a single command can produce. A small app-level enum that wraps
/// both sources, so `?` works on both `io::Error` and `BitcaskError`.
#[derive(Debug)]
enum CommandError {
    Input(io::Error),
    Db(BitcaskError),
}

impl std::fmt::Display for CommandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CommandError::Input(_) => write!(f, "could not read input"),
            CommandError::Db(e) => write!(f, "{e}"),
        }
    }
}

impl Error for CommandError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            CommandError::Input(e) => Some(e),
            // `Db` is transparent: its Display already shows the db error, so we
            // continue the chain from *its* source to avoid printing it twice.
            CommandError::Db(e) => e.source(),
        }
    }
}

impl From<io::Error> for CommandError {
    fn from(e: io::Error) -> Self {
        CommandError::Input(e)
    }
}

impl From<BitcaskError> for CommandError {
    fn from(e: BitcaskError) -> Self {
        CommandError::Db(e)
    }
}

fn cmd_set<S: Storage>(db: &mut Bitcask<S>) -> Result<(), CommandError> {
    // `unwrap_or_default()`: if stdin hits EOF mid-command, use "" and let validation reject it.
    let key = prompt("Key:")?.unwrap_or_default();
    let value = prompt("Value:")?.unwrap_or_default();
    db.set(key, value)?;
    println!("OK");
    Ok(())
}

fn cmd_get<S: Storage>(db: &mut Bitcask<S>) -> Result<(), CommandError> {
    let key = prompt("Key:")?.unwrap_or_default();
    match db.get(&key)? {
        Some(value) => println!("{value}"),
        None => println!("(not found)"),
    }
    Ok(())
}

fn cmd_delete<S: Storage>(db: &mut Bitcask<S>) -> Result<(), CommandError> {
    let key = prompt("Key:")?.unwrap_or_default();
    db.delete(&key)?;
    println!("Deleted");
    Ok(())
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Print a prompt and read one line, without the trailing newline.
/// Returns `Ok(None)` on EOF.
fn prompt(message: &str) -> io::Result<Option<String>> {
    println!("{message}");
    io::stdout().flush()?;

    let mut line = String::new();
    let bytes_read = io::stdin().lock().read_line(&mut line)?;
    if bytes_read == 0 {
        return Ok(None);
    }
    // `read_line` keeps the "\n" (or "\r\n" on Windows). The old code stored keys
    // *with* the newline, so "foo\n" and "foo" were different keys.
    Ok(Some(line.trim_end_matches(['\r', '\n']).to_owned()))
}

/// Format an error together with all its causes:
/// "corrupted record at offset 42: invalid record flag 0xff"
/// Like walking `InnerException` in C#.
fn error_chain(err: &dyn Error) -> String {
    let mut msg = err.to_string();
    let mut current = err.source();
    while let Some(cause) = current {
        msg.push_str(": ");
        msg.push_str(&cause.to_string());
        current = cause.source();
    }
    msg
}
