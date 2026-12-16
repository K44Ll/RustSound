//! Audio cache housekeeping.
//!
//! Downloads are disposable: the cache is bounded, and the oldest files are
//! removed before a new download so the disk never grows without limit.

use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

/// Upper bound for the audio cache, in bytes (512 MiB).
pub const CACHE_LIMIT_BYTES: u64 = 512 * 1024 * 1024;

/// Removes the oldest files in `dir` until their total size is at most
/// `max_bytes`.
///
/// "Oldest" is by modification time; ties are broken by path so the result is
/// deterministic. Returns how many bytes were removed. A missing directory is
/// treated as an empty cache, and sub-directories are left alone.
///
/// # Errors
/// Propagates I/O errors other than a file disappearing during eviction.
pub fn evict_cache(dir: &Path, max_bytes: u64) -> io::Result<u64> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(err) => return Err(err),
    };

    let mut files: Vec<(SystemTime, PathBuf, u64)> = Vec::new();
    let mut total = 0_u64;
    for entry in entries {
        let entry = entry?;
        let metadata = entry.metadata()?;
        if !metadata.is_file() {
            continue;
        }
        let size = metadata.len();
        total = total.saturating_add(size);
        let modified = metadata.modified().unwrap_or(UNIX_EPOCH);
        files.push((modified, entry.path(), size));
    }

    files.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    let mut freed = 0_u64;
    for (_, path, size) in files {
        if total <= max_bytes {
            break;
        }
        match fs::remove_file(&path) {
            Ok(()) => {}
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(err),
        }
        total = total.saturating_sub(size);
        freed = freed.saturating_add(size);
    }
    Ok(freed)
}

#[cfg(test)]
mod tests {
    use std::{fs::FileTimes, time::Duration};

    use super::*;

    fn write_with_age(dir: &Path, name: &str, size: usize, age_secs: u64) -> PathBuf {
        let path = dir.join(name);
        fs::write(&path, vec![0_u8; size]).unwrap();
        let modified = SystemTime::now() - Duration::from_secs(age_secs);
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_times(FileTimes::new().set_modified(modified))
            .unwrap();
        path
    }

    #[test]
    fn missing_directory_is_an_empty_cache() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(evict_cache(&dir.path().join("absent"), 10).unwrap(), 0);
    }

    #[test]
    fn keeps_everything_under_the_limit() {
        let dir = tempfile::tempdir().unwrap();
        let a = write_with_age(dir.path(), "a.m4a", 10, 100);
        let b = write_with_age(dir.path(), "b.m4a", 10, 50);
        assert_eq!(evict_cache(dir.path(), 100).unwrap(), 0);
        assert!(a.exists() && b.exists());
    }

    #[test]
    fn exact_limit_evicts_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let a = write_with_age(dir.path(), "a.m4a", 10, 100);
        let b = write_with_age(dir.path(), "b.m4a", 30, 50);
        assert_eq!(evict_cache(dir.path(), 40).unwrap(), 0);
        assert!(a.exists() && b.exists());
    }

    #[test]
    fn evicts_oldest_files_first() {
        let dir = tempfile::tempdir().unwrap();
        let old = write_with_age(dir.path(), "old.m4a", 40, 300);
        let mid = write_with_age(dir.path(), "mid.m4a", 30, 200);
        let new = write_with_age(dir.path(), "new.m4a", 20, 100);
        assert_eq!(evict_cache(dir.path(), 50).unwrap(), 40);
        assert!(!old.exists());
        assert!(mid.exists() && new.exists());
    }

    #[test]
    fn zero_limit_clears_all_files() {
        let dir = tempfile::tempdir().unwrap();
        write_with_age(dir.path(), "a.m4a", 40, 300);
        write_with_age(dir.path(), "b.m4a", 30, 200);
        write_with_age(dir.path(), "c.m4a", 20, 100);
        assert_eq!(evict_cache(dir.path(), 0).unwrap(), 90);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn leaves_subdirectories_alone() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("nested")).unwrap();
        let file = write_with_age(dir.path(), "a.m4a", 10, 100);
        assert_eq!(evict_cache(dir.path(), 0).unwrap(), 10);
        assert!(!file.exists());
        assert!(dir.path().join("nested").is_dir());
    }
}
