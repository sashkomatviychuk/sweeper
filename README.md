# sweep

CLI tool in Rust that finds and removes caches and junk files to free up disk space on macOS.

> **Status:** early development. `stats` works. Removing files is not implemented yet.

## Features

- [x] Show what can be removed and how much space it takes
- [ ] Remove selected caches and junk files

## Requirements

- macOS
- [Rust](https://www.rust-lang.org/tools/install)

## Getting started

Run from the project folder:

```bash
cargo run -- stats   # show how much space caches use
cargo run -- help    # show all commands
```

`stats` only reads and never deletes anything. Example with made-up sizes:

```text
Safe to clean (rebuilt automatically)
  spotify      6.0 GiB   ▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇             37.5%

Review first (may lose data or need a reinstall)
  podman       9.0 GiB   ▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇   56.2%

Other caches found (not recognized)
  typescript   1.0 GiB   ▇▇▇                              6.2%

2 apps under 100 MiB not shown

  Total       16.0 GiB
```

Install locally as the `sweep` command:

```bash
cargo install --path .
```