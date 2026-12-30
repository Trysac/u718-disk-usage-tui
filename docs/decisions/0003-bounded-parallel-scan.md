# 0003. Scan directories in parallel with a bounded number of threads

Status: Accepted. Replaces the sequential scan chosen in decision 0002.

## Context

The specification requires a parallel scan. The first parallel version started one thread for every
directory, so a wide tree could exhaust the threads of the process. When a thread cannot start inside a
worker, the results of that worker are lost and the totals are wrong without any warning.

## Decision

Keep the recursive walk with scoped threads and share a counter of free workers, starting at
`available_parallelism`. A directory gets its own thread only when a worker is free; otherwise the
current thread scans it.

## Consequences

- The number of extra threads never exceeds the number of available cores.
- No thread pool or extra dependency is needed.
- The speed gain has not been measured.
