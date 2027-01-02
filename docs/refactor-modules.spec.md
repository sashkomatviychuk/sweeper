# Refactoring spec: module structure

**Status:** ready
**Depends on:** [feature-folder-stats.spec.md](feature-folder-stats.spec.md) (done)
**Needed by:** [feature-clean.spec.md](feature-clean.spec.md)

## Goal

Split `src/main.rs` into a few modules, each with one clear job. Today one file holds argument
parsing, the known apps, disk scanning, calculations and printing.

`clean` will need the known apps, the scanning and the size formatting, but nothing else from
`stats`. After this refactoring it can use them without touching the `stats` code.

This is a **pure refactoring**: what the user sees doesn't change.

## When to do it

Now: `stats` is finished, and its tests will show if moving code breaks something. Finish the split
before starting `clean`, so the new command doesn't make `main.rs` even bigger.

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
| `stats` | `stats`, `AppStats`, `RowGroup`, `MIN_SHOWN_BYTES`, `is_large_enough`, `sort_stats`, the code that measures known apps | `apps`, `disk`, its submodules |
| `stats::discovery` | `list_dir`, `is_apple_cache`, `contains_known_app`, the code in `stats` that collects unknown folders | `apps`, `disk`, row types and `is_large_enough` from `stats` |
| `stats::table` | `Summary` and the functions that fill it, `bar_width`, `percentage`, `filter_by_group`, `print_group_stats`, `format_unread_dirs`, the width constants, the code in `stats` that prints the empty message, notes and total | `apps`, `format`, row types from `stats` |

"Nothing" means no other module of this project; the standard library is always fine.
The table describes the final result, with the names used before step 9. Until step 8, `stats` may
also use `format`, because it still prints the total.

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
    them. Collecting is a separate function that prints nothing. Besides the rows, it returns the
    number of small apps and of unread folders, because the notes under the table need them.
11. Calculations stay separate from reading the disk and from printing, so they can be tested
    without either.
