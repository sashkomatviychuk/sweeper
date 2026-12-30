# Feature spec: folder stats

**Status:** ready
**Depends on:** [feature-cli-commands.spec.md](feature-cli-commands.spec.md)
**Needed by:** [feature-clean.spec.md](feature-clean.spec.md)

## Goal

Running `sweep stats` shows how much disk space caches and junk use: one row per app, grouped by how
safe it is to delete, with a bar for each row. Large caches of apps that `sweep` doesn't know are
found automatically, so the command is useful on any Mac. It replaces running
`du -sh ... | sort -rh` by hand for each location.

This feature is **read-only**. It never deletes or changes anything.

## What to measure

### Known apps

Each known app has an **alias**, a safety group and one or more paths. The alias is what the user
types in `sweep clean <alias>`. All paths are relative to the current user's home directory, never a
hardcoded `/Users/<name>`.

| Alias | Group | Paths |
|---|---|---|
| `spotify` | safe | `~/Library/Caches/com.spotify.client` |
| `chrome` | safe | `~/Library/Caches/Google/Chrome` |
| `slack` | safe | `~/Library/Application Support/Slack/Cache`, `~/Library/Application Support/Slack/Code Cache` |
| `teams` | safe | `~/Library/Containers/com.microsoft.teams2/Data/Library/Caches` |
| `vscode` | safe | `Cache`, `CachedData`, `CachedExtensionVSIXs` and `logs` in `~/Library/Application Support/Code` |
| `npm` | safe | `~/.npm/_cacache` |
| `yarn` | safe | `~/Library/Caches/Yarn` |
| `pip` | safe | `~/Library/Caches/pip` |
| `pip-tools` | safe | `~/Library/Caches/pip-tools` |
| `uv` | safe | `~/.cache/uv` |
| `homebrew` | safe | `~/Library/Caches/Homebrew` |
| `platformio` | safe | `~/.platformio/.cache` |
| `cypress` | review | `~/Library/Caches/Cypress` |
| `playwright` | review | `~/Library/Caches/ms-playwright` |
| `spotify-offline` | review | `~/Library/Application Support/Spotify/PersistentCache/Storage` |
| `ollama` | review | `~/.ollama` |
| `podman` | review | `~/.local/share/containers` |
| `docker` | review | `~/Library/Containers/com.docker.docker/Data/vms/0/data` |
| `vscode-extensions` | review | `~/.vscode/extensions` |

- **Safe** means the app rebuilds or downloads the data again by itself when it needs it. The user
  loses only time.
- **Review** means deleting can lose data, break the tool until something is reinstalled, or remove
  something the user installed on purpose. For example, Podman's folder contains its whole virtual
  machine.
- **One alias has one group.** If an app has both kinds of data, it gets two aliases, such as
  `spotify` and `spotify-offline`.
- **Size is not the same as reclaimable space.** The output must not call the total "can be freed".
- **Paths must not overlap.** If one listed path contains another, the total counts it twice.

### Small apps

A known app that uses less than **100 MiB** is skipped, because cleaning it frees little space. It
has no row and doesn't count in the total, but a line says how many apps were skipped.

### Discovered folders

Other users have other apps, so `stats` also looks at each folder directly inside
`~/Library/Caches` and `~/.cache`. A folder is shown when all of these are true:

- It uses at least 100 MiB.
- Its name doesn't start with `com.apple.`, because macOS manages those caches.
- It is not a known app's path and doesn't contain one. For example, `Google` is skipped because it
  contains the `chrome` path. This avoids counting data twice, but hides anything else in `Google`.

Discovered folders are shown by folder name. They have no alias and no safety group, because `sweep`
doesn't know what is in them.

## Output

Example with made-up sizes:

```text
Safe to clean (rebuilt automatically)
  spotify      6.0 GiB  ▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇            30.0%
  chrome       3.0 GiB  ▇▇▇▇▇▇▇▇▇▇                      15.0%
  npm          1.0 GiB  ▇▇▇                              5.0%

Review first (may lose data or need a reinstall)
  podman       9.0 GiB  ▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇▇  45.0%

Other caches found (not recognized)
  typescript   1.0 GiB  ▇▇▇                              5.0%

2 apps under 100 MiB not shown

  Total       20.0 GiB
```

