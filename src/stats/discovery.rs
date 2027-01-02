//! Decides which unknown folders to show

use std::fs;
use std::path::{Path, PathBuf};

pub fn list_dir(path: &Path) -> std::io::Result<Vec<PathBuf>> {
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

pub fn is_apple_cache(path: &Path) -> bool {
    let Some(folder_name) = path.file_name() else {
        return false;
    };
    folder_name.to_string_lossy().starts_with("com.apple.")
}

pub fn contains_known_app(known_paths: &[PathBuf], path: &Path) -> bool {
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
}
