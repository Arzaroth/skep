use std::{os::unix::process::CommandExt, process::ExitCode};

use clap::Parser;
use skep::{
    cli::{self, Outcome},
    machine::Sources,
    run::RUN_FAILED,
};

fn main() -> ExitCode {
    let mut tell = |line: &str| eprintln!("skep: {line}");
    match cli::run(&cli::Cli::parse(), &Sources::default(), &mut tell) {
        Ok(Outcome::Reply { text, code }) => {
            println!("{text}");
            ExitCode::from(code)
        }
        Ok(Outcome::Ended(code)) => ExitCode::from(code),
        Ok(Outcome::Become(mut command)) => {
            let error = command.exec();
            tell(&format!("{}: {error}", command.get_program().display()));
            ExitCode::from(RUN_FAILED)
        }
        Err(failure) => {
            tell(&failure.text);
            ExitCode::from(failure.code)
        }
    }
}
