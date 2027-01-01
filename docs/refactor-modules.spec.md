# Refactoring spec: module structure

**Status:** ready
**Depends on:** the discovered folders part of
[feature-folder-stats.spec.md](feature-folder-stats.spec.md)
**Needed by:** [feature-clean.spec.md](feature-clean.spec.md)

## Goal

Split `src/main.rs` into a few modules, each with one clear job. Today one file holds argument
parsing, the known apps, disk scanning, calculations and printing.

`clean` will need the known apps, the scanning and the size formatting, but nothing else from
`stats`. After this refactoring it can use them without touching the `stats` code.

This is a **pure refactoring**: what the user sees doesn't change.

## When to do it

After discovered folders work, and before the remaining error handling in the stats spec: hard
links, unread folders and the message for an empty table. Those changes mostly belong in one
module, so they are easier to make after the split.

## Target structure

```text
src/
  main.rs             reads the arguments and calls the right command
  cli.rs              turns arguments into a Command; usage text
  apps.rs             the known apps and their safety groups
  disk.rs             measures folders
  format.rs           turns bytes into readable text
  stats.rs            the stats command: collects, filters and sorts the rows
  stats/
    discovery.rs      decides which unknown folders to show
    table.rs          calculates the layout and prints the rows
```

### What goes where

| Module | Contents now in `main.rs` | May use |
|---|---|---|
| `main` | `main`, `help`, `handle_error` | `cli`, `stats` |
| `cli` | `Command`, `parse_command`, `HELP_TEXT` | nothing |
| `apps` | `KnownApp`, `SafetyGroup`, `KNOWN_APPS` | nothing |
| `disk` | `measure_dir`, `DirUsage` | nothing |
| `format` | `format_size`, `UNITS` | nothing |
| `stats` | `stats`, `AppStats`, `RowGroup`, `MIN_SHOWN_BYTES`, `is_large_enough`, `filter_by_group`, `sort_stats` | `apps`, `disk`, its submodules |
| `stats::discovery` | the code that lists and chooses unknown folders | `apps`, `disk` |
| `stats::table` | `Summary` and the functions that fill it, `bar_width`, `percentage`, `print_group_stats`, the width constants | `apps`, `format`, row types from `stats` |

"Nothing" means no other module of this project; the standard library is always fine.

### Why this split

- **`apps`, `disk` and `format` are shared.** `clean` needs all three. They must not know about any
  command.
- **`discovery` and `table` are inside `stats`** because only `stats` uses them. `clean` never
  deletes discovered folders and prints a different layout.
- **No `utils` or `helpers` module.** Such names don't say what belongs inside, so they collect
  unrelated code.
- **No separate modules for types or constants.** Each type and constant lives next to the code that
  uses it.

## Requirements

### Behavior

1. The output, exit codes and the choice between stdout and stderr stay the same for every command.
2. No new dependencies.
3. Bugs found on the way are fixed in their own commit, not together with moved code.

### Modules

4. Each module uses only the modules listed for it in the table. In particular, `apps`, `disk` and
   `format` never use `cli` or `stats`.
5. Everything is private by default. An item becomes `pub` only when another module uses it, and the
   same goes for struct fields.
6. `main` uses only one function from `stats`: `stats::run`, which returns an `ExitCode`. The
   submodules of `stats` are declared with `mod`, not `pub mod`.
7. Submodules use the `stats.rs` plus `stats/` layout, not the older `stats/mod.rs`.
8. `use` lines name what they import. Glob imports are allowed only as `use super::*;` in tests.
9. Each module except `main` starts with a short `//!` comment that says what it is for.

### Functions

10. `stats::run` only connects the steps: find the home folder, collect the rows, sort them, print
    them. Collecting the rows is a separate function that prints nothing to stdout.
11. Calculations stay separate from reading the disk and from printing, so they can be tested
    without either.
12. Functions that return a value have no `get_` prefix: `get_total_size` becomes `total_size`.

### Tests

13. Unit tests move together with the code they test, into a `mod tests` in the same file.
14. No test is removed or weakened. Changes are limited to imports, renamed items and setup.
15. The `row` test helper exists once, marked `#[cfg(test)]`, and is shared by the tests of `stats`
    and `stats::table`.

## Order of work

Each step is one `refactor:` commit. After each one, the project compiles, all tests pass and clippy
has no warnings. Modules without dependencies move first, so each step needs few changes elsewhere.

1. `format`: the smallest one, to learn how modules work.
2. `apps`
3. `disk`
4. `cli`
5. `stats`, still in one file, with `stats::run`.
6. `stats::table`
7. `stats::discovery`
8. Cleanup inside the modules: split up `stats::run` and rename `get_total_size`.
9. Update the Architecture section of `CLAUDE.md`, including how to add a command. This one is a
   `docs:` commit.

Steps 1 to 7 only move code. Keeping other changes for step 8 makes the moves easy to review.

## Out of scope

- The remaining error handling from the stats spec
- Any code for `clean`, including traits or other abstractions prepared for it
- A library crate (`src/lib.rs`). A binary with modules is enough for now; reconsider if tests in
  `tests/` need to call the code directly.
- Custom error types and crates such as `clap`, `anyhow` or `thiserror`
- Renaming the `sweeper` package or its binary

## Acceptance criteria

- [ ] `src/` has the files from the target structure, and `main.rs` contains only `mod` and `use`
      lines, `main`, `help` and `handle_error`.
- [ ] `sweep stats` prints the same rows and layout as before. Sizes may differ slightly, because
      files change between runs.
- [ ] `sweep`, `sweep help` and an unknown command give the same output and exit code as before.
- [ ] There are at least as many tests as before the refactoring, and all of them pass.
- [ ] `apps`, `disk` and `format` don't mention `stats` or `cli`.
- [ ] `cargo fmt --check`, `cargo clippy --all-targets` and `cargo test` pass without warnings.
- [ ] `CLAUDE.md` describes the new structure.