## Requirements

### Measuring

1. A folder's size is the sum of everything inside it, at any depth. An app's size is the sum of its
   paths.
2. Size means **space allocated on disk**, as `du` reports it, not file length. VM disk images used
   by Podman and Docker can be sparse, so their length can be far larger than the space they use.
3. Symlinks are not followed, whether inside a folder or as the listed folder itself. Following
   them could count data outside the folder or loop forever.
4. A file with several hard links inside one app is counted once, as `du` does.

### Displaying

5. Groups appear in the order safe, review, discovered. A group with no rows is not shown. Inside a
   group, rows are sorted by size, largest first. Equal sizes are sorted by name.
6. Sorting uses the exact byte count, not the formatted text.
7. Sizes use binary units (B, KiB, MiB, GiB, TiB) with one decimal place; plain bytes have none.
8. The largest row in the whole output gets a full bar of 30 characters. All other bars, in every
   group, are proportional to it.
9. Any row larger than zero gets at least one bar character.
10. The percentage is the row's share of the total, with one decimal place.
11. Columns stay aligned across all groups, for any name and size.
12. A known app under 100 MiB is not shown. An app of exactly 100 MiB is. The limit is compared with
    the exact byte count.
13. If any known apps are skipped this way, a line before the total says how many, such as
    `1 app under 100 MiB not shown` or `2 apps under 100 MiB not shown`. Small discovered folders
    are not counted in it.
14. The last line shows the total of all rows shown.

### Missing folders and errors

15. A missing path is skipped silently: not everyone has every tool installed. An app is not shown if
    none of its paths exist.
16. If something inside a folder can't be read, the scan continues. The row is marked as incomplete,
    and a warning with the path goes to stderr. An incomplete row is always shown, even under
    100 MiB, because its real size is unknown.
17. If there are no rows to show, print a short message instead of a table. The line about
    skipped apps is still printed if there are any. There must be no division by zero.
18. If the home directory can't be determined, print an error to stderr and exit with code 1.
19. Otherwise `sweep stats` exits with code 0, even if some rows are incomplete.

## Out of scope

- Argument handling, usage text and unknown commands: see
  [feature-cli-commands.spec.md](feature-cli-commands.spec.md)
- Deleting anything: see [feature-clean.spec.md](feature-clean.spec.md)
- Selecting folders interactively
- User configuration, such as adding aliases or changing the 100 MiB limit
- Discovery outside `~/Library/Caches` and `~/.cache`
- Site data in Chrome and Slack (`Service Worker/CacheStorage`). It can be several GiB, but may hold
  offline data. It will be added later as separate review aliases. Chrome keeps it inside each
  profile, so a fixed path is not enough.
- The rest of `~/.platformio`, which holds installed toolchains and is not a cache
- Colors, progress indicators and parallel scanning

## Acceptance criteria

- [ ] `cargo run -- stats` prints the installed known apps in their groups, largest first, with
      bars and a total.
- [ ] An app with several paths has one row with their combined size.
- [ ] A large unknown folder in `~/Library/Caches` is listed as discovered. A small one, a
      `com.apple.*` one and one that contains a known path are not.
- [ ] Each size matches `du -sk` for the same paths, allowing for rounding and files changing
      during the scan.
- [ ] An app under 100 MiB has no row and is not counted in the total, but is counted in the
      "not shown" line. Without such apps, there is no line.
- [ ] A missing folder causes no error and no row.
- [ ] A symlink to a large folder outside the scanned one does not increase the size.
- [ ] An unreadable subfolder gives a warning and an incomplete row, not a crash.
- [ ] Tests cover grouping, the 100 MiB limit, discovery rules, sorting, size formatting, bar
      length and percentages, including zero values.
- [ ] Scan tests use temporary folders, not the real home directory.
- [ ] `cargo test` and `cargo clippy --all-targets` pass without warnings.
