//! The stats command: collects, filters and sorts the rows

use std::{collections::HashSet, env, fs, path::Path, process::ExitCode};

use crate::{
    apps::{KNOWN_APPS, SafetyGroup},
    disk::measure_dir,
};

mod discovery;
mod table;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum CacheGroup {
    KnownApp(SafetyGroup),
    Discovered,
}

impl CacheGroup {
    fn label(self) -> &'static str {
        match self {
            CacheGroup::KnownApp(group) => group.label(),
            CacheGroup::Discovered => "Other caches found (not recognized)",
        }
    }
}

#[derive(Debug, PartialEq)]
struct CacheUsage {
    alias: String,
    group: CacheGroup,
    size: u64,
    is_incomplete: bool,
}

#[derive(Debug, PartialEq)]
struct ScanResult {
    caches: Vec<CacheUsage>,
    small_app_count: usize,
    total_unread_dir_count: usize,
}

const MIN_SHOWN_BYTES: u64 = 100 * 1024 * 1024;

fn sort_caches(caches: &mut [CacheUsage]) {
    caches.sort_by(|a, b| {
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
    let mut scan_result = ScanResult {
        caches: vec![],
        small_app_count: 0,
        total_unread_dir_count: 0,
    };

    for app in KNOWN_APPS {
        let mut existing_dirs = vec![];
        let mut app_size = 0;
        let mut app_unread_dir_count = 0;
        let mut seen_files = HashSet::new();

        for relative_path in app.paths {
            let path = home_dir.join(relative_path);
            if let Ok(metadata) = fs::symlink_metadata(&path)
                && metadata.is_dir()
            {
                existing_dirs.push(path);
            }
        }

        if existing_dirs.is_empty() {
            continue;
        }

        for dir in existing_dirs {
            let usage = measure_dir(&dir, &mut seen_files);
            app_size += usage.size;
            scan_result.total_unread_dir_count += usage.unread_dir_count;
            app_unread_dir_count += usage.unread_dir_count;
        }

        if !is_large_enough(app_size) {
            scan_result.small_app_count += 1;
            continue;
        }

        scan_result.caches.push(CacheUsage {
            alias: app.alias.to_string(),
            group: CacheGroup::KnownApp(app.group),
            size: app_size,
            is_incomplete: app_unread_dir_count > 0,
        });
    }

    scan_result
}

fn collect(home_dir: &Path) -> ScanResult {
    let (caches, unread_dir_count) = discovery::collect(home_dir);
    let mut scan_result = collect_known_apps(home_dir);

    scan_result.caches.extend(caches);
    scan_result.total_unread_dir_count += unread_dir_count;

    scan_result
}

pub fn run() -> ExitCode {
    let Some(home_dir) = env::home_dir() else {
        eprintln!("Error: home directory cannot be detected");
        return ExitCode::FAILURE;
    };

    let mut scan_result = collect(&home_dir);

    sort_caches(&mut scan_result.caches);

    table::print(
        &scan_result.caches,
        scan_result.small_app_count,
        scan_result.total_unread_dir_count,
    );

    ExitCode::SUCCESS
}

// Builds one CacheUsage, so the tests stay short.
#[cfg(test)]
fn cache_usage(alias: &'static str, group: CacheGroup, size: u64) -> CacheUsage {
    CacheUsage {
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
        // call: sort_caches
        // check: the safe alias comes first
        let mut caches = [
            cache_usage("app1", CacheGroup::KnownApp(SafetyGroup::Review), 1_000_000),
            cache_usage("app2", CacheGroup::KnownApp(SafetyGroup::Review), 150_000),
            cache_usage("spotify", CacheGroup::KnownApp(SafetyGroup::Safe), 120_000),
            cache_usage("google", CacheGroup::KnownApp(SafetyGroup::Safe), 170_000),
            cache_usage("some_app1", CacheGroup::Discovered, 100_000),
        ];

        sort_caches(&mut caches);
        let groups: Vec<CacheGroup> = caches.iter().map(|s| s.group).collect();
        assert_eq!(
            groups,
            [
                CacheGroup::KnownApp(SafetyGroup::Safe),
                CacheGroup::KnownApp(SafetyGroup::Safe),
                CacheGroup::KnownApp(SafetyGroup::Review),
                CacheGroup::KnownApp(SafetyGroup::Review),
                CacheGroup::Discovered,
            ]
        );
    }

    #[test]
    fn sorts_discovered_after_known_apps() {
        // prepare: a large discovered row first, then a small review row and a small safe row
        // call: sort_caches
        // check: the groups are in the order safe, review, discovered
        let mut caches = [
            cache_usage("some_app1", CacheGroup::Discovered, 1_100_000),
            cache_usage(
                "podman",
                CacheGroup::KnownApp(SafetyGroup::Review),
                1_000_000,
            ),
            cache_usage("spotify", CacheGroup::KnownApp(SafetyGroup::Safe), 120_000),
        ];

        sort_caches(&mut caches);
        let groups: Vec<CacheGroup> = caches.iter().map(|s| s.group).collect();
        assert_eq!(
            groups,
            [
                CacheGroup::KnownApp(SafetyGroup::Safe),
                CacheGroup::KnownApp(SafetyGroup::Review),
                CacheGroup::Discovered,
            ]
        );
    }

    #[test]
    fn sorts_larger_sizes_first() {
        // prepare: safe rows with different sizes, in the wrong order
        // call: sort_caches
        // check: aliases go from the largest size to the smallest
        let mut caches = [
            cache_usage("app1", CacheGroup::KnownApp(SafetyGroup::Safe), 900_000),
            cache_usage("app2", CacheGroup::KnownApp(SafetyGroup::Safe), 100_000),
            cache_usage("spotify", CacheGroup::KnownApp(SafetyGroup::Safe), 120_000),
            cache_usage("google", CacheGroup::KnownApp(SafetyGroup::Safe), 1_070_000),
        ];

        sort_caches(&mut caches);

        let sizes: Vec<u64> = caches.iter().map(|s| s.size).collect();

        assert_eq!(sizes, [1_070_000, 900_000, 120_000, 100_000]);
    }

    #[test]
    fn sorts_equal_sizes_by_alias() {
        // prepare: two safe rows with the same size, aliases in the wrong order
        // call: sort_caches
        // check: aliases go from A to Z
        let mut caches = [
            cache_usage("spotify", CacheGroup::KnownApp(SafetyGroup::Safe), 100_000),
            cache_usage("app1", CacheGroup::KnownApp(SafetyGroup::Safe), 100_000),
            cache_usage("bapp", CacheGroup::KnownApp(SafetyGroup::Safe), 100_000),
            cache_usage("google", CacheGroup::KnownApp(SafetyGroup::Safe), 1_070_000),
        ];

        sort_caches(&mut caches);

        let aliases: Vec<&str> = caches.iter().map(|s| s.alias.as_str()).collect();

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
