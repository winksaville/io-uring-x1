# xtask

A Rust workspace's own tasks, run as `cargo xtask <task>`: bump the version, validate, build, run,
and install. The code names nothing of the workspace it is in, so this directory is the same in
every workspace that carries it, and each workspace's choices are settings in its root
`Cargo.toml`. `vc-x1 xtask copy` puts it into a workspace or brings it up to date, and `vc-x1
xtask diff` says what a copy would change.

`cargo xtask` is an alias in `.cargo/config.toml`, so xtask needs nothing installed. `cargo xtask
-h` lists the tasks, and `cargo xtask <task> -h` says what each does.

## Tasks

| Task | What it does |
|---|---|
| `version` | prints the workspace's version |
| `bump next`, `bump X.Y.Z` | sets the version in `Cargo.toml`, refreshes `Cargo.lock`, and removes the builds the old version left in `target/` |
| `validate smoke` | the quickest validation, at the end of a run of edits: the few tests that start the binary |
| `validate fast` | before a diff is read: the smoke, then the unit tests |
| `validate full` | after a commit: fmt, clippy, and every test, and with `--release` before a release |
| `validate list` | prints each level's commands as they will run, running nothing |
| `build` | builds a profile, `dev` by default |
| `run <args>` | builds `dev`, then runs the binary with the arguments |
| `install` | copies the binary the latest validation built onto the `PATH`, building nothing, or with `--build` one built now, untested |
| `completions` | prints the shell completion for `cargo xtask` and an alias of it |

A task that builds, validates, or installs takes `--release` or `--profile NAME`, `dev` by default,
and one that builds or installs `--bin NAME` for a binary other than the workspace's default. A
name in `[workspace.metadata.xtask.tasks]` is a task too.

## Validation

`validate <level>` runs the level's commands in order, stopping at the first failure, a level
always named, in `dev` unless `--release` or `--profile NAME`. Each level's list is xtask's default
unless the workspace's `Cargo.toml` `[workspace.metadata.xtask]` sets it, and `validate list`
prints every command each level runs, in order, running nothing:

| Level | Runs | List key, else the default |
|---|---|---|
| `smoke` | at the end of a run of edits | `validate-smoke`, else `cargo test --test smoke` when there is a `tests/smoke.rs`, else nothing but the build |
| `fast` | before a diff is read | the smoke's list, then `validate-fast`, else `cargo test --bins` |
| `full` | after a commit | `validate-full`, else fmt, clippy, and `cargo test -- --include-ignored` |

- The defaults are [defaults.toml](defaults.toml), compiled into xtask, in the syntax a workspace's
  `Cargo.toml` uses. They fit most workspaces, so a workspace sets a list only where it differs,
  and a list set replaces the default whole.
- The smoke is the few quick tests that start the binary, `tests/smoke.rs` by default, run at the
  end of a run of edits and first by the fast level, so a binary that fails to start is seen in a
  second, before the slower tests.
- The full list runs the ignored tests too, a test left out of the full validation being a gap in
  it.
- A cargo command that builds, `test`, `clippy`, `build`, and the like, is given the profile, and
  one that builds nothing, `cargo fmt`, runs as given.
- An unoptimized profile keeps the overflow checks and `debug_assert!`, and an optimized one tests
  what is installed, so before a release `validate full` runs, then `validate full --release`.
- A pass builds the profile, reusing what the tests built, and keeps each binary the tests ran in
  `target/xtask/validated/<profile>/<bin>`, recording its hash and the jj change it was built from
  in `target/xtask/validated.json`, the file `install` of that profile copies.
- Where the workspace sets `version-check`, the full validation first refuses a change to
  `xtask/`, since the landed `trunk()`, that does not raise xtask's own version.

### Your own lists

A level runs xtask's default, from [defaults.toml](defaults.toml), unless the root `Cargo.toml`
gives its list, `validate-smoke`, `validate-fast`, or `validate-full`, under
`[workspace.metadata.xtask]`. A change starts by copying the level from `defaults.toml`, whose
table is the same:

```toml
[workspace.metadata.xtask]
validate-full = [
  ["cargo", "fmt", "--check"],
  ["cargo", "clippy", "--all-targets", "--", "-D", "warnings"],
  ["cargo", "test"],
  ["cargo", "doc", "--no-deps"],
]
```

- A list set replaces the level's default whole, so it names every command the level runs, and the
  levels not set keep theirs.
- A command is an array of words, the first the program, `"cargo"` the cargo running the task, run
  with no shell, from the workspace root, in order, stopping at the first failure.
- A cargo command that builds is given the profile, `--profile dev` unless the validation names
  another, so a list names none, and a command that names its own, or is not cargo's, runs as given.
- The fast level runs the smoke's list, given or default, before its own.
- `cargo xtask validate list` prints each level's commands as they will run, the first line naming
  the lists the manifest sets, so a list is checked before it is run.
