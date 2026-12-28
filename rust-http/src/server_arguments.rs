//! Command-line arguments for the server.

use std::net::SocketAddr;

/// Used when `--addr` is not given.
const DEFAULT_ADDRESS: &str = "127.0.0.1:8080";

#[derive(Debug)]
pub struct ServerArguments {
    address: SocketAddr,
}

impl ServerArguments {
    pub fn from_args(args: &[String]) -> Self {
        let mut address = DEFAULT_ADDRESS.parse::<SocketAddr>().unwrap();

        let mut iter = args.iter();
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--addr" => {
                    address = iter
                        .next()
                        .expect("Expected an Address to bind")
                        .trim()
                        .parse::<SocketAddr>()
                        .expect("Couldnt parse the Address");
                }
                _ => {
                    panic!("Unknown Argument");
                }
            };
        }
        Self { address }
    }

    pub fn address(&self) -> SocketAddr {
        self.address
    }
}
