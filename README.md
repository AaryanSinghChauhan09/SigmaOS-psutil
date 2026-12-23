# SigmaOS-psutil

SigmaOS system resource monitoring tool.

## Overview
Provides CPU, memory, disk, and network usage information for system monitoring.

## Features
- CPU usage and core count
- Memory usage statistics
- Disk usage information
- JSON output for scripting
- Reads from /proc filesystem

## Usage

```bash
sigmaos-psutil          # Show system info summary
sigmaos-psutil --json   # Show system info in JSON format
sigmaos-psutil --cpu    # Show CPU info
sigmaos-psutil --mem    # Show memory info
```

## Build & Test

```sh
cargo build
cargo test
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-uptime](https://github.com/AaryanSinghChauhan09/SigmaOS-uptime) — System uptime monitoring
- [SigmaOS-thermal-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-thermal-manager) — Thermal management
- [SigmaOS-process-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-process-manager) — Process management
