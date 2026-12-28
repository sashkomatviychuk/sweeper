# Feature spec: CLI commands

**Status:** done
**Needed by:** [feature-folder-stats.spec.md](feature-folder-stats.spec.md)

## Goal

`sweep` reads its command line arguments and runs the matching command. This is the base that every
later feature plugs into. The first command is `stats`, which is only a placeholder here.

## Behavior

| Command | Result | Exit code |
|---|---|---|
| `sweep stats` | Runs the stats command (for now, prints `stats: not implemented yet`) | 0 |
| `sweep`, `sweep help`, `sweep --help`, `sweep -h` | Prints usage to stdout | 0 |
| `sweep <unknown>` | Prints an error naming the argument, plus usage, to stderr | 2 |
| `sweep stats <extra>` | Ignores the extra arguments for now | 0 |

Usage text:

```text
Usage: sweep <command>

Commands:
  stats  Show how much space cache and junk folders use
  help   Show this message
```

## Requirements

1. Deciding which command was requested is separate from running it, so the decision can be tested
   without running anything.
2. Running `sweep` without a command never scans or changes files.
3. Arguments are case-sensitive: `Stats` is unknown.
4. An argument that is not valid UTF-8 is treated as unknown and must not cause a panic.
5. Adding a command, such as `clean`, must not require changing the code of existing commands.

## Out of scope

- Rejecting extra arguments. This must be added before any command that deletes files, so that a
  mistyped option such as `clean --dry-rn` is never silently ignored.
- What `stats` actually shows
- Options for individual commands, such as `stats --top 5`
- Argument parsing crates such as `clap`; reconsider when commands get their own options

## Acceptance criteria

- [x] Every row of the behavior table works as described, including stdout/stderr and exit code.
- [x] Tests cover each command, no arguments and an unknown command.
- [x] `cargo test` and `cargo clippy --all-targets` pass without warnings.
