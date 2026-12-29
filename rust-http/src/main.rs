//! A small HTTP/1.1 server built directly on `TcpListener`, to learn how HTTP works
//! underneath the frameworks.
//!
//! # Objectives
//!
//! Milestone 1: Hello server
//! - [ ] Read the address from `--addr <ip:port>`, defaulting to 127.0.0.1:8080
//! - [ ] Bind to that address and accept connections
//! - [ ] Read and print the first request line
//! - [ ] Reply with a hardcoded `200 OK` and "Hello, Rust!\n"
//! - [ ] Keep running when a single client fails or disconnects
//!
//! Milestone 2: Serve static files safely
//! - [ ] Parse the path out of `GET /some/file.html HTTP/1.1`
//! - [ ] Resolve it inside ./public and block `..` directory traversal
//! - [ ] Map the file extension to a Content-Type
//! - [ ] Return 200 with the file, or 404
//!
//! Milestone 3: Clean error and method handling
//! - [ ] 400 Bad Request for malformed request lines
//! - [ ] 405 Method Not Allowed for anything other than GET
//! - [ ] Log each request: `GET /index.html -> 200`

mod server;
mod server_arguments;

use crate::server_arguments::ServerArguments;
use std::{error::Error, process::ExitCode};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Error: {err}");
            ExitCode::FAILURE
        }
    }
}

/// Parses the arguments and starts the server.
fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let server_args = ServerArguments::from_args(&args)?;
    server::serve(server_args.address())
}
