use cli::{Command, HELP_TEXT, parse_command};

use std::env;
use std::process::ExitCode;

mod apps;
mod cli;
mod disk;
mod format;
mod stats;

fn help() -> ExitCode {
    println!("{HELP_TEXT}");
    ExitCode::SUCCESS
}

fn handle_error(err: &str) -> ExitCode {
    eprintln!("Error: {err}");
    eprintln!("{HELP_TEXT}");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args_os()
        .map(|arg| arg.to_string_lossy().into_owned())
        .skip(1)
        .collect();
    let command = parse_command(&args);

    match command {
        Ok(Command::Help) => help(),
        Ok(Command::Stats) => stats::run(),
        Err(err) => handle_error(&err),
    }
}
