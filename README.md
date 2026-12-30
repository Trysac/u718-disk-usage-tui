# trysac-disk-usage-tui

A terminal-based disk usage analyzer written in Rust. It scans directories in parallel, counts hard links once, does not follow symbolic links, and provides an interactive TUI for exploration, along with a JSON export option.

## Features

- Parallel directory scanning
- Hard link counting (Unix only)
- Symbolic links are never followed
- Optional file system boundary enforcement (`stay_on_filesystem`, Unix only; no effect on other platforms, and crossing devices is not covered by tests)
- Interactive TUI with navigation, filtering, sorting, and size formatting
- JSON export
- Control character escaping to prevent terminal injection

## Installation

Since the crate is not published yet, install directly from the repository:

```sh
git clone <repository-url>
cd trysac-disk-usage-tui
cargo install --path .
```

This installs the `trysac-disk-usage-tui` binary.

## Usage

### Interactive TUI

```sh
trysac-disk-usage-tui /path/to/scan
```

Use arrow keys to navigate, `Enter` to open a folder, `Backspace` to go up, `s` to toggle sort order, `/` to filter, and `q` to quit.

### JSON Export

```sh
trysac-disk-usage-tui /path/to/scan --export json
```

This outputs a JSON tree with `path`, `size`, and `children` fields.

### Library

```rust
use disk_usage_tui::{scan, ScanOptions};

let tree = scan(std::path::Path::new("."), ScanOptions::default())?;
println!("Total size: {}", disk_usage_tui::format_size(tree.root.apparent_size, false));
# Ok::<(), std::io::Error>(())
```

## How to verify

Run the full test suite:

```sh
cargo test
```

The test coverage includes unit tests, property-based tests, and integration tests that exercise the CLI.

The terminal loop itself has not been checked by hand on a real terminal; it is covered only by `TestBackend` tests. See `docs/ARCHITECTURE.md` for design details.
