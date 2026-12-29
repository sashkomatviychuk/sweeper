use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::process::ExitCode;
use std::{env, fs};

#[derive(Debug, PartialEq)]
enum Command {
    Stats,
    Help,
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord)]
enum SafetyGroup {
    Safe,
    Review,
}

impl SafetyGroup {
    fn label(self) -> &'static str {
        match self {
            SafetyGroup::Review => "Review first (may lose data or need a reinstall)",
            SafetyGroup::Safe => "Safe to clean (rebuilt automatically)",
        }
    }
}

struct KnownApp {
    alias: &'static str,
    group: SafetyGroup,
    paths: &'static [&'static str],
}

#[derive(Debug, PartialEq)]
struct AppStats {
    alias: &'static str,
    group: SafetyGroup,
    size: u64,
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

const MIN_SHOWN_BYTES: u64 = 100 * 1024 * 1024;

const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];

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

fn dir_size(path: &Path) -> std::io::Result<u64> {
    let entries = fs::read_dir(path)?;
    let mut total_size = 0;

    for entry in entries {
        let entry = entry?;
        let metadata = entry.metadata()?;

        if metadata.is_dir() {
            let size = dir_size(&entry.path())?;
            total_size += size;
        } else {
            let blocks = metadata.blocks();
            total_size += blocks * 512;
        }
    }

    Ok(total_size)
}

fn print_group_stats(apps_stats: &[AppStats], group: SafetyGroup) {
    let group_stats: Vec<&AppStats> = filter_by_group(apps_stats, group);

    if group_stats.is_empty() {
        return;
    }

    println!("{}", group.label());
    for stats in group_stats {
        println!("{} | {}", stats.alias, format_size(stats.size));
    }
    println!();
}

fn filter_by_group(apps_stats: &[AppStats], group: SafetyGroup) -> Vec<&AppStats> {
    apps_stats.iter().filter(|s| s.group == group).collect()
}

fn sort_stats(apps_stats: &mut [AppStats]) {
    apps_stats.sort_by(|a, b| {
        a.group
            .cmp(&b.group)
            .then_with(|| b.size.cmp(&a.size))
            .then_with(|| a.alias.cmp(b.alias))
    });
}

fn get_total_size(apps_stats: &[AppStats]) -> u64 {
    apps_stats.iter().map(|s| s.size).sum()
}

fn format_size(bytes: u64) -> String {
    let mut n = bytes as f64;
    let mut steps = 0;

    while n >= 1024.0 && steps < UNITS.len() - 1 {
        n /= 1024.0;
        steps += 1;
    }

    if steps == 0 {
        return format!("{} {}", bytes, UNITS[steps]);
    }

    format!("{:.1} {}", n, UNITS[steps])
}

// command handlers

fn help() -> ExitCode {
    println!("{HELP_TEXT}");
    ExitCode::SUCCESS
}

