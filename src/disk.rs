//! Measures folders

use std::collections::HashSet;
use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

#[derive(Debug, PartialEq)]
pub struct DirUsage {
    pub size: u64,
    pub unread_dirs: usize,
}

pub fn measure_dir(path: &Path, seen: &mut HashSet<(u64, u64)>) -> DirUsage {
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

#[cfg(test)]
mod tests {
    use super::*;

    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::fs::symlink;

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
