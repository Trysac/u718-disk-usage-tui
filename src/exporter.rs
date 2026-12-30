use serde_json::{Value, json};
use std::io::Write;

use crate::scanner::{Node, Tree};

/// Exports a scan tree to JSON format, limited to `max_depth` levels.
///
/// `max_depth` of 0 includes only the root; `None` means unlimited depth.
/// The JSON structure is an object with fields `path`, `size`, and `children` (an array).
///
/// # Errors
///
/// Returns an error if the JSON value cannot be serialized to the writer.
pub fn export_json(
    tree: &Tree,
    writer: impl Write,
    max_depth: Option<usize>,
) -> Result<(), serde_json::Error> {
    let root_value = node_to_json(&tree.root, 0, max_depth);
    serde_json::to_writer(writer, &root_value)
}

fn node_to_json(node: &Node, current_depth: usize, max_depth: Option<usize>) -> Value {
    let mut obj = json!({
        "path": node.path.display().to_string(),
        "size": node.apparent_size,
    });
    let include_children = match max_depth {
        Some(max) => current_depth < max,
        None => true,
    };
    if include_children && !node.children.is_empty() {
        let children: Vec<Value> = node
            .children
            .iter()
            .map(|child| node_to_json(child, current_depth + 1, max_depth))
            .collect();
        obj["children"] = Value::Array(children);
    }
    obj
}
