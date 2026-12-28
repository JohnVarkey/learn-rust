//! Command-line arguments for the server.

use std::{error::Error, net::SocketAddr};

/// Used when `--addr` is not given.
const DEFAULT_ADDRESS: &str = "127.0.0.1:8080";

#[derive(Debug)]
pub struct ServerArguments {
    address: SocketAddr,
}

impl ServerArguments {
    pub fn from_args(args: &[String]) -> Result<Self, Box<dyn Error>> {
        // `expect` is fine here: we wrote this constant, so a failure is a bug in our code.
        let mut address = DEFAULT_ADDRESS
            .parse::<SocketAddr>()
            .expect("DEFAULT_ADDRESS is a valid address");

        let mut iter = args.iter();
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--addr" => {
                    // User input: return an error instead of panicking.
                    let value = iter
                        .next()
                        .ok_or("--addr needs a value, e.g. 127.0.0.1:8080")?;
                    address = value
                        .trim()
                        .parse::<SocketAddr>()
                        .map_err(|err| format!("invalid address '{value}': {err}"))?;
                }
                _ => {
                    return Err(format!("unknown argument: {arg}").into());
                }
            };
        }
        Ok(Self { address })
    }

    pub fn address(&self) -> SocketAddr {
        self.address
    }
}
