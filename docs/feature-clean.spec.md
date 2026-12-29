# Feature spec: clean

**Status:** draft
**Depends on:** [feature-cli-commands.spec.md](feature-cli-commands.spec.md),
[feature-folder-stats.spec.md](feature-folder-stats.spec.md)

## Goal

`sweep clean` deletes the caches the user chooses by alias. It shows exactly what will be deleted and
asks before doing it.

This is the first feature that **deletes files**. When there is any doubt, it must delete nothing.

## Behavior

Aliases, paths and safety groups come from the known apps table in
[feature-folder-stats.spec.md](feature-folder-stats.spec.md).

| Command | Result | Exit code |
|---|---|---|
| `sweep clean` | Prints usage for `clean` to stdout; deletes nothing | 0 |
| `sweep clean spotify npm` | Shows the plan, asks, then deletes | 0 |
| `sweep clean --safe` | Same, for every installed app in the safe group | 0 |
| `sweep clean spotify --dry-run` | Shows the plan and stops, without asking | 0 |
| `sweep clean podman` | Explains how to clean it by hand; deletes nothing for it | 0 |
| `sweep clean spotfy` | Error naming the unknown alias, on stderr; deletes nothing | 1 |
| `sweep clean spotify --dry-rn` | Error naming the unknown option, on stderr; deletes nothing | 1 |
| `sweep clean spotify --safe` | Error: use either aliases or `--safe`; deletes nothing | 1 |

`--safe` includes safe apps that `stats` skips because they are small; the plan lists them too.
`--dry-run` also works with `--safe`. Options can come before or after aliases.

### Example

```text
$ sweep clean spotify npm
Will delete the contents of:
  spotify  6.0 GiB  /Users/me/Library/Caches/com.spotify.client
  npm      1.0 GiB  /Users/me/.npm/_cacache
Total: 7.0 GiB

Close these apps first: spotify, npm
Delete? [y/N] y

spotify  freed 6.0 GiB
npm      freed 1.0 GiB
```

### Apps in the review group

The first version never deletes anything in the review group. It prints what to do instead:

| Alias | Advice |
|---|---|
| `podman` | Run `podman system prune` |
| `docker` | Run `docker system prune` |
| `ollama` | Run `ollama list`, then `ollama rm <model>` |
| `cypress` | Run `cypress cache prune` |
| `playwright` | Run `playwright uninstall` |
| `vscode-extensions` | Uninstall extensions in VS Code |
| `spotify-offline` | Remove downloads in Spotify |

If a command mixes both groups, such as `sweep clean npm podman`, the advice is printed and the safe
apps continue as usual.

## Requirements

### Before deleting

1. All arguments are checked before anything is measured or deleted. One wrong argument stops the
   whole command.
2. Deciding what to delete is separate from deleting it, so the plan can be tested without deleting.
3. The plan shows the full path and size of everything that will be deleted. `--dry-run` shows the
   same plan as a real run.
4. Only `y` or `yes`, in any letter case, means yes. Anything else, including an empty line or the
   end of input, cancels with exit code 0.
5. An alias given twice is cleaned once.
6. If none of the chosen apps have anything to delete, print a short message and don't ask.

### Deleting safely

7. Only paths from the known apps table can be deleted, never a path typed by the user or a
   discovered folder.
8. The contents of a listed folder are deleted, but the folder itself is kept.
9. Symlinks inside a folder are removed as links. What they point to is never touched.
10. If the listed folder, or any folder between it and the home directory, is a symlink, the path is
    skipped with a warning. Otherwise a link could send the deletion somewhere else.
11. If the home directory is unknown, empty, relative or `/`, print an error and exit with code 1
    before deleting anything.

### Errors and results

12. If something can't be deleted, print a warning with its path to stderr and continue with the
    rest.
13. If anything failed or was skipped with a warning, exit with code 1.
14. The result shows the space actually freed, measured again after deleting, not the planned size.

## Out of scope

- Deleting anything in the review group, or running tools such as `podman system prune`
- Deleting discovered folders
- An interactive picker
- Skipping the question, such as with `--yes`
- Moving files to the Trash: this frees no space until the Trash is emptied
- Detecting whether an app is running; the plan only reminds the user to close it

## Acceptance criteria

- [ ] Every row of the behavior table works as described, including stdout/stderr and exit code.
- [ ] Answering `n`, pressing Enter or closing the input deletes nothing.
- [ ] `--dry-run` deletes nothing.
- [ ] A symlink inside a cleaned folder is removed and its target is unchanged.
- [ ] A listed folder that is itself a symlink is skipped, and its target is unchanged.
- [ ] A file that can't be deleted gives a warning and exit code 1, and the rest is still cleaned.
- [ ] Usage text lists `clean`, its options and the available aliases.
- [ ] Tests that delete use only temporary folders, never the real home directory.
- [ ] `cargo test` and `cargo clippy --all-targets` pass without warnings.

## Open questions

1. **Closing apps:** is a reminder enough, or should `sweep` refuse to clean a running app? Proposal:
   start with the reminder.
2. **Discovered folders:** should there be a way to clean them, such as a config file where users add
   their own aliases? Proposal: a separate feature.
