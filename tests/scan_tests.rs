use disk_usage_tui::{ScanOptions, scan};
use std::fs;
use tempfile::TempDir;

#[test]
fn scan_returns_tree_with_sizes_and_order() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    fs::create_dir(root.join("sub1")).unwrap();
    fs::create_dir(root.join("sub2")).unwrap();
    fs::create_dir(root.join("sub1/subsub")).unwrap();
    fs::write(root.join("sub1/subsub/file1.txt"), b"12345").unwrap(); // 5 bytes
    fs::write(root.join("sub1/file2.txt"), b"1234567890").unwrap(); // 10 bytes
    fs::write(root.join("sub2/file3.txt"), b"123").unwrap(); // 3 bytes
    fs::write(root.join("file4.txt"), b"1").unwrap(); // 1 byte

    let tree = scan(root, ScanOptions::default()).unwrap();
    assert_eq!(tree.issues, vec![]);
    let root_node = &tree.root;
    assert_eq!(root_node.apparent_size, 5 + 10 + 3 + 1);
    assert_eq!(root_node.file_count, 4);
    assert_eq!(root_node.children.len(), 2);
    // Children sorted by size descending, then name: sub1 (size=15) > sub2 (size=3)
    assert_eq!(root_node.children[0].name, "sub1");
    assert_eq!(root_node.children[0].apparent_size, 15);
    assert_eq!(root_node.children[0].file_count, 2);
    assert_eq!(root_node.children[1].name, "sub2");
    assert_eq!(root_node.children[1].apparent_size, 3);
    // sub1 children: subsub (size=5) and file2 is file, not child; so sub1.children should contain subsub
    let sub1 = &root_node.children[0];
    assert_eq!(sub1.children.len(), 1);
    assert_eq!(sub1.children[0].name, "subsub");
    assert_eq!(sub1.children[0].apparent_size, 5);
}

#[cfg(unix)]
#[test]
fn hard_links_count_once_and_symbolic_links_are_not_followed() {
    use std::os::unix::fs::symlink;

    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let file = root.join("file.txt");
    fs::write(&file, b"hello").unwrap();
    let hard = root.join("hard.txt");
    fs::hard_link(&file, &hard).unwrap();
    let sym = root.join("sym.txt");
    symlink(&file, &sym).unwrap();

    let tree = scan(root, ScanOptions::default()).unwrap();
    assert_eq!(tree.issues, vec![]);
    let root_node = &tree.root;
    assert_eq!(root_node.apparent_size, 5);
    assert_eq!(root_node.file_count, 1);
    // Only one file counted, no children for symlink as it's not a directory
    assert_eq!(root_node.children, []);
}

#[cfg(unix)]
#[test]
fn permission_denied_records_issue_and_continues() {
    use disk_usage_tui::ScanIssue;
    use std::os::unix::fs::PermissionsExt;

    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let denied_dir = root.join("denied");
    fs::create_dir(&denied_dir).unwrap();
    fs::write(denied_dir.join("file.txt"), b"data").unwrap();
    let mut perms = fs::metadata(&denied_dir).unwrap().permissions();
    perms.set_mode(0o000);
    fs::set_permissions(&denied_dir, perms).unwrap();

    let tree = scan(root, ScanOptions::default()).unwrap();
    assert!(
        tree.issues
            .iter()
            .any(|issue| matches!(issue, ScanIssue::Denied(path) if path == &denied_dir))
    );
    // The denied directory is not included; root should have no children and size 0
    assert_eq!(tree.root.children, []);
    assert_eq!(tree.root.apparent_size, 0);
    assert_eq!(tree.root.file_count, 0);
}

#[test]
fn scan_sorts_ties_by_name() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    fs::create_dir(root.join("beta")).unwrap();
    fs::create_dir(root.join("alpha")).unwrap();
    fs::write(root.join("beta/b.txt"), b"12345").unwrap();
    fs::write(root.join("alpha/a.txt"), b"67890").unwrap();
    fs::write(root.join("top.txt"), b"xy").unwrap();

    let tree = scan(root, ScanOptions::default()).unwrap();
    assert_eq!(tree.issues, []);
    assert_eq!(tree.root.apparent_size, 12);
    assert_eq!(tree.root.file_count, 3);
    assert_eq!(tree.root.children.len(), 2);
    assert_eq!(tree.root.children[0].name, "alpha");
    assert_eq!(tree.root.children[1].name, "beta");
}

