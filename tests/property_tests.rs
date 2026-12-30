use disk_usage_tui::{ScanOptions, scan};

use proptest::prelude::*;
use std::fs;
use tempfile::TempDir;

#[derive(Debug, Clone)]
enum FsNode {
    File(u64),
    Dir(Vec<FsNode>),
}

fn arbitrary_fs_node() -> impl Strategy<Value = FsNode> {
    let leaf = prop_oneof![(0..1000u64).prop_map(FsNode::File)];
    leaf.prop_recursive(
        4,  // max depth
        64, // max nodes
        10, // max children per dir
        |inner| {
            prop_oneof![
                inner.clone().prop_map(|child| FsNode::Dir(vec![child])),
                prop::collection::vec(inner, 0..10).prop_map(FsNode::Dir),
            ]
        },
    )
}

fn create_node(root: &std::path::Path, node: &FsNode, label: &str) -> u64 {
    match node {
        FsNode::File(size) => {
            let len = usize::try_from(*size).unwrap();
            fs::write(root.join(label), vec![0u8; len]).unwrap();
            *size
        }
        FsNode::Dir(children) => {
            let dir_path = root.join(label);
            fs::create_dir(&dir_path).unwrap();
            let mut total = 0;
            for (i, child) in children.iter().enumerate() {
                total += create_node(&dir_path, child, &format!("child{i}"));
            }
            total
        }
    }
}

fn count_files(node: &FsNode, count: &mut u64) {
    match node {
        FsNode::File(_) => *count += 1,
        FsNode::Dir(children) => {
            for child in children {
                count_files(child, count);
            }
        }
    }
}

proptest! {
    #[test]
    fn scan_matches_recursive_sum(node in arbitrary_fs_node()) {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let expected_size = create_node(root, &node, "root");
        let tree = scan(root, ScanOptions::default()).unwrap();
        prop_assert_eq!(tree.root.apparent_size, expected_size);
        let mut expected_count = 0;
        count_files(&node, &mut expected_count);
        prop_assert_eq!(tree.root.file_count, expected_count);
    }
}
