//! The stats command: collects, filters and sorts the rows

use std::{collections::HashSet, env, fs, path::Path, process::ExitCode};

use crate::{
    apps::{KNOWN_APPS, SafetyGroup},
    disk::measure_dir,
};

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

#[derive(Debug, PartialEq)]
struct ScanResult {
    apps_stats: Vec<AppStats>,
    small_apps_count: usize,
    unread_dirs_count: usize,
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

fn collect_known_apps(home_dir: &Path) -> ScanResult {
    let mut result = ScanResult {
        apps_stats: vec![],
        small_apps_count: 0,
        unread_dirs_count: 0,
    };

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
            result.unread_dirs_count += usage.unread_dirs;
            app_unread_dirs += usage.unread_dirs;
        }

        if !is_large_enough(app_size) {
            result.small_apps_count += 1;
            continue;
        }

        result.apps_stats.push(AppStats {
            alias: app.alias.to_string(),
            group: RowGroup::KnownApp(app.group),
            size: app_size,
            is_incomplete: app_unread_dirs > 0,
        });
    }

    result
}

fn collect(home_dir: &Path) -> ScanResult {
    let (apps_stats, unread_dirs_count) = discovery::collect(home_dir);
    let mut scan_result = collect_known_apps(home_dir);

    scan_result.apps_stats.extend(apps_stats);
    scan_result.unread_dirs_count += unread_dirs_count;

    scan_result
}

pub fn run() -> ExitCode {
    let Some(home_dir) = env::home_dir() else {
        eprintln!("Error: home directory cannot be detected");
        return ExitCode::FAILURE;
    };

    let mut scan_result = collect(&home_dir);

    sort_stats(&mut scan_result.apps_stats);

    table::print(
        &scan_result.apps_stats,
        scan_result.small_apps_count,
        scan_result.unread_dirs_count,
    );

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
