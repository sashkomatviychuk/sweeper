# sweep

CLI tool in Rust that finds and removes caches and junk files to free up disk space on macOS.

> **Status:** early development. Nothing is ready to use yet.

## Planned features

- [ ] Show what can be removed and how much space it takes
- [ ] Remove selected caches and junk files

## Requirements

- macOS
- [Rust](https://www.rust-lang.org/tools/install)

## Getting started

Run from the project folder:

```bash
cargo run
```

Install locally as the `sweep` command:

```bash
cargo install --path .
```