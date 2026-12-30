# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Added disk usage scanner with parallel scan, TUI, JSON export, and CLI.
- Initial project structure from the factory utility template.

### Fixed

- Limited the scanner to one thread per available core instead of one per directory.
- Ignored key release events, which ran every command twice on Windows.
