use std::collections::HashSet;
use std::io::ErrorKind;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum RowGroup {
    KnownApp(SafetyGroup),
    Discovered,
}

impl RowGroup {
    fn label(self) -> &'static str {
        match self {
            RowGroup::KnownApp(group) => group.label(),
            RowGroup::Discovered => "Other caches found (not recognized)",
        }
    }
}

struct KnownApp {
    alias: &'static str,
    group: SafetyGroup,
    paths: &'static [&'static str],
}

#[derive(Debug)]
struct Summary {
    total: u64,
    largest_size: u64,
    alias_width: usize,
}

#[derive(Debug, PartialEq)]
struct AppStats {
    alias: String,
    group: RowGroup,
    size: u64,
    is_incomplete: bool,
}

#[derive(Debug, PartialEq)]
struct DirUsage {
    size: u64,
    unread_dirs: usize,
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
const MIN_BAR_WIDTH: usize = 1;
const MAX_BAR_WIDTH: usize = 30;
const MIN_ALIAS_WIDTH: usize = 5;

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

fn measure_dir(path: &Path, seen: &mut HashSet<(u64, u64)>) -> DirUsage {
    let mut result = DirUsage {
        unread_dirs: 0,
        size: 0,
    };
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(err) if err.kind() == ErrorKind::NotFound => {
            return result;
        }
        Err(_) => {
            result.unread_dirs += 1;
            return result;
        }
    };

    let mut has_error = false;

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(err) if err.kind() == ErrorKind::NotFound => continue,
            Err(_) => {
                has_error = true;
                continue;
            }
        };
        let metadata = match entry.metadata() {
            Ok(metadata) => metadata,
            Err(err) if err.kind() == ErrorKind::NotFound => continue,
            Err(_) => {
                has_error = true;
                continue;
            }
        };

        if metadata.is_dir() {
            let read_res = measure_dir(&entry.path(), seen);
            result.size += read_res.size;
            result.unread_dirs += read_res.unread_dirs;
        } else {
            let blocks = metadata.blocks();
            let dev = metadata.dev();
            let ino = metadata.ino();
            let id = (dev, ino);

            if seen.insert(id) {
                result.size += blocks * 512;
            }
        }
    }

    if has_error {
        result.unread_dirs += 1;
    }

    result
}

fn list_dir(path: &Path) -> std::io::Result<Vec<PathBuf>> {
    let entries = fs::read_dir(path)?;
    let mut result: Vec<PathBuf> = vec![];

    for entry in entries {
        let entry = entry?;
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            result.push(entry.path());
        }
    }

    Ok(result)
}

fn is_apple_cache(path: &Path) -> bool {
    let Some(folder_name) = path.file_name() else {
        return false;
    };
    folder_name.to_string_lossy().starts_with("com.apple.")
}

fn contains_known_app(known_paths: &[PathBuf], path: &Path) -> bool {
    for known_path in known_paths {
        if known_path.starts_with(path) {
            return true;
        }
    }
    false
}

fn print_group_stats(apps_stats: &[AppStats], group: RowGroup, summary: &Summary) {
    let group_stats: Vec<&AppStats> = filter_by_group(apps_stats, group);

    if group_stats.is_empty() {
        return;
    }

    let alias_width = summary.alias_width;

    println!("{}", group.label());
    for stats in group_stats {
        let length = bar_width(stats.size, summary.largest_size);
        let bar = "▇".repeat(length);
        let mark = if stats.is_incomplete { "* " } else { "" };
        let size = format!("{mark}{}", format_size(stats.size));

        println!(
            "  {:<alias_width$} {:>12}   {:<30} {:>6.1}%",
            stats.alias,
            size,
            bar,
            percentage(stats.size, summary.total)
        );
    }
    println!();
}

fn filter_by_group(apps_stats: &[AppStats], group: RowGroup) -> Vec<&AppStats> {
    apps_stats.iter().filter(|s| s.group == group).collect()
}

