//! Decides which unknown folders to show

use std::collections::HashSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::apps::KNOWN_APPS;
use crate::disk::measure_dir;
use crate::stats::{CacheGroup, CacheUsage, is_large_enough};

pub fn collect(home_dir: &Path) -> (Vec<CacheUsage>, usize) {
    let cache_roots: [PathBuf; 2] = [home_dir.join("Library/Caches"), home_dir.join(".cache")];
    let mut known_app_paths: Vec<PathBuf> = vec![];
    let mut caches = vec![];
    let mut total_unread_dir_count = 0;

    for app in KNOWN_APPS {
        for path in app.paths {
            let joined = home_dir.join(path);
            known_app_paths.push(joined);
        }
    }

    for cache_root in cache_roots {
        let result = list_subdirs(&cache_root);
        match result {
            Ok(cache_dirs) => {
                for cache_dir in cache_dirs {
                    if is_apple_cache(&cache_dir) {
                        continue;
                    }
                    if contains_known_app(&known_app_paths, &cache_dir) {
                        continue;
                    }

                    let mut seen_files = HashSet::new();
                    let usage = measure_dir(&cache_dir, &mut seen_files);
                    let cache_size = usage.size;
                    total_unread_dir_count += usage.unread_dir_count;

                    if !is_large_enough(cache_size) {
                        continue;
                    }

                    let Some(alias) = cache_dir.file_name() else {
                        continue;
                    };

                    let alias = alias.to_string_lossy().into_owned();

                    caches.push(CacheUsage {
                        alias,
                        group: CacheGroup::Discovered,
                        size: cache_size,
                        is_incomplete: usage.unread_dir_count > 0,
                    });
                }
            }
            Err(err) if err.kind() == ErrorKind::NotFound => {}
            Err(_) => {
                total_unread_dir_count += 1;
                continue;
            }
        }
    }

    (caches, total_unread_dir_count)
}

fn list_subdirs(path: &Path) -> std::io::Result<Vec<PathBuf>> {
    let entries = fs::read_dir(path)?;
    let mut subdirs: Vec<PathBuf> = vec![];

    for entry in entries {
        let entry = entry?;
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            subdirs.push(entry.path());
        }
    }

    Ok(subdirs)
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

#[cfg(test)]
mod tests {

    use super::*;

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
        let known_app_paths = &[PathBuf::from("/Users/test/Library/Caches/pip")];
        let path = Path::new("/Users/test/Library/Caches/pip");

        assert!(contains_known_app(known_app_paths, path));
    }

    #[test]
    fn folder_containing_known_path_is_known() {
        // prepare: a list with ".../pip" first, then ".../Google/Chrome"
        // check: ".../Google" gives true, so every path in the list is checked
        let known_app_paths = &[
            PathBuf::from("/Users/test/Library/Caches/pip"),
            PathBuf::from("/Users/test/Library/Caches/Google/Chrome"),
        ];
        let path = Path::new("/Users/test/Library/Caches/Google");

        assert!(contains_known_app(known_app_paths, path));
    }

    #[test]
    fn folder_with_similar_name_is_not_known() {
        // prepare: a list with ".../pip"
        // check: ".../pip-tools" gives false, whole names are compared, not text
        let known_app_paths = &[PathBuf::from("/Users/test/Library/Caches/pip")];
        let path = Path::new("/Users/test/Library/Caches/pip-tools");

        assert!(!contains_known_app(known_app_paths, path));
    }

    #[test]
    fn unrelated_folder_is_not_known() {
        // prepare: a list with ".../pip" and ".../Google/Chrome"
        // check: ".../typescript" gives false
        let known_app_paths = &[
            PathBuf::from("/Users/test/Library/Caches/pip"),
            PathBuf::from("/Users/test/Library/Caches/Google/Chrome"),
        ];
        let path = Path::new("/Users/test/Library/Caches/typescript");

        assert!(!contains_known_app(known_app_paths, path));
    }

    #[test]
    fn nothing_is_known_with_empty_list() {
        // call and check: an empty list, &[], gives false for any folder
        let known_app_paths = &[];
        let path = Path::new("/Users/test/Library/Caches/typescript");

        assert!(!contains_known_app(known_app_paths, path));
    }
}