- `defaults.toml` is the workspace's, brought by `vc-x1 xtask copy` with the rest of `xtask/` as a
  base, and a workspace may change it, as it may any of `xtask/`. A later copy then names the change
  as a local one, refused unless `--force`, which replaces it.

## Install

`install` copies the binary the latest validation built into cargo's bin directory,
`$CARGO_HOME/bin` or `~/.cargo/bin`, and builds nothing, so the file placed is the one the tests
ran.

- It copies when the kept file's hash is still the recorded one and it was built clean from `@-`,
  `@` empty then and now, and refuses otherwise, naming what to run. An edit after the validation
  leaves `@` dirty, which is refused, so the build placed is the commit its version names.
- `install --dirty` places a build validated with edits in `@`, as it is, its version ending
  `.dirty`, and the line it prints says so. `@` must still hold those edits: the record keeps `@`'s
  commit id, which jj changes with every edit, so any edit since asks for the validation again, and
  so does a file `cargo fmt` rewrote while the validation ran.
- No dirty build takes the release's plain name in cargo's bin directory, whatever the flags:
  `install --release --dirty` takes `--dir` or `--dst-name`, and the refusal prints the kept file's
  path and the two commands that copy it by hand, renamed into place.
- `dev` is the default, so the plain name is replaced only by `install --release`.
- `--dst-name DST_NAME` names this one copy, `--dir` still the directory, so a release build sits
  beside the plain name, `install --release --dst-name app-rel`, with `install-names` unchanged.
- The name is `install-names`' for the profile, else the binary's for `release` and
  `<bin>-<profile>` for any other, so a dev build sits beside the release.
- The copy is a temporary file renamed into place, so a running copy of the old binary keeps
  running, and the installed binary's `-V` is printed.
- `install --build` builds the profile now, as `build` does, and copies that binary, reading and
  writing no record. It is the way on when no validation built one, after a `cargo clean` say,
  and the line it prints says the build is untested. Edits in `@` are built too, the version then
  ending `.dirty`. A refusal of the plain `install` names it beside the validation to run.

## The build's provenance

Every task that runs cargo passes `XTASK_BUILD_COMMIT`, the commit id of `@-`, and
`XTASK_BUILD_STATE`, `clean` when `@` is empty and `dirty` when it holds edits. A `build.rs` may
compile them into a banner, `<version>+<commit>`, rerunning when they change. A squash rewrites
`@-`, so each build of a review names the commit it was made from, and `install` refuses a dirty
build, whose version would name a commit not holding what was built, unless `--dirty` or `--build`
asks for one, marked `.dirty`. With no jj repo nothing is passed.

## Settings

`[workspace.metadata.xtask]` in the root `Cargo.toml`, every key optional, each shown here with
its default where it has one:

```toml
[workspace.metadata.xtask]
default-bin = "app"              # the binary a task takes when --bin names none
version-check = true             # where xtask is developed, refuse an unraised change to xtask/
validate-smoke = [               # the smoke's list, run first by fast too
  ["cargo", "test", "--test", "smoke"],
]
validate-fast = [
  ["cargo", "test", "--bins"],
]
validate-full = [
  ["cargo", "fmt"],
  ["cargo", "clippy", "--all-targets", "--", "-D", "warnings"],
  ["cargo", "test", "--", "--include-ignored"],
]

[workspace.metadata.xtask.install-names]
dev = "{bin}-dev"                # `{bin}` is the binary's name
release = "{bin}"

[workspace.metadata.xtask.tasks]
docs = [["cargo", "doc", "--no-deps"]]
```

- `validate` and the `profiles` table, read before the levels, are refused naming what replaced
  them, `validate-full` and the command's own `--release` or `--profile NAME`.
- A command is an array of words, the first the program, `"cargo"` the cargo running the task. It
  runs with no shell, from the workspace root.
- `dev` and `release` are Cargo's built-in profiles. Any other profile named here is declared in
  the root `Cargo.toml` as `[profile.<name>]`, which is also where a change to `dev` or `release`
  goes, a package's own included.
- The default binary is `--bin`, else `default-bin`, else the root package's `default-run`, else
  the workspace's one binary.
- `validate` and `install` hash the kept binary, and a debug build runs to hundreds of MB, so the
  root `Cargo.toml` is best given `[profile.dev.package.xtask] opt-level = 3`, xtask's own code
  optimized and its dependencies not. A copy of `xtask/` does not carry it, being the root's.

## Its own version

`[package] version` in `xtask/Cargo.toml` is xtask's, never the workspace's. A copy compares it:
a newer source replaces the copy, an older one is refused, and files that differ at the same
version are a local change, refused. So it is raised whenever a file in `xtask/` changes, once per
landed change, the patch for a fix and the minor for a feature, which `version-check` enforces
where xtask is developed.