#[test]
fn scan_stay_on_filesystem_scans_same_device() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    fs::create_dir(root.join("sub")).unwrap();
    fs::write(root.join("sub/a.txt"), b"abc").unwrap();

    let options = ScanOptions {
        stay_on_filesystem: true,
    };
    let tree = scan(root, options).unwrap();
    assert_eq!(tree.issues, []);
    assert_eq!(tree.root.apparent_size, 3);
    assert_eq!(tree.root.file_count, 1);
    assert_eq!(tree.root.children.len(), 1);
    assert_eq!(tree.root.children[0].name, "sub");
}

#[test]
fn scan_wide_tree_aggregates_children() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    for i in 0..8u64 {
        let dir = root.join(format!("dir-{i}"));
        fs::create_dir(&dir).unwrap();
        fs::write(
            dir.join("data.bin"),
            vec![0u8; usize::try_from(i + 1).unwrap()],
        )
        .unwrap();
    }
    let tree = scan(root, ScanOptions::default()).unwrap();
    assert_eq!(tree.issues, vec![]);
    assert_eq!(tree.root.apparent_size, (1..=8).sum::<u64>());
    assert_eq!(tree.root.file_count, 8);
    assert_eq!(tree.root.children.len(), 8);
    assert_eq!(tree.root.children[0].name, "dir-7");
    assert_eq!(tree.root.children[7].name, "dir-0");
}

#[cfg(unix)]
#[test]
fn unreadable_entry_is_skipped_and_scan_continues() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    fs::write(root.join("visible.txt"), b"hello").unwrap();
    let weird = root.join("weird");
    fs::create_dir(&weird).unwrap();
    fs::write(weird.join("hidden.txt"), b"data").unwrap();
    let mut perms = fs::metadata(&weird).unwrap().permissions();
    perms.set_mode(0o444);
    fs::set_permissions(&weird, perms).unwrap();

    let result = scan(root, ScanOptions::default());
    let mut restore = fs::metadata(&weird).unwrap().permissions();
    restore.set_mode(0o755);
    fs::set_permissions(&weird, restore).unwrap();

    let tree = result.unwrap();
    assert_eq!(tree.root.apparent_size, 5);
    assert_eq!(tree.root.file_count, 1);
    assert!(tree.issues.iter().any(
        |issue| matches!(issue, disk_usage_tui::ScanIssue::Denied(path) if path.starts_with(&weird))
    ));
}

#[test]
fn wide_nested_tree_counts_every_file() {
    let tmp = TempDir::new().unwrap();
    for outer in 0..40 {
        for inner in 0..10 {
            let dir = tmp.path().join(format!("d{outer}/s{inner}"));
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("f.bin"), b"abc").unwrap();
        }
    }

    let tree = scan(tmp.path(), ScanOptions::default()).unwrap();
    assert_eq!(tree.issues, vec![]);
    assert_eq!(tree.root.file_count, 400);
    assert_eq!(tree.root.apparent_size, 1200);
    assert_eq!(tree.root.children.len(), 40);
}

#[test]
fn denied_issue_displays_its_path() {
    let issue = disk_usage_tui::ScanIssue::Denied(std::path::PathBuf::from("/secret"));
    assert_eq!(issue.to_string(), "permission denied: /secret");
}

#[test]
fn scan_rejects_non_directory_and_missing_root() {
    let tmp = TempDir::new().unwrap();
    let file = tmp.path().join("file.txt");
    fs::write(&file, b"x").unwrap();

    let error = scan(&file, ScanOptions::default()).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);

    let missing = tmp.path().join("missing");
    let error = scan(&missing, ScanOptions::default()).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
}
