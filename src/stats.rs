//! The stats command: collects, filters and sorts the rows

use std::{collections::HashSet, env, fs, io::ErrorKind, path::PathBuf, process::ExitCode};

use crate::{
    apps::{KNOWN_APPS, SafetyGroup},
    disk::measure_dir,
    format::format_size,
};
use discovery::{contains_known_app, is_apple_cache, list_dir};
use table::{build_stats_summary, format_unread_dirs, print_group_stats};

mod discovery;
mod table;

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

#[derive(Debug, PartialEq)]
struct AppStats {
    alias: String,
    group: RowGroup,
    size: u64,
    is_incomplete: bool,
}

const MIN_SHOWN_BYTES: u64 = 100 * 1024 * 1024;

fn sort_stats(apps_stats: &mut [AppStats]) {
    apps_stats.sort_by(|a, b| {
        a.group
            .cmp(&b.group)
            .then_with(|| b.size.cmp(&a.size))
            .then_with(|| a.alias.cmp(&b.alias))
    });
}

fn is_large_enough(size: u64) -> bool {
    size >= MIN_SHOWN_BYTES
}

pub fn run() -> ExitCode {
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

// Builds one row, so the tests stay short.
#[cfg(test)]
fn row(alias: &'static str, group: RowGroup, size: u64) -> AppStats {
    AppStats {
        alias: alias.to_string(),
        group,
        size,
        is_incomplete: false,
    }
}

#[cfg(test)]
mod tests {

    use super::*;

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
}
