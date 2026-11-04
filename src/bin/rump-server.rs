use std::process::ExitCode;

use clap::Parser;
use rump::server::{self, Args};

fn main() -> ExitCode {
    match server::run(Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("rump-server: {e}");
            ExitCode::FAILURE
        }
    }
}
