use disk_usage_tui::{Node, Tree, export_json};
use serde_json::Value;
use std::path::PathBuf;

fn make_tree() -> Tree {
    let root = Node {
        name: "root".to_owned(),
        path: PathBuf::from("/test/root"),
        apparent_size: 100,
        file_count: 10,
        children: vec![Node {
            name: "sub".to_owned(),
            path: PathBuf::from("/test/root/sub"),
            apparent_size: 50,
            file_count: 5,
            children: vec![],
        }],
    };
    Tree {
        root,
        issues: vec![],
    }
}

#[test]
fn export_json_default_depth_includes_all() {
    let tree = make_tree();
    let mut buf = Vec::new();
    export_json(&tree, &mut buf, None).unwrap();
    let json: Value = serde_json::from_slice(&buf).unwrap();
    assert_eq!(json["path"], "/test/root");
    assert_eq!(json["size"], 100);
    assert!(json["children"].is_array());
    let children = json["children"].as_array().unwrap();
    assert_eq!(children.len(), 1);
    assert_eq!(children[0]["path"], "/test/root/sub");
    assert_eq!(children[0]["size"], 50);
}

#[test]
fn export_json_respects_max_depth() {
    let tree = make_tree();
    let mut buf = Vec::new();
    export_json(&tree, &mut buf, Some(0)).unwrap();
    let json: Value = serde_json::from_slice(&buf).unwrap();
    assert_eq!(json["path"], "/test/root");
    assert!(json.get("children").is_none());

    let mut buf = Vec::new();
    export_json(&tree, &mut buf, Some(1)).unwrap();
    let json: Value = serde_json::from_slice(&buf).unwrap();
    assert!(json["children"].is_array());
    let children = json["children"].as_array().unwrap();
    assert_eq!(children.len(), 1);
    assert!(children[0].get("children").is_none());
}

#[test]
fn export_json_nested_depth_and_round_trip_totals() {
    let tree = Tree {
        root: Node {
            name: "root".to_owned(),
            path: PathBuf::from("/r"),
            apparent_size: 20,
            file_count: 2,
            children: vec![
                Node {
                    name: "a".to_owned(),
                    path: PathBuf::from("/r/a"),
                    apparent_size: 20,
                    file_count: 2,
                    children: vec![Node {
                        name: "b".to_owned(),
                        path: PathBuf::from("/r/a/b"),
                        apparent_size: 10,
                        file_count: 1,
                        children: Vec::new(),
                    }],
                },
                Node {
                    name: "empty".to_owned(),
                    path: PathBuf::from("/r/empty"),
                    apparent_size: 0,
                    file_count: 0,
                    children: Vec::new(),
                },
            ],
        },
        issues: Vec::new(),
    };

    let mut buf = Vec::new();
    export_json(&tree, &mut buf, None).unwrap();
    let json: Value = serde_json::from_slice(&buf).unwrap();
    assert_eq!(json["children"][0]["children"][0]["path"], "/r/a/b");
    assert!(json["children"][1].get("children").is_none());
    let child_total: u64 = json["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(|child| child["size"].as_u64().unwrap())
        .sum();
    assert_eq!(child_total, json["size"].as_u64().unwrap());

    let mut buf = Vec::new();
    export_json(&tree, &mut buf, Some(1)).unwrap();
    let json: Value = serde_json::from_slice(&buf).unwrap();
    assert!(json["children"][0].get("children").is_none());

    let mut buf = Vec::new();
    export_json(&tree, &mut buf, Some(2)).unwrap();
    let json: Value = serde_json::from_slice(&buf).unwrap();
    let grandchildren = json["children"][0]["children"].as_array().unwrap();
    assert_eq!(grandchildren.len(), 1);
    assert!(grandchildren[0].get("children").is_none());
}