fn sort_stats(apps_stats: &mut [AppStats]) {
    apps_stats.sort_by(|a, b| {
        a.group
            .cmp(&b.group)
            .then_with(|| b.size.cmp(&a.size))
            .then_with(|| a.alias.cmp(&b.alias))
    });
}

fn get_total_size(apps_stats: &[AppStats]) -> u64 {
    apps_stats.iter().map(|s| s.size).sum()
}

fn largest_size(apps_stats: &[AppStats]) -> u64 {
    apps_stats.iter().map(|s| s.size).max().unwrap_or(0)
}

fn longest_alias_length(apps_stats: &[AppStats]) -> usize {
    apps_stats
        .iter()
        .map(|s| s.alias.chars().count())
        .max()
        .unwrap_or(0)
}

fn build_stats_summary(apps_stats: &[AppStats]) -> Summary {
    Summary {
        total: get_total_size(apps_stats),
        largest_size: largest_size(apps_stats),
        alias_width: MIN_ALIAS_WIDTH.max(longest_alias_length(apps_stats)),
    }
}

fn percentage(size: u64, total: u64) -> f64 {
    if total == 0 {
        return 0.0;
    }
    100.0 * (size as f64 / total as f64)
}

fn is_large_enough(size: u64) -> bool {
    size >= MIN_SHOWN_BYTES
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

fn format_unread_dirs(count: usize, has_incomplete: bool) -> Option<String> {
    if count == 0 {
        return None;
    }

    let word = if count == 1 { "folder" } else { "folders" };

    let ending = if has_incomplete {
        ", so sizes marked * may be larger"
    } else {
        ""
    };

    Some(format!("{count} {word} could not be read{ending}"))
}

fn bar_width(size: u64, largest: u64) -> usize {
    if largest == 0 || size == 0 {
        return 0;
    }

    let ratio = size as f64 / largest as f64;
    let bar_length = ratio * MAX_BAR_WIDTH as f64;

    MIN_BAR_WIDTH.max(bar_length as usize)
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
    let mut unread_dirs_count = 0;

    let other_caches: [PathBuf; 2] = [home_dir.join("Library/Caches"), home_dir.join(".cache")];
    let mut known_apps_paths: Vec<PathBuf> = vec![];

    for app in KNOWN_APPS {
        for path in app.paths {
            let joined = home_dir.join(path);
            known_apps_paths.push(joined);
        }
    }

    for cache_folder in other_caches {
        let result = list_dir(&cache_folder);
        match result {
            Ok(caches) => {
                for cache in caches {
                    if is_apple_cache(&cache) {
                        continue;
                    }
                    if contains_known_app(&known_apps_paths, &cache) {
                        continue;
                    }

                    let mut seen = HashSet::new();
                    let usage = measure_dir(&cache, &mut seen);
                    let cache_size = usage.size;
                    unread_dirs_count += usage.unread_dirs;

                    if !is_large_enough(cache_size) {
                        continue;
                    }

                    let Some(alias) = cache.file_name() else {
                        continue;
                    };

                    let alias = alias.to_string_lossy().into_owned();

                    apps_stats.push(AppStats {
                        alias,
                        group: RowGroup::Discovered,
                        size: cache_size,
                        is_incomplete: usage.unread_dirs > 0,
                    });
                }
            }
            Err(err) if err.kind() == ErrorKind::NotFound => {}
            Err(_) => {
                unread_dirs_count += 1;
                continue;
            }
        }
    }

    for app in KNOWN_APPS {
        let mut paths = vec![];
        let mut app_size = 0;
        let mut app_unread_dirs = 0;
        let mut seen = HashSet::new();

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
            let usage = measure_dir(&path, &mut seen);
            app_size += usage.size;
            unread_dirs_count += usage.unread_dirs;
            app_unread_dirs += usage.unread_dirs;
        }

        if !is_large_enough(app_size) {
            small_apps_count += 1;
            continue;
        }

        apps_stats.push(AppStats {
            alias: app.alias.to_string(),
            group: RowGroup::KnownApp(app.group),
            size: app_size,
            is_incomplete: app_unread_dirs > 0,
        });
    }

    sort_stats(&mut apps_stats);

    let summary = build_stats_summary(&apps_stats);
    let formatted_total_size = format_size(summary.total);
    let alias_width = summary.alias_width;
    let is_empty = apps_stats.is_empty();
    let has_notes = small_apps_count > 0 || unread_dirs_count > 0;

    if is_empty {
        println!("No large caches found");
        if has_notes {
            println!();
        }
    }

    print_group_stats(&apps_stats, RowGroup::KnownApp(SafetyGroup::Safe), &summary);
    print_group_stats(
        &apps_stats,
        RowGroup::KnownApp(SafetyGroup::Review),
        &summary,
    );
    print_group_stats(&apps_stats, RowGroup::Discovered, &summary);

    if small_apps_count > 0 {
        let word = if small_apps_count == 1 { "app" } else { "apps" };
        println!("{small_apps_count} {word} under 100 MiB not shown");
    }

    let has_incomplete = apps_stats.iter().any(|s| s.is_incomplete);

    if let Some(text) = format_unread_dirs(unread_dirs_count, has_incomplete) {
        println!("{text}");
    }

    if !is_empty {
        if has_notes {
            println!();
        }
        println!("  {:<alias_width$} {:>12}", "Total", formatted_total_size);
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
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::fs::symlink;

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
    fn row(alias: &'static str, group: RowGroup, size: u64) -> AppStats {
        AppStats {
            alias: alias.to_string(),
            group,
            size,
            is_incomplete: false,
        }
    }

    #[test]
    fn filters_rows_by_group() {
        // prepare: two safe rows and one review row
        // call: filter_by_group with SafetyGroup::Safe
        // check: only the two safe aliases are returned
        let apps_stats: &[AppStats] = &[
            row(
                "spotify",
                RowGroup::KnownApp(SafetyGroup::Safe),
                120_000_000,
            ),
            row("google", RowGroup::KnownApp(SafetyGroup::Safe), 110_000_000),
            row(
                "app1",
                RowGroup::KnownApp(SafetyGroup::Review),
                1_000_000_000,
            ),
        ];

        let result = filter_by_group(apps_stats, RowGroup::KnownApp(SafetyGroup::Safe));

        assert_eq!(result, [&apps_stats[0], &apps_stats[1]]);
    }

    #[test]
    fn filter_returns_nothing_for_empty_group() {
        // prepare: only safe rows
        // call: filter_by_group with SafetyGroup::Review
        // check: the result is empty
        let apps_stats: &[AppStats] = &[row(
            "spotify",
            RowGroup::KnownApp(SafetyGroup::Safe),
            1_000_000_000,
        )];

        let result = filter_by_group(apps_stats, RowGroup::KnownApp(SafetyGroup::Review));

        assert!(result.is_empty());
    }

    #[test]
    fn sorts_safe_before_review() {
        // prepare: a large review row first, then a small safe row
        // call: sort_stats
        // check: the safe alias comes first
        let mut apps_stats = [
            row("app1", RowGroup::KnownApp(SafetyGroup::Review), 1_000_000),
            row("app2", RowGroup::KnownApp(SafetyGroup::Review), 150_000),
            row("spotify", RowGroup::KnownApp(SafetyGroup::Safe), 120_000),
            row("google", RowGroup::KnownApp(SafetyGroup::Safe), 170_000),
            row("some_app1", RowGroup::Discovered, 100_000),
        ];

        sort_stats(&mut apps_stats);
        let groups: Vec<RowGroup> = apps_stats.iter().map(|s| s.group).collect();
        assert_eq!(
            groups,
            [
                RowGroup::KnownApp(SafetyGroup::Safe),
                RowGroup::KnownApp(SafetyGroup::Safe),
                RowGroup::KnownApp(SafetyGroup::Review),
                RowGroup::KnownApp(SafetyGroup::Review),
                RowGroup::Discovered,
            ]
        );
    }

    #[test]
    fn sorts_discovered_after_known_apps() {
        // prepare: a large discovered row first, then a small review row and a small safe row
        // call: sort_stats
        // check: the groups are in the order safe, review, discovered
        let mut apps_stats = [
            row("some_app1", RowGroup::Discovered, 1_100_000),
            row("podman", RowGroup::KnownApp(SafetyGroup::Review), 1_000_000),
            row("spotify", RowGroup::KnownApp(SafetyGroup::Safe), 120_000),
        ];

        sort_stats(&mut apps_stats);
        let groups: Vec<RowGroup> = apps_stats.iter().map(|s| s.group).collect();
        assert_eq!(
            groups,
            [
                RowGroup::KnownApp(SafetyGroup::Safe),
                RowGroup::KnownApp(SafetyGroup::Review),
                RowGroup::Discovered,
            ]
        );
    }

    #[test]
    fn sorts_larger_sizes_first() {
        // prepare: safe rows with different sizes, in the wrong order
        // call: sort_stats
        // check: aliases go from the largest size to the smallest
        let mut apps_stats = [
            row("app1", RowGroup::KnownApp(SafetyGroup::Safe), 900_000),
            row("app2", RowGroup::KnownApp(SafetyGroup::Safe), 100_000),
            row("spotify", RowGroup::KnownApp(SafetyGroup::Safe), 120_000),
            row("google", RowGroup::KnownApp(SafetyGroup::Safe), 1_070_000),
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
            row("spotify", RowGroup::KnownApp(SafetyGroup::Safe), 100_000),
            row("app1", RowGroup::KnownApp(SafetyGroup::Safe), 100_000),
            row("bapp", RowGroup::KnownApp(SafetyGroup::Safe), 100_000),
            row("google", RowGroup::KnownApp(SafetyGroup::Safe), 1_070_000),
        ];

        sort_stats(&mut apps_stats);

        let aliases: Vec<&str> = apps_stats.iter().map(|s| s.alias.as_str()).collect();

        assert_eq!(aliases, ["google", "app1", "bapp", "spotify"]);
    }

    #[test]
    fn total_adds_up_all_sizes() {
        // prepare: rows from both groups
        // call and check: get_total_size returns the sum
        let apps_stats: &[AppStats] = &[
            row("spotify", RowGroup::KnownApp(SafetyGroup::Safe), 120_000),
            row("google", RowGroup::KnownApp(SafetyGroup::Safe), 100_000),
            row("big", RowGroup::KnownApp(SafetyGroup::Review), 1_000_000),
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
    fn largest_size_is_found_in_any_position() {
        // prepare: rows from both groups, with the largest one in the middle
        // call: largest_size
        // check: the result is the size of the middle row
        let apps_stats: &[AppStats] = &[
            row("spotify", RowGroup::KnownApp(SafetyGroup::Safe), 120_000),
            row("podman", RowGroup::KnownApp(SafetyGroup::Review), 1_000_000),
            row("google", RowGroup::KnownApp(SafetyGroup::Safe), 100_000),
        ];
        let largest = largest_size(apps_stats);
        assert_eq!(largest, 1_000_000);
    }

    #[test]
    fn largest_size_of_no_rows_is_zero() {
        // call and check: largest_size of an empty list, &[]
        let largest = largest_size(&[]);
        assert_eq!(largest, 0);
    }

    #[test]
    fn longest_alias_length_is_found_in_any_position() {
        // prepare: rows from both groups, with the longest alias in the middle
        // prepare: give the longest alias a small size, so size can't affect the result
        // call: longest_alias_length
        // check: the result is the number of characters in the middle alias
        let apps_stats: &[AppStats] = &[
            row("spotify", RowGroup::KnownApp(SafetyGroup::Safe), 120_000),
            row(
                "podman-large-name",
                RowGroup::KnownApp(SafetyGroup::Review),
                50_000,
            ),
            row("google", RowGroup::KnownApp(SafetyGroup::Safe), 100_000),
        ];
        let longest = longest_alias_length(apps_stats);
        assert_eq!(longest, 17);
    }

    #[test]
    fn longest_alias_length_of_no_rows_is_zero() {
        // call and check: longest_alias_length of an empty list, &[]
        let longest = longest_alias_length(&[]);
        assert_eq!(longest, 0);
    }

    #[test]
    fn summary_uses_minimum_alias_width() {
        // prepare: one row with the short alias "uv"
        // call: build_stats_summary
        // check: alias_width is 5, the length of "Total"
        let apps_stats: &[AppStats] = &[
            row("uv", RowGroup::KnownApp(SafetyGroup::Safe), 120_000),
            row("npm", RowGroup::KnownApp(SafetyGroup::Safe), 180_000),
        ];
        let summary = build_stats_summary(apps_stats);

        assert_eq!(summary.alias_width, 5);
        assert_eq!(summary.total, 300_000);
        assert_eq!(summary.largest_size, 180_000);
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

    #[test]
    fn bar_is_full_for_largest_size() {
        // check: size 9 with largest 9 gives 30
        let bar_len = bar_width(9, 9);
        assert_eq!(bar_len, 30);
    }

    #[test]
    fn bar_is_proportional_to_largest_size() {
        // check: size 3 with largest 9 gives 10
        let bar_len = bar_width(3, 9);
        assert_eq!(bar_len, 10);
    }

    #[test]
    fn bar_has_at_least_one_character() {
        // check: size 1 with largest 1_000_000 gives 1
        let bar_len = bar_width(1, 1_000_000);
        assert_eq!(bar_len, 1);
    }

    #[test]
    fn bar_is_empty_for_zero_size() {
        // check: size 0 with largest 9 gives 0
        // check: size 0 with largest 0 gives 0 and does not panic
        let bar_len = bar_width(0, 9);
        assert_eq!(bar_len, 0);

        let bar_len = bar_width(0, 0);
        assert_eq!(bar_len, 0);
    }

    #[test]
    fn percentage_of_half_is_50() {
        // check: size 50 with total 100 gives 50.0
        assert_eq!(percentage(50, 100), 50.0);
    }

    #[test]
    fn percentage_of_whole_total_is_100() {
        // check: size 100 with total 100 gives 100.0
        assert_eq!(percentage(100, 100), 100.0);
    }

    #[test]
    fn percentage_of_zero_size_is_zero() {
        // check: size 0 with total 100 gives 0.0
        assert_eq!(percentage(0, 100), 0.0);
    }

    #[test]
    fn percentage_of_zero_total_is_zero() {
        // check: size 0 with total 0 gives 0.0, not NaN
        assert_eq!(percentage(0, 0), 0.0);
    }

    #[test]
    fn apple_cache_is_detected_by_prefix() {
        // check: "Library/Caches/com.apple.Safari" gives true
        assert!(is_apple_cache(Path::new("Library/Caches/com.apple.Safari")));
    }

    #[test]
    fn other_folders_are_not_apple_caches() {
        // check: "Library/Caches/com.google.Keystone" gives false
        // check: "Library/Caches/com.applesauce" gives false, the dot after "apple" matters
        // check: "Library/Caches/backup.com.apple.Safari" gives false, the prefix must come first
        assert!(!is_apple_cache(Path::new(
            "Library/Caches/com.google.Keystone"
        )),);
        assert!(!is_apple_cache(Path::new("Library/Caches/com.applesauce")),);
        assert!(!is_apple_cache(Path::new(
            "Library/Caches/backup.com.apple.Safari"
        )),);
    }

    #[test]
    fn path_without_name_is_not_apple_cache() {
        // check: "/" gives false and does not panic
        assert!(!is_apple_cache(Path::new("/")));
    }

    #[test]
    fn known_path_itself_is_known() {
        // prepare: a list with "/Users/test/Library/Caches/pip"
        // check: "/Users/test/Library/Caches/pip" gives true
        let known_apps_paths = &[PathBuf::from("/Users/test/Library/Caches/pip")];
        let path = Path::new("/Users/test/Library/Caches/pip");

        assert!(contains_known_app(known_apps_paths, path));
    }

    #[test]
    fn folder_containing_known_path_is_known() {
        // prepare: a list with ".../pip" first, then ".../Google/Chrome"
        // check: ".../Google" gives true, so every path in the list is checked
        let known_apps_paths = &[
            PathBuf::from("/Users/test/Library/Caches/pip"),
            PathBuf::from("/Users/test/Library/Caches/Google/Chrome"),
        ];
        let path = Path::new("/Users/test/Library/Caches/Google");

        assert!(contains_known_app(known_apps_paths, path));
    }

    #[test]
    fn folder_with_similar_name_is_not_known() {
        // prepare: a list with ".../pip"
        // check: ".../pip-tools" gives false, whole names are compared, not text
        let known_apps_paths = &[PathBuf::from("/Users/test/Library/Caches/pip")];
        let path = Path::new("/Users/test/Library/Caches/pip-tools");

        assert!(!contains_known_app(known_apps_paths, path));
    }

    #[test]
    fn unrelated_folder_is_not_known() {
        // prepare: a list with ".../pip" and ".../Google/Chrome"
        // check: ".../typescript" gives false
        let known_apps_paths = &[
            PathBuf::from("/Users/test/Library/Caches/pip"),
            PathBuf::from("/Users/test/Library/Caches/Google/Chrome"),
        ];
        let path = Path::new("/Users/test/Library/Caches/typescript");

        assert!(!contains_known_app(known_apps_paths, path));
    }

    #[test]
    fn nothing_is_known_with_empty_list() {
        // call and check: an empty list, &[], gives false for any folder
        let known_apps_paths = &[];
        let path = Path::new("/Users/test/Library/Caches/typescript");

        assert!(!contains_known_app(known_apps_paths, path));
    }

    #[test]
    fn size_under_limit_is_not_large_enough() {
        // check: MIN_SHOWN_BYTES - 1 gives false
        // check: 0 gives false
        assert!(!is_large_enough(0));
        assert!(!is_large_enough(MIN_SHOWN_BYTES - 1));
    }

    #[test]
    fn size_equal_to_limit_is_large_enough() {
        // check: MIN_SHOWN_BYTES gives true, exactly 100 MiB is shown
        assert!(is_large_enough(MIN_SHOWN_BYTES));
    }

    #[test]
    fn size_over_limit_is_large_enough() {
        // check: MIN_SHOWN_BYTES + 1 gives true
        assert!(is_large_enough(MIN_SHOWN_BYTES + 1));
    }

    #[test]
    fn no_unread_dirs_give_no_text() {
        // check: 0 gives None
        assert_eq!(format_unread_dirs(0, true), None);
    }

    #[test]
    fn one_unread_dir_uses_singular() {
        // check: 1 gives Some with "1 folder could not be read, so sizes marked * may be larger"
        assert_eq!(
            format_unread_dirs(1, true),
            Some(String::from(
                "1 folder could not be read, so sizes marked * may be larger"
            ))
        );
    }

    #[test]
    fn several_unread_dirs_use_plural() {
        // check: 3 gives Some with "3 folders could not be read, so sizes marked * may be larger"
        assert_eq!(
            format_unread_dirs(3, true),
            Some(String::from(
                "3 folders could not be read, so sizes marked * may be larger"
            ))
        );
    }

    #[test]
    fn unread_dirs_without_marked_rows_do_not_mention_mark() {
        // check: 1 and false gives Some with "1 folder could not be read"
        // check: 3 and false gives Some with "3 folders could not be read"
        assert_eq!(
            format_unread_dirs(1, false),
            Some(String::from("1 folder could not be read"))
        );
        assert_eq!(
            format_unread_dirs(3, false),
            Some(String::from("3 folders could not be read"))
        );
    }

    #[test]
    fn measures_file_in_subfolder() {
        // prepare: a temporary folder with a subfolder, and a file inside the subfolder
        // call: measure_dir on the temporary folder
        // check: size is the space the file takes on disk, unread_dirs is 0
        let mut seen = HashSet::new();
        let dir = tempfile::tempdir().unwrap();

        fs::create_dir(dir.path().join("sub")).unwrap();
        let file = dir.path().join("sub/note.txt");
        fs::write(&file, "well").unwrap();
        let meta = fs::metadata(&file).unwrap();

        assert_eq!(
            measure_dir(dir.path(), &mut seen),
            DirUsage {
                size: meta.blocks() * 512,
                unread_dirs: 0
            }
        );
    }

    #[test]
    fn measures_missing_folder_as_empty() {
        // prepare: a temporary folder, and a path inside it that doesn't exist
        // check: size is 0 and unread_dirs is 0
        let mut seen = HashSet::new();
        let dir = tempfile::tempdir().unwrap();

        let folder = dir.path().join("docs");

        assert_eq!(
            measure_dir(&folder, &mut seen),
            DirUsage {
                size: 0,
                unread_dirs: 0
            }
        );
    }

    #[test]
    fn counts_hard_linked_file_once() {
        // prepare: a file, and a second name for it in a subfolder
        // check: size is the space of one file, not two
        let mut seen = HashSet::new();
        let dir = tempfile::tempdir().unwrap();

        let original = dir.path().join("photo.jpg");
        let second_name = dir.path().join("docs/copy.jpg");

        fs::create_dir(dir.path().join("docs")).unwrap();
        fs::write(&original, "data").unwrap();
        fs::hard_link(&original, &second_name).unwrap();

        let meta = fs::metadata(&original).unwrap();

        assert_eq!(
            measure_dir(dir.path(), &mut seen),
            DirUsage {
                size: meta.blocks() * 512,
                unread_dirs: 0
            }
        );
    }

    #[test]
    fn does_not_follow_symlink() {
        // prepare: two temporary folders, a large file in the second one
        // prepare: a symlink in the first folder that points to the second folder
        // check: size of the first folder is smaller than the large file
        let mut seen = HashSet::new();
        let app1 = tempfile::tempdir().unwrap();
        let app2 = tempfile::tempdir().unwrap();
        let file = app2.path().join("big.bin");

        symlink(app2.path(), app1.path().join("link_app2")).unwrap();

        fs::write(&file, vec![0u8; 1_000_000]).unwrap();
        let meta = fs::metadata(&file).unwrap();

        let usage = measure_dir(app1.path(), &mut seen);

        assert!(usage.size < meta.blocks() * 512);
        assert!(usage.unread_dirs == 0);
    }

    #[test]
    fn counts_unreadable_subfolder_and_measures_the_rest() {
        // prepare: a file, and a subfolder with permissions 0o000
        // call: measure_dir, then give the permissions back so the folder can be deleted
        // check: size is the space of the file, unread_dirs is 1
        let mut seen = HashSet::new();
        let dir = tempfile::tempdir().unwrap();

        let file = dir.path().join("info.txt");
        fs::write(&file, "some info").unwrap();

        let folder = dir.path().join("sub");
        fs::create_dir(&folder).unwrap();
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o000)).unwrap();

        let meta = fs::metadata(&file).unwrap();

        let usage = measure_dir(dir.path(), &mut seen);

        fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();

        assert_eq!(usage.size, meta.blocks() * 512);
        assert_eq!(usage.unread_dirs, 1);
    }
}
