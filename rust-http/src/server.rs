//! Accepts connections and answers requests.
mod request;
mod response;
mod status_code;

use crate::server::{request::Request, response::Response, status_code::StatusCode};
use std::{
    error::Error,
    io::{self, BufRead, BufReader, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::PathBuf,
};

/// Binds to `address` and serves connections one at a time.
///
/// # Errors
///
/// Returns an error if the address can't be bound. Errors from a single client are
/// logged and don't stop the server.
pub fn serve(address: SocketAddr) -> Result<(), Box<dyn Error>> {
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

    get_response(&request)
}

fn get_response(request: &Request) -> Result<Response, Box<dyn Error>> {
    let path = request.route();
    let server_path = get_server_path(path).into_string();

    if let Ok(path) = server_path {
        return Ok(Response::new(StatusCode::OK).with_body(&path));
    }

    Ok(Response::new(StatusCode::OK).with_body(""))
}

fn get_server_path(path: &str) -> PathBuf {
    let server_file_base_path: &'static str = "/public";
    let path = sanitize_path(path);
    let mut full_path = PathBuf::from(server_file_base_path);
    full_path.push(path);

    full_path
}

/// Turns a request route into a path relative to the public folder.
fn sanitize_path(path: &str) -> &str {
    // TODO: 1. drop everything from '?' onwards (split_once)
    //       2. remove the leading slashes (trim_start_matches)
    //       3. if nothing is left, use "home.html"
    path
}
