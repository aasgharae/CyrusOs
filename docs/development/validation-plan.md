# Component validation plan

This document defines the minimum evidence required before third-party desktop components become part of a Cyrus OS image.

## Source and maintenance review

For each dependency, record:
- canonical repository and project homepage;
- latest stable release and selected immutable commit SHA;
- recent maintenance activity and release cadence;
- open critical issues and known platform limitations;
- license file and dependency / asset license inventory;
- build instructions, toolchain versions and reproducibility notes;
- security policy and vulnerability response process, when available.

## Build matrix

| Component | x86-64 Linux | ARM64 Linux | Required evidence |
| --- | --- | --- | --- |
| Umbriel compositor | Source build gate in CI; runtime pending | Upstream build target documented; Cyrus test pending | Clean build, launcher/session files, Wayland session, input/output, lock, shell integration |
| Flea | Pending | Pending | Clean build, launch, file operations, search, multi-monitor |
| Noctalia | Pending | Pending | Clean build, session startup, shell and protocol integration |
| Noctalia Launcher | Pending | Pending | Launch, search, keyboard navigation, app discovery |

Do not mark a cell Pass until a CI or reproducible local test artifact exists.

## Performance baseline

Record machine model, CPU, RAM, GPU, kernel, compositor, display resolution, dependency revisions and test dataset. Use identical datasets and conditions when comparing alternatives.

Minimum measurements:
- startup time (cold and warm);
- idle and peak memory;
- idle and workload CPU;
- large-folder load and scroll responsiveness;
- search latency;
- file copy / move throughput for representative local filesystems.

Run five or more repetitions after warm-up. Report median and range; preserve raw results.

## Security and reliability

- Run static analysis and dependency vulnerability checks where supported.
- Test file operations on disposable data before real user data.
- Verify permission handling, symlink behavior and error recovery.
- Test shell restart, compositor restart and session logout paths.
- Keep third-party components pinned; do not build production images from floating branches.

## Release gate

A component can enter a developer image only after its license, pinned source revision, build process, runtime dependencies and basic integration tests are recorded. A release image additionally requires repeatable builds, passing platform tests and documented known limitations.