fn stats() -> ExitCode {
    let Some(home_dir) = env::home_dir() else {
        eprintln!("Error: home directory cannot be detected");
        return ExitCode::FAILURE;
    };

    let mut apps_stats: Vec<AppStats> = vec![];
    let mut small_apps_count = 0;

    for app in KNOWN_APPS {
        let mut paths = vec![];
        let mut app_size = 0;

        for relative in app.paths {
            let path = home_dir.join(relative);
            if let Ok(metadata) = fs::symlink_metadata(&path)
                && metadata.is_dir()
            {
                paths.push(path);
            }
        }

        if paths.is_empty() {
            continue;
        }

        for path in paths {
            match dir_size(&path) {
                Ok(size) => {
                    app_size += size;
                }
                Err(err) => eprintln!("Error occurred {err} for path {}", path.display()),
            }
        }

        if app_size < MIN_SHOWN_BYTES {
            small_apps_count += 1;
            continue;
        }

        apps_stats.push(AppStats {
            alias: app.alias,
            group: app.group,
            size: app_size,
        });
    }

    sort_stats(&mut apps_stats);
    let total = format_size(get_total_size(&apps_stats));

    print_group_stats(&apps_stats, SafetyGroup::Safe);
    print_group_stats(&apps_stats, SafetyGroup::Review);

    if small_apps_count > 0 {
        let word = if small_apps_count == 1 { "app" } else { "apps" };
        println!("{small_apps_count} {word} under 100 MiB not shown");
        println!();
    }

    println!("Total | {total}");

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

    // Builds one row, so the tests stay short.
    fn row(alias: &'static str, group: SafetyGroup, size: u64) -> AppStats {
        AppStats { alias, group, size }
    }

    #[test]
    fn filters_rows_by_group() {
        // prepare: two safe rows and one review row
        // call: filter_by_group with SafetyGroup::Safe
        // check: only the two safe aliases are returned
        let apps_stats: &[AppStats] = &[
            row("spotify", SafetyGroup::Safe, 120_000_000),
            row("google", SafetyGroup::Safe, 110_000_000),
            row("app1", SafetyGroup::Review, 1_000_000_000),
        ];

        let result = filter_by_group(apps_stats, SafetyGroup::Safe);

        assert_eq!(result, [&apps_stats[0], &apps_stats[1]]);
    }

    #[test]
    fn filter_returns_nothing_for_empty_group() {
        // prepare: only safe rows
        // call: filter_by_group with SafetyGroup::Review
        // check: the result is empty
        let apps_stats: &[AppStats] = &[row("spotify", SafetyGroup::Safe, 1_000_000_000)];

        let result = filter_by_group(apps_stats, SafetyGroup::Review);

        assert!(result.is_empty());
    }

    #[test]
    fn sorts_safe_before_review() {
        // prepare: a large review row first, then a small safe row
        // call: sort_stats
        // check: the safe alias comes first
        let mut apps_stats = [
            row("app1", SafetyGroup::Review, 1_000_000),
            row("app2", SafetyGroup::Review, 150_000),
            row("spotify", SafetyGroup::Safe, 120_000),
            row("google", SafetyGroup::Safe, 170_000),
        ];

        sort_stats(&mut apps_stats);
        let groups: Vec<SafetyGroup> = apps_stats.iter().map(|s| s.group).collect();
        assert_eq!(
            groups,
            [
                SafetyGroup::Safe,
                SafetyGroup::Safe,
                SafetyGroup::Review,
                SafetyGroup::Review
            ]
        );
    }

    #[test]
    fn sorts_larger_sizes_first() {
        // prepare: safe rows with different sizes, in the wrong order
        // call: sort_stats
        // check: aliases go from the largest size to the smallest
        let mut apps_stats = [
            row("app1", SafetyGroup::Safe, 900_000),
            row("app2", SafetyGroup::Safe, 100_000),
            row("spotify", SafetyGroup::Safe, 120_000),
            row("google", SafetyGroup::Safe, 1_070_000),
        ];

        sort_stats(&mut apps_stats);

        let sizes: Vec<u64> = apps_stats.iter().map(|s| s.size).collect();

        assert_eq!(sizes, [1_070_000, 900_000, 120_000, 100_000]);
    }

    #[test]
    fn sorts_equal_sizes_by_alias() {
        // prepare: two safe rows with the same size, aliases in the wrong order
        // call: sort_stats
        // check: aliases go from A to Z
        let mut apps_stats = [
            row("spotify", SafetyGroup::Safe, 100_000),
            row("app1", SafetyGroup::Safe, 100_000),
            row("bapp", SafetyGroup::Safe, 100_000),
            row("google", SafetyGroup::Safe, 1_070_000),
        ];

        sort_stats(&mut apps_stats);

        let aliases: Vec<&str> = apps_stats.iter().map(|s| s.alias).collect();

        assert_eq!(aliases, ["google", "app1", "bapp", "spotify"]);
    }

    #[test]
    fn total_adds_up_all_sizes() {
        // prepare: rows from both groups
        // call and check: get_total_size returns the sum
        let apps_stats: &[AppStats] = &[
            row("spotify", SafetyGroup::Safe, 120_000),
            row("google", SafetyGroup::Safe, 100_000),
            row("big", SafetyGroup::Review, 1_000_000),
        ];

        let total = get_total_size(apps_stats);

        assert_eq!(total, 1_220_000);
    }

    #[test]
    fn total_of_no_rows_is_zero() {
        // call and check: get_total_size of an empty list, &[]
        let total = get_total_size(&[]);

        assert_eq!(total, 0);
    }

    #[test]
    fn formats_bytes_without_decimals() {
        // check: 0 gives "0 B"
        // check: 1023, the last value before KiB, gives "1023 B"
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(1023), "1023 B");
    }

    #[test]
    fn formats_exact_unit() {
        // check: 1024 gives "1.0 KiB"
        assert_eq!(format_size(1024), "1.0 KiB");
    }

    #[test]
    fn formats_size_with_one_decimal() {
        // check: 1536 gives "1.5 KiB"
        assert_eq!(format_size(1536), "1.5 KiB");
    }

    #[test]
    fn formats_large_size_in_gib() {
        // check: 6_400_073_728 gives "6.0 GiB"
        assert_eq!(format_size(6_400_073_728), "6.0 GiB");
    }

    #[test]
    fn formats_largest_size_in_tib() {
        // check: u64::MAX gives "16777216.0 TiB" and does not panic
        assert_eq!(format_size(u64::MAX), "16777216.0 TiB");
    }
}
