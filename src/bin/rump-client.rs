use std::process::ExitCode;

use clap::Parser;
use rump::client::{self, Args};

fn main() -> ExitCode {
    match client::run(Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rump-client: {e}");
            ExitCode::FAILURE
        }
    }
}
