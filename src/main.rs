use std::env;
use std::process::ExitCode;

#[derive(Debug, PartialEq)]
enum Command {
    Stats,
    Help,
}

#[derive(Debug, PartialEq)]
enum SafetyGroup {
    Safe,
    Review,
}

struct KnownApp {
    alias: &'static str,
    group: SafetyGroup,
    paths: &'static [&'static str],
}

const KNOWN_APPS: &[KnownApp] = &[
    KnownApp {
        alias: "slack",
        group: SafetyGroup::Safe,
        paths: &[
            "Library/Application Support/Slack/Cache",
            "Library/Application Support/Slack/Code Cache",
        ],
    },
    KnownApp {
        alias: "spotify",
        group: SafetyGroup::Safe,
        paths: &["Library/Caches/com.spotify.client"],
    },
    KnownApp {
        alias: "chrome",
        group: SafetyGroup::Safe,
        paths: &["Library/Caches/Google/Chrome"],
    },
    KnownApp {
        alias: "npm",
        group: SafetyGroup::Safe,
        paths: &[".npm/_cacache"],
    },
    KnownApp {
        alias: "teams",
        group: SafetyGroup::Safe,
        paths: &["Library/Containers/com.microsoft.teams2/Data/Library/Caches"],
    },
    KnownApp {
        alias: "vscode",
        group: SafetyGroup::Safe,
        paths: &[
            "Library/Application Support/Code/Cache",
            "Library/Application Support/Code/CachedData",
            "Library/Application Support/Code/CachedExtensionVSIXs",
            "Library/Application Support/Code/logs",
        ],
    },
    KnownApp {
        alias: "yarn",
        group: SafetyGroup::Safe,
        paths: &["Library/Caches/Yarn"],
    },
    KnownApp {
        alias: "pip",
        group: SafetyGroup::Safe,
        paths: &["Library/Caches/pip"],
    },
    KnownApp {
        alias: "pip-tools",
        group: SafetyGroup::Safe,
        paths: &["Library/Caches/pip-tools"],
    },
    KnownApp {
        alias: "uv",
        group: SafetyGroup::Safe,
        paths: &[".cache/uv"],
    },
    KnownApp {
        alias: "homebrew",
        group: SafetyGroup::Safe,
        paths: &["Library/Caches/Homebrew"],
    },
    KnownApp {
        alias: "platformio",
        group: SafetyGroup::Safe,
        paths: &[".platformio/.cache"],
    },
    KnownApp {
        alias: "cypress",
        group: SafetyGroup::Review,
        paths: &["Library/Caches/Cypress"],
    },
    KnownApp {
        alias: "playwright",
        group: SafetyGroup::Review,
        paths: &["Library/Caches/ms-playwright"],
    },
    KnownApp {
        alias: "spotify-offline",
        group: SafetyGroup::Review,
        paths: &["Library/Application Support/Spotify/PersistentCache/Storage"],
    },
    KnownApp {
        alias: "ollama",
        group: SafetyGroup::Review,
        paths: &[".ollama"],
    },
    KnownApp {
        alias: "podman",
        group: SafetyGroup::Review,
        paths: &[".local/share/containers"],
    },
    KnownApp {
        alias: "docker",
        group: SafetyGroup::Review,
        paths: &["Library/Containers/com.docker.docker/Data/vms/0/data"],
    },
    KnownApp {
        alias: "vscode-extensions",
        group: SafetyGroup::Review,
        paths: &[".vscode/extensions"],
    },
];

const HELP_TEXT: &str = "
Usage: sweep <command>

Commands:
  stats  Show how much space cache and junk folders use
  help   Show this message

";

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
    let Some(home_dir) = env::home_dir() else {
        eprintln!("Error: home directory cannot be detected");
        return ExitCode::FAILURE;
    };

    for app in KNOWN_APPS {
        let mut paths = vec![];

        for relative in app.paths {
            let path = home_dir.join(relative);
            if path.is_dir() {
                paths.push(path);
            }
        }

        if paths.is_empty() {
            continue;
        }

        println!("{} ({:?})", app.alias, app.group);
    }

    ExitCode::SUCCESS
}

fn handle_error(err: &str) -> ExitCode {
    eprintln!("Error: {err}");
    eprintln!("{HELP_TEXT}");
    ExitCode::FAILURE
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
