use std::env;
use std::process::ExitCode;

#[derive(Debug, PartialEq)]
enum Command {
    Stats,
    Help,
}

const HELP_TEXT: &str = "
Usage: sweep <command>

Commands:
  stats  Show how much space cache and junk folders use
  help   Show this message

";
const EXIT_ERROR_CODE: u8 = 2;

fn parse_command(input: &[String]) -> Result<Command, String> {
    match input {
        [command, _rest @ ..] => match command.as_str() {
            "stats" => Ok(Command::Stats),
            "help" | "--help" | "-h" => Ok(Command::Help),
            other => Err(format!("Unknown command '{other}'")),
        },
        [] => Ok(Command::Help),
    }
}

fn help() -> ExitCode {
    println!("{HELP_TEXT}");
    ExitCode::SUCCESS
}

fn stats() -> ExitCode {
    println!("stats: not implemented yet");
    ExitCode::SUCCESS
}

fn handle_error(err: &str) -> ExitCode {
    eprintln!("Error: {err}");
    eprintln!("{HELP_TEXT}");
    ExitCode::from(EXIT_ERROR_CODE)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args_os()
        .map(|n| n.to_string_lossy().into_owned())
        .skip(1)
        .collect();
    let command = parse_command(&args);

    match command {
        Ok(Command::Help) => help(),
        Ok(Command::Stats) => stats(),
        Err(err) => handle_error(&err),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_stats_with_extra() {
        let result = parse_command(&[String::from("stats"), String::from("--extra")]);
        assert_eq!(result, Ok(Command::Stats));
    }

    #[test]
    fn parses_stats() {
        let result = parse_command(&[String::from("stats")]);
        assert_eq!(result, Ok(Command::Stats));
    }

    #[test]
    fn parses_all_help_variants() {
        let variants = [
            String::from("help"),
            String::from("--help"),
            String::from("-h"),
        ];

        for variant in variants {
            let result = parse_command(&[variant]);
            assert_eq!(result, Ok(Command::Help));
        }
    }

    #[test]
    fn parses_unknown_command() {
        let variants = [
            String::from("test"),
            String::from("values"),
            String::from("--option"),
            String::from("Stats"),
        ];

        for variant in variants {
            let expected = format!("Unknown command '{variant}'");
            let result = parse_command(std::slice::from_ref(&variant));
            assert_eq!(result, Err(expected), "Failed for value {variant}");
        }
    }

    #[test]
    fn parses_no_argument_as_help() {
        let result = parse_command(&[]);
        assert_eq!(result, Ok(Command::Help));
    }
}
