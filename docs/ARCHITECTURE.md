# Architecture

This document describes the design of `trysac-disk-usage-tui`.

## Overview

The crate consists of several modules:

- `scan`: directory traversal with hard link counting, symlink skipping, and permission handling.
- `app`: terminal application state and rendering using `ratatui`.
- `format`: human-readable size formatting and control character escaping.
- `export`: JSON export of scan results.
- `cli`: command-line interface entry point.

## Design Decisions

- **Parallel scanning**: The scan is a recursive walk. A subdirectory runs on its own thread while a worker is free (the limit is `available_parallelism`), otherwise the current thread scans it. The limit keeps wide trees from starting one thread per directory. (See decision 0003)
- **Hard link counting**: On Unix systems, hard links are detected via (device, inode) pairs; files with more than one link are counted only once.
- **Symbolic links**: Never followed; they are ignored entirely.
- **Stay on filesystem**: If `stay_on_filesystem` is true and the device ID of a subdirectory differs from the root device, that subdirectory is skipped. This applies only on Unix; on other platforms every entry has the same device ID and the option has no effect. No test covers skipping a different device.
- **Permission denied**: A directory that cannot be read due to permission denied is recorded as a `ScanIssue::Denied` and skipped, allowing the scan to continue.
- **TUI**: The `App` struct maintains the navigation state and renders using `ratatui`. Input is mapped from `crossterm` events to a custom `Key` enum, keeping the application logic independent of the terminal backend.
- **Control character escaping**: File and directory names are escaped using `escape_name` to prevent terminal escape sequences from affecting the display.

## Data Flow

1. The user runs the binary.
2. `cli::run` parses arguments.
3. If `--export json` is provided, `scan` is called and `export_json` writes the result to stdout.
4. Otherwise, the TUI is started. `scan` is called, and `App` is initialized with the resulting `Tree`. The main loop reads keyboard events, updates the `App` state, and renders.

## Testing

- Unit tests cover `format` and `export`.
- Integration tests in `tests/` exercise `scan`, `app`, and `cli`.
- Property-based tests use `proptest` to generate random directory trees and verify the scan totals.
- The `cli` tests spawn the actual binary to verify exit codes and output.
