//! Calculates the layout and prints the rows

use crate::{
    apps::SafetyGroup,
    format::format_size,
    stats::{CacheGroup, CacheUsage},
};

const MIN_BAR_WIDTH: usize = 1;
const MAX_BAR_WIDTH: usize = 30;
const MIN_ALIAS_WIDTH: usize = 5;

#[derive(Debug)]
struct Summary {
    total_size: u64,
    alias_width: usize,
    largest_size: u64,
}

pub fn print(caches: &[CacheUsage], small_app_count: usize, total_unread_dir_count: usize) {
    let summary = build_summary(caches);
    let formatted_total_size = format_size(summary.total_size);
    let alias_width = summary.alias_width;
    let is_empty = caches.is_empty();
    let has_notes = small_app_count > 0 || total_unread_dir_count > 0;

    if is_empty {
        println!("No large caches found");
        if has_notes {
            println!();
        }
    }

    print_group(caches, CacheGroup::KnownApp(SafetyGroup::Safe), &summary);
    print_group(caches, CacheGroup::KnownApp(SafetyGroup::Review), &summary);
    print_group(caches, CacheGroup::Discovered, &summary);

    if small_app_count > 0 {
        let word = if small_app_count == 1 { "app" } else { "apps" };
        println!("{small_app_count} {word} under 100 MiB not shown");
    }

    let has_incomplete = caches.iter().any(|s| s.is_incomplete);

    if let Some(text) = format_unread_dirs(total_unread_dir_count, has_incomplete) {
        println!("{text}");
    }

    if !is_empty {
        if has_notes {
            println!();
        }
        println!("  {:<alias_width$} {:>12}", "Total", formatted_total_size);
    }
}

fn percentage(size: u64, total: u64) -> f64 {
    if total == 0 {
        return 0.0;
    }
    100.0 * (size as f64 / total as f64)
}

fn bar_width(size: u64, largest: u64) -> usize {
    if largest == 0 || size == 0 {
        return 0;
    }

    let ratio = size as f64 / largest as f64;
    let bar_length = ratio * MAX_BAR_WIDTH as f64;

    MIN_BAR_WIDTH.max(bar_length as usize)
}

fn print_group(caches: &[CacheUsage], group: CacheGroup, summary: &Summary) {
    let group_caches: Vec<&CacheUsage> = filter_by_group(caches, group);

    if group_caches.is_empty() {
        return;
    }

    let alias_width = summary.alias_width;

    println!("{}", group.label());
    for cache in group_caches {
        let length = bar_width(cache.size, summary.largest_size);
        let bar = "▇".repeat(length);
        let mark = if cache.is_incomplete { "* " } else { "" };
        let size = format!("{mark}{}", format_size(cache.size));

        println!(
            "  {:<alias_width$} {:>12}   {:<30} {:>6.1}%",
            cache.alias,
            size,
            bar,
            percentage(cache.size, summary.total_size)
        );
    }
    println!();
}