12. Names follow the rules in [Naming](#naming), and the items listed there are renamed.

### Tests

13. Unit tests move together with the code they test, into a `mod tests` in the same file.
14. No test is removed or weakened. Changes are limited to imports, renamed items and setup.
15. The `row` test helper exists once, marked `#[cfg(test)]`, and is shared by the tests of `stats`
    and `stats::table`.

## Naming

A reader should understand a name without looking up where it was created.

### Rules

- Functions, variables and modules use `snake_case`, types and enum variants use `CamelCase`,
  constants use `SCREAMING_SNAKE_CASE`.
- A function that does something starts with a verb: `measure_dir`, `sort_caches`. A function that
  only calculates a value is named after that value, without `get_`: `total_size`, `bar_width`.
- A `bool` reads like a yes/no question: `is_incomplete`, `has_notes`.
- A list has a plural name and one item has the singular: `for cache in caches`.
- A number of things ends with `_count`, so it doesn't look like a list.
- A name says what the value is, not where it came from: `usage`, not `result`. `result` is fine in
  tests, for the value being checked.
- Short names are fine when they are common (`err`) or used in one short closure (`|s| s.size`).
- One thing has one word everywhere. Code says `dir`; text for the user says "folder".
- A name doesn't repeat its module: `stats::run`, not `stats::run_stats`.

### Renames

The module is where the item is after the split.

| Module | Now | New | Why |
|---|---|---|---|
| `stats` | `AppStats` | `CacheUsage` | It also describes discovered folders, which aren't known apps. Matches `DirUsage`: one is the usage of a folder, the other of a whole cache. |
| `stats` | `RowGroup` | `CacheGroup` | The group of a `CacheUsage`. |
| `stats`, `table` | `apps_stats` | `caches` | Follows `CacheUsage`; the double plural is hard to read. |
| `stats` | `sort_stats` | `sort_caches` | Follows `CacheUsage`. |
| `stats` | `row`, the test helper | `cache_usage` | It builds a `CacheUsage`. |
| `stats` | `known_apps_paths` | `known_app_paths` | Only the last word is plural. |
| `stats` | `relative` | `relative_path` | An adjective alone doesn't say what it is. |
| `stats` | `paths`, for the folders of one app that exist | `existing_dirs` | Looks the same as `app.paths`, which also has missing folders. |
| `stats`, `disk` | `unread_dirs`, `app_unread_dirs`, `unread_dirs_count` | `unread_dir_count`, `app_unread_dir_count`, `total_unread_dir_count` | They are numbers, not lists. |
| `stats` | `small_apps_count` | `small_app_count` | Same form as the other counts. |
| `table` | `get_total_size` | `total_size` | No `get_` prefix. |
| `table` | `Summary::total` | `Summary::total_size` | Total of what? Matches `largest_size`. |
| `table` | `build_stats_summary` | `build_summary` | `stats` is already in the module path. |
| `table` | `print_group_stats` | `print_group` | Same reason. |
| `table` | `group_stats`, and `stats` in its loop | `group_caches`, `cache` | Follows `CacheUsage`; `stats` is also the command. |
| `discovery` | `list_dir` | `list_subdirs` | It returns only folders, not files. |
| `discovery` | `other_caches`, `cache_folder` | `cache_roots`, `cache_root` | They contain the caches, they aren't caches. |
| `discovery` | `caches`, `cache` | `cache_dirs`, `cache_dir` | They are paths to folders. `caches` is the list of `CacheUsage`. |
| `discovery` | `result` in `list_dir` | `subdirs` | Says what is returned. |
| `disk` | `result`, `read_res` in `measure_dir` | `usage`, `subdir_usage` | Says what they hold and which folder it is for. |
| `disk` | `seen` | `seen_files` | Seen what? |
| `disk` | `id` | `file_id` | Same word as in `seen_files`. |
| `disk` | the number `512` | `BYTES_PER_BLOCK` | A constant explains the number. |
| `format` | `n`, `steps` in `format_size` | `value`, `unit_index` | `steps` is used as an index in `UNITS`. |
| `cli` | `input` in `parse_command` | `args` | The usual word, already used in `main`. |
| `main` | `n` in the closure that reads arguments | `arg` | `n` suggests a number. |

Names that aren't listed stay as they are.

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
8. Cleanup inside the modules: split up `stats::run`, moving its code for unknown folders to
   `discovery` and its printing code to `table`.
9. Rename the items from [Naming](#naming), without other changes.
10. Update the Architecture section of `CLAUDE.md`, including how to add a command. This one is a
    `docs:` commit.

Steps 1 to 7 only move existing items, apart from renaming `stats` to `stats::run`. Keeping
other changes for steps 8 and 9 makes the moves easy to review.

## Out of scope

- Any change to what `stats` measures or shows
- Any code for `clean`, including traits or other abstractions prepared for it
- A library crate (`src/lib.rs`). A binary with modules is enough for now; reconsider if tests in
  `tests/` need to call the code directly.
- Custom error types and crates such as `clap`, `anyhow` or `thiserror`
- Renaming the `sweeper` package or its binary

## Acceptance criteria

- [ ] `src/` has the files from the target structure, and `main.rs` contains only `mod` and `use`
      lines, `main`, `help` and `handle_error`.
- [ ] `sweep stats` prints the same rows, notes and layout as before. Sizes may differ slightly,
      because files change between runs.
- [ ] `sweep`, `sweep help` and an unknown command give the same output and exit code as before.
- [ ] There are at least 51 tests, as many as before the refactoring, and all of them pass.
- [ ] The items from [Naming](#naming) have their new names.
- [ ] `apps`, `disk` and `format` don't mention `stats` or `cli`.
- [ ] `cargo fmt --check`, `cargo clippy --all-targets` and `cargo test` pass without warnings.
- [ ] `CLAUDE.md` describes the new structure.
