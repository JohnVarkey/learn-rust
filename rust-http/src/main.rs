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

mod request;
mod response;
mod server_arguments;
mod status_code;

use crate::server_arguments::ServerArguments;
use crate::status_code::StatusCode;
use crate::{request::Request, response::Response};
use std::io::Write;
use std::{
    error::Error,
    io::{self, BufRead, BufReader},
    net::{TcpListener, TcpStream},
    process::ExitCode,
};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Error: {err}");
            ExitCode::FAILURE
        }
    }
}

/// Parses the arguments, binds the listener, and serves connections one at a time.
fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let server_args = ServerArguments::from_args(&args)?;
    let address = server_args.address();

    let listener =
        TcpListener::bind(address).map_err(|err| format!("failed to bind {address}: {err}"))?;
    println!("Server is listening in at {address}");

    for conn_stream in listener.incoming() {
        println!("Connection Request received");
        let mut conn_stream = match conn_stream {
            Ok(stream) => stream,
            Err(err) => {
                eprintln!("Error in Establishing Connection:\n \t {}", err.to_string());
                continue;
            }
        };
        println!("Connection Established");
        let response = match handle_connection(&mut conn_stream) {
            Ok(response) => response,
            Err(err) => Response::new(StatusCode::INTERNAL_SERVER_ERROR).with_body(err.to_string()),
        };

        // TODO 6: write the response (`stream` will need to be `mut`). Header lines end
        //         in \r\n, and a blank line separates the headers from the body:
        //         HTTP/1.1 200 OK\r\nContent-Length: 13\r\n\r\nHello, Rust!\n
        println!("response {:?}", response.to_string());
        if let Err(err) = conn_stream.write_all(&response.to_bytes()) {
            eprintln!("failed to send response: {err}");
        }
    }

    Ok(())
}

fn handle_connection(stream: &mut TcpStream) -> Result<Response, Box<dyn Error>> {
    let br = BufReader::new(&mut *stream);

    // A blank line marks the end of the headers.
    let lines = br
        .lines()
        .take_while(|line| !matches!(line, Ok(l) if l.is_empty()))
        .collect::<io::Result<Vec<String>>>()?;

    let request = Request::parse(&lines)?;
    println!("{} {}", request.method(), request.route());

    Ok(Response::new(StatusCode::OK).with_body("Hello, Rust"))
}