fn filter_by_group(caches: &[CacheUsage], group: CacheGroup) -> Vec<&CacheUsage> {
    caches.iter().filter(|s| s.group == group).collect()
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

fn total_size(caches: &[CacheUsage]) -> u64 {
    caches.iter().map(|s| s.size).sum()
}

fn largest_size(caches: &[CacheUsage]) -> u64 {
    caches.iter().map(|s| s.size).max().unwrap_or(0)
}

fn longest_alias_length(caches: &[CacheUsage]) -> usize {
    caches
        .iter()
        .map(|s| s.alias.chars().count())
        .max()
        .unwrap_or(0)
}

fn build_summary(caches: &[CacheUsage]) -> Summary {
    Summary {
        total_size: total_size(caches),
        largest_size: largest_size(caches),
        alias_width: MIN_ALIAS_WIDTH.max(longest_alias_length(caches)),
    }
}

#[cfg(test)]
mod tests {

    use crate::{
        apps::SafetyGroup,
        stats::{CacheGroup, cache_usage},
    };

    use super::*;

    #[test]
    fn filters_rows_by_group() {
        // prepare: two safe rows and one review row
        // call: filter_by_group with SafetyGroup::Safe
        // check: only the two safe aliases are returned
        let caches: &[CacheUsage] = &[
            cache_usage(
                "spotify",
                CacheGroup::KnownApp(SafetyGroup::Safe),
                120_000_000,
            ),
            cache_usage(
                "google",
                CacheGroup::KnownApp(SafetyGroup::Safe),
                110_000_000,
            ),
            cache_usage(
                "app1",
                CacheGroup::KnownApp(SafetyGroup::Review),
                1_000_000_000,
            ),
        ];

        let result = filter_by_group(caches, CacheGroup::KnownApp(SafetyGroup::Safe));

        assert_eq!(result, [&caches[0], &caches[1]]);
    }

    #[test]
    fn filter_returns_nothing_for_empty_group() {
        // prepare: only safe rows
        // call: filter_by_group with SafetyGroup::Review
        // check: the result is empty
        let caches: &[CacheUsage] = &[cache_usage(
            "spotify",
            CacheGroup::KnownApp(SafetyGroup::Safe),
            1_000_000_000,
        )];

        let result = filter_by_group(caches, CacheGroup::KnownApp(SafetyGroup::Review));

        assert!(result.is_empty());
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
    fn total_adds_up_all_sizes() {
        // prepare: rows from both groups
        // call and check: total_size returns the sum
        let caches: &[CacheUsage] = &[
            cache_usage("spotify", CacheGroup::KnownApp(SafetyGroup::Safe), 120_000),
            cache_usage("google", CacheGroup::KnownApp(SafetyGroup::Safe), 100_000),
            cache_usage("big", CacheGroup::KnownApp(SafetyGroup::Review), 1_000_000),
        ];

        let total = total_size(caches);

        assert_eq!(total, 1_220_000);
    }

    #[test]
    fn total_of_no_rows_is_zero() {
        // call and check: total_size of an empty list, &[]
        let total = total_size(&[]);

        assert_eq!(total, 0);
    }

    #[test]
    fn largest_size_is_found_in_any_position() {
        // prepare: rows from both groups, with the largest one in the middle
        // call: largest_size
        // check: the result is the size of the middle row
        let caches: &[CacheUsage] = &[
            cache_usage("spotify", CacheGroup::KnownApp(SafetyGroup::Safe), 120_000),
            cache_usage(
                "podman",
                CacheGroup::KnownApp(SafetyGroup::Review),
                1_000_000,
            ),
            cache_usage("google", CacheGroup::KnownApp(SafetyGroup::Safe), 100_000),
        ];
        let largest = largest_size(caches);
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
        let caches: &[CacheUsage] = &[
            cache_usage("spotify", CacheGroup::KnownApp(SafetyGroup::Safe), 120_000),
            cache_usage(
                "podman-large-name",
                CacheGroup::KnownApp(SafetyGroup::Review),
                50_000,
            ),
            cache_usage("google", CacheGroup::KnownApp(SafetyGroup::Safe), 100_000),
        ];
        let longest = longest_alias_length(caches);
        assert_eq!(longest, 17);
    }

    #[test]
    fn longest_alias_length_of_no_rows_is_zero() {
        // call and check: longest_alias_length of an empty list, &[]
        let longest = longest_alias_length(&[]);
        assert_eq!(longest, 0);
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
    fn summary_uses_minimum_alias_width() {
        // prepare: one row with the short alias "uv"
        // call: build_summary
        // check: alias_width is 5, the length of "Total"
        let caches: &[CacheUsage] = &[
            cache_usage("uv", CacheGroup::KnownApp(SafetyGroup::Safe), 120_000),
            cache_usage("npm", CacheGroup::KnownApp(SafetyGroup::Safe), 180_000),
        ];
        let summary = build_summary(caches);

        assert_eq!(summary.alias_width, 5);
        assert_eq!(summary.total_size, 300_000);
        assert_eq!(summary.largest_size, 180_000);
    }
}
