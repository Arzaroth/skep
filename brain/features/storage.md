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

## Sources

- [src/storage.blood](../../src/storage.blood) `read`, `output`, `spent`
- [src/agent.blood](../../src/agent.blood) `keep_searching`
- [src/storage_checks.blood](../../src/storage_checks.blood)
