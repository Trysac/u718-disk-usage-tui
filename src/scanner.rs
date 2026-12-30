use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Options controlling a directory scan.
#[derive(Debug, Clone, Copy, Default)]
pub struct ScanOptions {
    /// When true, do not cross filesystem boundaries on Unix.
    pub stay_on_filesystem: bool,
}

/// An issue encountered while scanning, such as a permission denied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanIssue {
    /// A directory could not be read due to permission denied.
    Denied(PathBuf),
}

impl std::fmt::Display for ScanIssue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Denied(path) => write!(f, "permission denied: {}", path.display()),
        }
    }
}

/// A directory node in the scan tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    /// The name of the directory (the last component of the path).
    pub name: String,
    /// The full path to the directory.
    pub path: PathBuf,
    /// Total apparent size in bytes of all files under this directory, counting hard links once.
    pub apparent_size: u64,
    /// Total number of files (not directories) under this directory, counting hard links once.
    pub file_count: u64,
    /// Subdirectories, sorted by apparent size descending, then by name ascending.
    pub children: Vec<Node>,
}

/// The result of a scan: the root node and any issues encountered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tree {
    /// The root directory node.
    pub root: Node,
    /// Issues encountered during the scan (e.g., permission denied).
    pub issues: Vec<ScanIssue>,
}

/// Scans a directory tree and returns a `Tree`.
///
/// # Errors
///
/// Returns an error if the root path does not exist, is not a directory, or cannot be read.
pub fn scan(root: &Path, options: ScanOptions) -> io::Result<Tree> {
    let metadata = fs::metadata(root)?;
    if !metadata.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "root is not a directory",
        ));
    }
    let root_dev = device_id(&metadata);
    let hardlinks = Mutex::new(HashSet::new());
    let issues = Mutex::new(Vec::new());
    let root_name = root
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let root_node = walk_dir(
        root,
        root_name.clone(),
        options,
        root_dev,
        &hardlinks,
        &issues,
    )?
    .unwrap_or_else(|| empty_node(root, root_name));
    Ok(Tree {
        root: root_node,
        issues: issues.into_inner().unwrap_or_default(),
    })
}

#[cfg(unix)]
fn device_id(metadata: &fs::Metadata) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    Some(metadata.dev())
}

#[cfg(not(unix))]
fn device_id(_metadata: &fs::Metadata) -> Option<u64> {
    None
}

#[cfg(unix)]
fn file_counts_once(metadata: &fs::Metadata, hardlinks: &Mutex<HashSet<(u64, u64)>>) -> bool {
    use std::os::unix::fs::MetadataExt;
    if metadata.nlink() > 1 {
        let mut set = hardlinks
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        set.insert((metadata.dev(), metadata.ino()))
    } else {
        true
    }
}

#[cfg(not(unix))]
fn file_counts_once(_metadata: &fs::Metadata, _hardlinks: &Mutex<HashSet<(u64, u64)>>) -> bool {
    true
}

fn record_denied(issues: &Mutex<Vec<ScanIssue>>, path: PathBuf) {
    issues
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .push(ScanIssue::Denied(path));
}

fn empty_node(path: &Path, name: String) -> Node {
    Node {
        name,
        path: path.to_path_buf(),
        apparent_size: 0,
        file_count: 0,
        children: Vec::new(),
    }
}

fn collect_entries(
    path: &Path,
    listing: fs::ReadDir,
    options: ScanOptions,
    root_dev: Option<u64>,
    hardlinks: &Mutex<HashSet<(u64, u64)>>,
    issues: &Mutex<Vec<ScanIssue>>,
) -> (u64, u64, Vec<(PathBuf, String)>) {
    let mut size_sum = 0u64;
    let mut file_count = 0u64;
    let mut subdirs: Vec<(PathBuf, String)> = Vec::new();

    for entry in listing {
        let entry = match entry {
            Ok(entry) => entry,
            Err(err) if err.kind() == io::ErrorKind::PermissionDenied => {
                record_denied(issues, path.to_path_buf());
                continue;
            }
            Err(_) => continue,
        };
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(err) if err.kind() == io::ErrorKind::PermissionDenied => {
                record_denied(issues, entry.path());
                continue;
            }
            Err(_) => continue,
        };
        if file_type.is_symlink() {
            continue;
        }
        let metadata = match entry.metadata() {
            Ok(metadata) => metadata,
            Err(err) if err.kind() == io::ErrorKind::PermissionDenied => {
                record_denied(issues, entry.path());
                continue;
            }
            Err(_) => continue,
        };
        if file_type.is_dir() {
            if options.stay_on_filesystem
                && let (Some(root), Some(dev)) = (root_dev, device_id(&metadata))
                && root != dev
            {
                continue;
            }
            let child_name = entry.file_name().to_string_lossy().into_owned();
            subdirs.push((entry.path(), child_name));
        } else if file_type.is_file() && file_counts_once(&metadata, hardlinks) {
            size_sum += metadata.len();
            file_count += 1;
        }
    }
    (size_sum, file_count, subdirs)
}

fn walk_dir(
    path: &Path,
    name: String,
    options: ScanOptions,
    root_dev: Option<u64>,
    hardlinks: &Mutex<HashSet<(u64, u64)>>,
    issues: &Mutex<Vec<ScanIssue>>,
) -> io::Result<Option<Node>> {
    let listing = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::PermissionDenied => {
            record_denied(issues, path.to_path_buf());
            return Ok(None);
        }
        Err(err) => return Err(err),
    };

    let (mut size_sum, mut file_count, subdirs) =
        collect_entries(path, listing, options, root_dev, hardlinks, issues);

    let scanned_children: Vec<Node> = if subdirs.is_empty() {
        Vec::new()
    } else if subdirs.len() == 1 {
        subdirs
            .into_iter()
            .filter_map(|(child_path, child_name)| {
                walk_dir(
                    &child_path,
                    child_name,
                    options,
                    root_dev,
                    hardlinks,
                    issues,
                )
                .ok()
                .flatten()
            })
            .collect()
    } else {
        std::thread::scope(|scope| {
            let handles: Vec<_> = subdirs
                .into_iter()
                .map(|(child_path, child_name)| {
                    scope.spawn(move || {
                        walk_dir(
                            &child_path,
                            child_name,
                            options,
                            root_dev,
                            hardlinks,
                            issues,
                        )
                        .ok()
                        .flatten()
                    })
                })
                .collect();
            handles
                .into_iter()
                .filter_map(|handle| handle.join().ok().flatten())
                .collect()
        })
    };

    let mut children = Vec::with_capacity(scanned_children.len());
    for child in scanned_children {
        size_sum += child.apparent_size;
        file_count += child.file_count;
        children.push(child);
    }

    children.sort_by(|a, b| {
        b.apparent_size
            .cmp(&a.apparent_size)
            .then_with(|| a.name.cmp(&b.name))
    });

    Ok(Some(Node {
        name,
        path: path.to_path_buf(),
        apparent_size: size_sum,
        file_count,
        children,
    }))
}
