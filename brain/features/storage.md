# Storage

On the page, sort disks by fullness, space above reserve or machine. Focus or select a disk path to see its size, use and reserve. The bar above the list colours used space by machine. The last readings of silent machines appear separately and do not count towards free space.

`skep storage` looks for folders that can be made again or are no longer needed. It
only lists them. `[storage]` in `config.toml` sets where to look and from which size:

```toml
[storage]
look_in = ["~/repos"]
at_least = "256M"
```

It goes six folders deep, never through a symbolic link, and not into what it found.

| What | Recognised by |
|---|---|
| Rust build output | `target` with a `CACHEDIR.TAG` |
| Node packages | `node_modules` |
| Next.js build output | `.next` beside `package.json` |
| PHP packages | `vendor` beside `composer.json` |
| Gradle build output | `build` or `.gradle` beside `build.gradle` |
| Python packages | `pyvenv.cfg` |
| Cache | any other folder with a `CACHEDIR.TAG` |
| Merged worktree | clean, worked in, no commit that the default branch of `origin` lacks |
| Worktree, its remote branch is gone | clean, and `git fetch --prune` removed its upstream |

Output of the same kind is summed per project. A merged worktree counts whole, with
its build output. Files with several names count once. On btrfs, files shared between
copies count each time, so the space won can be less.

The last use is the newest change of the git index, `HEAD` or the folder.

The [agent](hub.md) searches every six hours in the background with the lowest
priority. The result is kept in `$XDG_STATE_HOME/skep/storage/storage.json`.

## Clean up from the page

On a trusted machine enable `allow_actions = true` under `[hub]` and
`allow_cleanup = true` under `[storage]`. The agent checks both before
deleting anything. The next scan supplies paths. Run `skep storage` for a
fresh scan sooner. The CLI itself only measures folders.

Select **Clean up** on Storage or a machine. Each group offers up to 16
eligible paths. Confirm one exact folder on one machine. Deletion is permanent.
The page can offer less than the group's total size. The next report shows
what remains and the next scan measures it again.

- Output must still match its original kind and be ignored by Git, with no
  tracked files. Node packages also need a neighbouring `package.json`.
  Git cleans only that output path.
- A linked worktree must still be clean and merged into the local copy of
  the default branch of `origin`. A missing upstream alone never qualifies.
  Worktrunk (`wt`) removes the whole checkout, **including ignored files**,
  in the foreground with hooks off and keeps the branch.

The agent checks its saved paths, folder identity and modification time,
configured roots, mounts and skep jobs again. A scan that overlaps a
deletion cannot put the deleted entry back. It checks the branch and commit
of a worktree too. Stop other programs using a folder first. Skep cannot see
every writer or detect every edit inside a generated directory.

## Sources

- [src/storage.blood](../../src/storage.blood) `read`, `output`, `spent`
- [src/agent.blood](../../src/agent.blood) `keep_searching`
- [src/cleanup.blood](../../src/cleanup.blood) `clean`, `erase`
- [src/storage_checks.blood](../../src/storage_checks.blood)
