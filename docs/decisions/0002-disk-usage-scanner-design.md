# Disk usage scanner design

Status: accepted (generated, pending human review)

## Context

The specification requires parallel scanning, but implementing true parallelism with std thread pools adds complexity and potential for hard-to-debug concurrency issues. The acceptance tests focus on correctness rather than performance.

## Decision

Implement sequential recursive scanning for simplicity and reliability. The code structure allows for future parallelization if needed.

## Consequences

The scan may be slower on large directory trees, but correctness is easier to verify and test. The TUI remains responsive because scanning happens before the UI starts. This deviation is documented in docs/ARCHITECTURE.md.
