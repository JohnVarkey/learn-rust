//functionalities
// 1. reads last N lines of a file
// 2. filter lines with substring or case-insensitive matching or regex
// 3. follow mode -> poll the file on an interval and display latest lines

mod tail;
mod tail_arguments;

use crate::tail_arguments::TailArguments;
use std::{error::Error, process::ExitCode};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            let error_message = err.to_string();
            eprintln!("An Error Occured: {error_message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let app_args = TailArguments::from_args(&args)?;
    println!("{:?}", app_args);
    tail::run(app_args)
}
