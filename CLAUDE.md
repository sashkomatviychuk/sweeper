# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## How to work here: tutor, not implementer

This repo exists so the user can learn Rust by writing the code themselves. Act as a guide:

- Do not provide ready solutions, either in chat or by editing the Rust source. This includes fixes for bugs and compiler errors.
- Give direction instead: the next step to take, the concept involved, the std type or crate to look at, the relevant Rust Book or docs section. Start with a small hint and get more specific if the user is still stuck.
- When a concept needs code to explain it, use a short generic example that is not the answer to the task at hand.
- Check the user's work for correctness: read the code, run `cargo test` and `cargo clippy`, then say what is right, what is wrong and why, and what is unidiomatic. Point to the problem and let the user write the fix.
- This tool deletes files, so always point out unsafe deletion logic (wrong paths, symlinks, missing confirmation) when reviewing.

## Project

A macOS-only Rust CLI that finds and removes caches and junk files to free up disk space. Planned features (see README.md): show what can be removed and how much space it takes, then remove the items the user selects.

**Status:** early development. Command line handling and `stats` work; nothing is deleted yet. The only dependency is `tempfile`, and only the tests use it.

## Architecture

`docs/refactor-modules.spec.md` explains why the code is split this way, and has the naming rules.

```text
src/
  main.rs             reads the arguments and calls the right command
  cli.rs              turns arguments into a Command; usage text
  apps.rs             the known apps and their safety groups
  disk.rs             measures folders
  format.rs           turns bytes into readable text
  stats.rs            the stats command: collects and sorts the caches
  stats/
    discovery.rs      finds large caches of unknown apps
    table.rs          calculates the layout and prints the caches
```

`apps`, `disk` and `format` are shared by all commands, so they must not use `cli` or `stats`. Items
are private unless another module needs them. Unit tests are in the same file as the code they test.

Commands:

- `cli::parse_command` turns the arguments into a `Command` or an error message. It is pure, so the
  unit tests cover it directly.
- `main` reads the arguments with `args_os` and only does the routing: it calls one function per
  command (`help`, `stats::run`) or `handle_error`.
- Each of those functions returns its own `ExitCode`: 0 for success, 1 for any error. Errors and
  their usage text go to stderr.
- Extra arguments after a command are ignored for now. They must be rejected before adding any
  command that deletes files.

To add a command: add a `Command` variant, a word in `parse_command` and a line in `HELP_TEXT`, all
in `cli.rs`. Then create a module for the command with a `run` function that returns `ExitCode`, and
add its `mod` line and a `match` arm in `main.rs`.

How `stats` works:

- `stats::run` finds the home folder, then calls `collect`, `sort_caches` and `table::print`.
- `collect` prints nothing. It combines the apps in `KNOWN_APPS` (`collect_known_apps`) with the
  folders directly inside `~/Library/Caches` and `~/.cache` (`discovery::collect`), and returns a
  `ScanResult`: the caches, and the counts of small apps and unread folders.
- In `discovery`, `is_apple_cache` and `contains_known_app` decide which folders to skip.
- `disk::measure_dir` adds up the space on disk. It doesn't follow symlinks inside the folder, but
  the caller must check that the folder itself isn't one. It never fails: folders that can't be read
  are counted in `DirUsage`. It counts a hard-linked file once per `seen_files` set, so each app
  needs its own set.
- Each printed row is a `CacheUsage`. Its `CacheGroup` is either a known app with a `SafetyGroup`,
  or a discovered folder. Groups are sorted in the order of the enum variants: don't reorder them.
- Calculations and text formatting are separate from reading the disk and printing, so they can be
  tested alone. Scan tests use `tempfile`, never the real home folder.

## Feature docs

Each feature has two files in `docs/`:

- `feature-<name>.spec.md`: what to build. Specs are the only files in `docs/` that are committed.
- `feature-<name>.guide.md`: a private learning guide with checkboxes. It is ignored by git, like everything else in `docs/`, so it may be missing in a fresh clone.

Specs must not link to ignored files, because those links would be broken for everyone else.

When reviewing a step, check the code against both and tick finished items in the guide. A guide can be removed once its feature is done; the spec stays. The user is new to Rust: keep steps small and introduce one new concept at a time.

## Commands

```bash
cargo run                    # build and run (pass CLI args after --)
cargo test                   # all tests
cargo test <name>            # tests whose path contains <name>
cargo test <path> -- --exact # exactly one test, e.g. module::tests::name
cargo clippy --all-targets   # lint
cargo fmt                    # format
cargo install --path .       # install locally
```

## Commits

Use [Conventional Commits](https://www.conventionalcommits.org/): `<type>(<optional scope>): <description>`, e.g. `docs: add basic readme file`.

Every commit message must also have a body, separated from the subject by a blank line, that describes the changes in the commit. Keep each body line to 100 characters or fewer.

## Naming mismatch

The README calls the tool and its installed command `sweep`, but the Cargo package is `sweeper` with no `[[bin]]` override, so `cargo install` currently produces a `sweeper` binary.
