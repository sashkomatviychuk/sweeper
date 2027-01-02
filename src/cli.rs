//! Turns arguments into a Command; usage text

#[derive(Debug, PartialEq)]
pub enum Command {
    Stats,
    Help,
}

pub const HELP_TEXT: &str = "
Usage: sweep <command>

Commands:
  stats  Show how much space cache and junk folders use
  help   Show this message

";

pub fn parse_command(input: &[String]) -> Result<Command, String> {
    match input {
        [command, _rest @ ..] => match command.as_str() {
            "stats" => Ok(Command::Stats),
            "help" | "--help" | "-h" => Ok(Command::Help),
            other => Err(format!("Unknown command '{other}'")),
        },
        [] => Ok(Command::Help),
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
