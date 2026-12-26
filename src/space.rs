use serde::Serialize;
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

const LIMIT: usize = 12;

#[derive(Serialize, Default)]
pub struct Scan {
    root: PathBuf,
    logical_bytes: u64,
    files: u64,
    skipped_links: u64,
    read_errors: u64,
    largest_entries: Vec<Entry>,
    largest_files: Vec<Entry>,
    created_last_week_bytes: u64,
    largest_recent_entries: Vec<Entry>,
}

#[derive(Serialize)]
struct Entry {
    path: PathBuf,
    logical_bytes: u64,
}

// Maintain a bounded descending list so a whole drive doesn't require a file index.
fn rank(list: &mut Vec<Entry>, bytes: u64, path: impl FnOnce() -> PathBuf) {
    if list.len() == LIMIT && list[LIMIT - 1].logical_bytes >= bytes {
        return;
    }
    let i = list.partition_point(|entry| entry.logical_bytes >= bytes);
    list.insert(
        i,
        Entry {
            path: path(),
            logical_bytes: bytes,
        },
    );
    list.truncate(LIMIT);
}

#[cfg(windows)]
fn is_link(m: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    m.file_attributes() & 0x400 != 0 // FILE_ATTRIBUTE_REPARSE_POINT, including junctions
}

#[cfg(not(windows))]
fn is_link(m: &fs::Metadata) -> bool {
    m.is_symlink()
}

pub fn scan(root: &Path) -> io::Result<Scan> {
    if is_link(&fs::symlink_metadata(root)?) {
        return Err(io::Error::other(
            "choose a directory directly, not a link or junction",
        ));
    }
    let mut scan = Scan {
        root: root.to_owned(),
        ..Scan::default()
    };
    let now = SystemTime::now();
    for item in fs::read_dir(root)? {
        let before = scan.logical_bytes;
        let recent_before = scan.created_last_week_bytes;
        let mut pending = Vec::new();
        let Ok(entry) = item else {
            scan.read_errors += 1;
            continue;
        };
        scan.visit(&entry, &mut pending, now);
        while let Some(dir) = pending.pop() {
            let Ok(entries) = fs::read_dir(&dir) else {
                scan.read_errors += 1;
                continue;
            };
            for item in entries {
                match item {
                    Ok(child) => scan.visit(&child, &mut pending, now),
                    Err(_) => scan.read_errors += 1,
                }
            }
        }
        let bytes = scan.logical_bytes - before;
        if bytes > 0 {
            rank(&mut scan.largest_entries, bytes, || entry.path());
        }
        let recent = scan.created_last_week_bytes - recent_before;
        if recent > 0 {
            rank(&mut scan.largest_recent_entries, recent, || entry.path());
        }
    }
    Ok(scan)
}

impl Scan {
    fn visit(&mut self, entry: &fs::DirEntry, pending: &mut Vec<PathBuf>, now: SystemTime) {
        let Ok(meta) = entry.metadata() else {
            self.read_errors += 1;
            return;
        };
        if is_link(&meta) {
            self.skipped_links += 1;
        } else if meta.is_dir() {
            pending.push(entry.path());
        } else if meta.is_file() {
            self.files += 1;
            self.logical_bytes += meta.len();
            if let Ok(created) = meta.created()
                && let Ok(age) = now.duration_since(created)
                && age < Duration::from_secs(7 * 86400)
            {
                self.created_last_week_bytes += meta.len();
            }
            rank(&mut self.largest_files, meta.len(), || entry.path());
        }
    }

    pub fn print(&self) {
        println!(
            "{} · {} files · {} logical",
            self.root.display(),
            self.files,
            size(self.logical_bytes)
        );
        println!(
            "Skipped {} links/reparse points · {} read errors",
            self.skipped_links, self.read_errors
        );
        println!(
            "Hard links, sparse and compressed files can make logical totals differ from disk use."
        );
        for (heading, rows) in [
            ("Largest immediate entries", &self.largest_entries),
            (
                "Largest files (also counted in directory totals)",
                &self.largest_files,
            ),
            (
                "Files created in the past 7 days by entry (current sizes, where dates are available)",
                &self.largest_recent_entries,
            ),
        ] {
            if rows.is_empty() {
                continue;
            }
            println!("\n{heading}");
            for row in rows {
                println!("{:>12}  {}", size(row.logical_bytes), row.path.display());
            }
        }
    }
}

fn size(n: u64) -> String {
    if n >= super::GIB {
        format!("{:.2} GiB", super::gib(n))
    } else if n >= 1 << 20 {
        format!("{:.1} MiB", n as f64 / 1048576.0)
    } else if n >= 1024 {
        format!("{:.1} KiB", n as f64 / 1024.0)
    } else {
        format!("{n} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranks_largest_first_and_caps_list() {
        let mut rows = vec![];
        for n in 1..=100 {
            rank(&mut rows, n, PathBuf::new);
        }
        assert_eq!(rows.len(), LIMIT);
        assert_eq!(rows[0].logical_bytes, 100);
        assert_eq!(rows[LIMIT - 1].logical_bytes, 89);
    }

    #[test]
    fn groups_nested_files_once_under_parent() -> io::Result<()> {
        let root = std::env::temp_dir().join(format!(
            "mummy-{}-{}",
            std::process::id(),
            chrono::Utc::now().timestamp_micros()
        ));
        fs::create_dir(&root)?;
        fs::create_dir(root.join("sub"))?;
        fs::write(root.join("sub/a"), "123")?;
        fs::write(root.join("sub/b"), "456")?;
        fs::write(root.join("c"), "12345")?;
        #[cfg(unix)]
        std::os::unix::fs::symlink(&root, root.join("sub/loop"))?;
        let result = scan(&root)?;
        fs::remove_dir_all(&root)?;
        assert_eq!(result.logical_bytes, 11);
        assert_eq!(result.files, 3);
        assert_eq!(result.largest_entries[0].logical_bytes, 6);
        assert_eq!(result.largest_files[0].logical_bytes, 5);
        #[cfg(unix)]
        assert_eq!(result.skipped_links, 1);
        Ok(())
    }
}
