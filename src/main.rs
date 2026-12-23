use std::process::ExitCode;

use clap::Parser;
use skep::{cli, machine::Sources};

fn main() -> ExitCode {
    match cli::run(&cli::Cli::parse(), &Sources::default()) {
        Ok(reply) => {
            println!("{}", reply.text);
            ExitCode::from(reply.code)
        }
        Err(error) => {
            eprintln!("skep: {error}");
            ExitCode::from(2)
        }
    }
}
