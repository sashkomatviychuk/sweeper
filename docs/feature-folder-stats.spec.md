# Feature spec: folder stats

**Status:** draft
**Depends on:** [feature-cli-commands.spec.md](feature-cli-commands.spec.md)

## Goal

Running `sweep stats` shows how much disk space known cache and junk folders use, largest first,
with a bar for each folder. It replaces running `du -sh ... | sort -rh` by hand for each location.

This feature is **read-only**. It never deletes or changes anything.

## Folders to measure

All paths are relative to the current user's home directory, never a hardcoded `/Users/<name>`.

| Name | Path | Manual command it comes from |
|---|---|---|
| Ollama | `~/.ollama` | `rm -rf` (marked "maybe") |
| npm cache | `~/.npm/_cacache` | `npm cache clean --force` |
| Cypress | `~/Library/Caches/Cypress` | `rm -rf` |
| Yarn | `~/Library/Caches/Yarn` | `rm -rf` |
| Playwright browsers | `~/Library/Caches/ms-playwright` | `rm -rf` |
| Spotify | `~/Library/Caches/com.spotify.client` | `rm -rf` |
| VS Code cache | `~/Library/Application Support/Code/Cache` | `rm -rf` |
| VS Code cached data | `~/Library/Application Support/Code/CachedData` | `rm -rf` |
| VS Code cached extensions | `~/Library/Application Support/Code/CachedExtensionVSIXs` | `rm -rf` |
| VS Code logs | `~/Library/Application Support/Code/logs` | `rm -rf` |
| VS Code extensions | `~/.vscode/extensions` | `du` only |
| Podman | `~/.local/share/containers` | `podman system prune -a` |
| Docker | `~/Library/Containers/com.docker.docker/Data/vms/0/data` | `ls` only |
| PlatformIO | `~/.platformio` | `pio system prune --dry-run` |

- **Size is not the same as reclaimable space.** Podman, Docker, PlatformIO, Ollama and VS Code
  extensions hold data that may be in use. The output must not call the total "can be freed".
- **Folders must not overlap.** If one listed folder contains another, the total counts it twice.
  That is why broad locations from the manual commands (`~/*`, `~/Library/*`, `~/Library/Caches/*`,
  `~/.local/*`) are not in the list. See [Open questions](#open-questions).

## Output

Example with made-up sizes:

```text
Podman                     12.0 GiB  ██████████████████████████████  60.0%
Spotify                     6.0 GiB  ███████████████                 30.0%
npm cache                   1.5 GiB  ████                             7.5%
VS Code cached extensions   0.5 GiB  █                                2.5%

Total                      20.0 GiB
```

## Requirements

### Measuring

1. A folder's size is the sum of everything inside it, at any depth.
2. Size means **space allocated on disk**, as `du` reports it, not file length. VM disk images used
   by Podman and Docker can be sparse, so their length can be far larger than the space they use.
3. Symlinks are not followed, whether inside a folder or as the listed folder itself. Following
   them could count data outside the folder or loop forever.
4. A file with several hard links inside one folder is counted once, as `du` does.

### Displaying

5. Rows are sorted by size, largest first. Equal sizes are sorted by name.
6. Sorting uses the exact byte count, not the formatted text.
7. Sizes use binary units (B, KiB, MiB, GiB, TiB) with one decimal place; plain bytes have none.
8. The largest folder gets a full bar of 30 characters. Other bars are proportional to it.
9. Any folder larger than zero gets at least one bar character.
10. The percentage is the folder's share of the total, with one decimal place.
11. Columns stay aligned for any name and size.
12. The last line shows the total.

### Missing folders and errors

13. A missing folder is skipped silently: not everyone has every tool installed.
14. If something inside a folder can't be read, the scan continues. The row is marked as incomplete,
    and a warning with the path goes to stderr.
15. If no folders are found, or all are empty, print a short message instead of a table. There must
    be no division by zero.
16. If the home directory can't be determined, print an error to stderr and exit with a non-zero
    code.
17. Otherwise `sweep stats` exits with code 0, even if some rows are incomplete.

## Out of scope

- Argument handling, usage text and unknown commands: see
  [feature-cli-commands.spec.md](feature-cli-commands.spec.md)
- Deleting anything or running cleanup commands such as `npm cache clean` or `podman system prune`
- Selecting folders interactively
- User configuration of the folder list
- Colors, progress indicators and parallel scanning

## Acceptance criteria

- [ ] `cargo run -- stats` prints the existing folders from the list, largest first, with bars and a total.
- [ ] Each size matches `du -sk <path>`, allowing for rounding and files changing during the scan.
- [ ] A missing folder causes no error and no row.
- [ ] A symlink to a large folder outside the scanned one does not increase the size.
- [ ] An unreadable subfolder gives a warning and an incomplete row, not a crash.
- [ ] Tests cover sorting, size formatting, bar length and percentages, including zero values.
- [ ] Scan tests use temporary folders, not the real home directory.
- [ ] `cargo test` and `cargo clippy --all-targets` pass without warnings.

## Open questions

1. **Broad locations:** should there also be a "top N" view of `~/Library/Caches` and similar, like
   the `du ... | head` commands? Proposal: a separate feature, because it overlaps with this list.
2. **PlatformIO:** measure all of `~/.platformio`, or only `~/.platformio/.cache`? The whole folder
   also holds installed toolchains. Proposal: the whole folder, since this feature only shows sizes.
