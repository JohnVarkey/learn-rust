//! Accepts connections and answers requests.
mod request;
mod response;
mod status_code;

use crate::server::{request::Request, response::Response, status_code::StatusCode};
use std::{
    error::Error,
    fs,
    io::{self, BufRead, BufReader, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::PathBuf,
    time::Duration,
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
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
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
    let Some(server_path) = get_server_path(path) else {
        return Ok(Response::new(StatusCode::NOT_FOUND));
    };

    get_data_at_path_as_response(server_path)
}

fn get_data_at_path_as_response(server_path: PathBuf) -> Result<Response, Box<dyn Error>> {
    let file_content = fs::read_to_string(server_path)?;
    Ok(Response::new(StatusCode::OK).with_body(file_content))
}

fn get_server_path(path: &str) -> Option<PathBuf> {
    let server_file_base_path = PathBuf::from("./public").canonicalize().ok()?;
    let path = sanitize_path(path);
    let path = if path.is_empty() { "home.html" } else { path };

    let full_path = server_file_base_path.join(path).canonicalize().ok()?;

    let path_is_inside_base_path = full_path
        .ancestors()
        .enumerate()
        .any(|(_, path)| path.eq(&server_file_base_path));

    println!("Path parsed: {}", full_path.display().to_string());
    if !path_is_inside_base_path {
        return None;
    };

    Some(full_path)
}

/// Turns a request route into a path relative to the public folder.
fn sanitize_path(path: &str) -> &str {
    path.trim_start_matches("/").split("?").next().unwrap_or("")
}
