# Contributing

How to build, test, and change io-uring-x1, for a person or an agent. What io-uring-x1 is is in
[README.md](README.md), and how a change is made is in [AGENTS.md](AGENTS.md#cycle-protocol).

## Tasks

The project's tasks, in the order a change uses them, each named by its first column, the name the
agent-files use for it.

- The commands are the workspace's own `cargo xtask`, the `xtask/` package, which needs nothing
  installed. `cargo xtask -h` lists its tasks, and [xtask/README.md](xtask/README.md) is its
  reference.
- `xtask/` is vc-x1's, unedited, updated by `vc-x1 xtask copy --from ../vc-x1`. A setting of ours
  goes in `Cargo.toml`'s `[workspace.metadata.xtask]`, never in `xtask/`.
- The tests set up real io_urings, so they need a Linux kernel that allows it.

| Task | What it does | When | Command |
|---|---|---|---|
| bump | sets the version in `Cargo.toml`, refreshes `Cargo.lock`, and removes the old version's builds ([Suffix scheme](agent-data/versioning.md#suffix-scheme)) | first, at each commit of a cycle, run by `vc-x1 rung next --ver` | `cargo xtask bump next`, or `bump X.Y.Z` |
| format | formats the code | before a diff is read, so validate changes nothing after | `cargo fmt` |
| validate fast | runs the library's and the binaries' unit tests, changing no file, in `dev` | before a diff is read, a rung's or a fix's | `cargo xtask validate fast` |
| install review | builds the working copy now and installs it as `io-uring-x1-dev`, untested | before a diff is read, so the reviewer runs the diff's code | `cargo xtask install --build` |
| validate | formats, runs the lints with warnings denied, and runs every test, in `dev`, keeping the dev binary | after each commit and each squash, before its test | `cargo xtask validate full` |
| install | copies the dev binary the latest validation kept into `~/.cargo/bin` as `io-uring-x1-dev`, building nothing | after the validation of a rung's commit, and of each squash | `cargo xtask install` |
| validate closing | runs validate's list in `dev`, then again in `release`, keeping both binaries | at the closing, before its review | `cargo xtask validate full`, then `cargo xtask validate full --release` |
| install release | copies the release binary validate closing kept into `~/.cargo/bin` as `io-uring-x1` | after a Land, on the user's word | `cargo xtask install --release` |
| run | builds the dev binary, then runs it with the arguments, no `--` needed | to try the change | `cargo xtask run [ARGS]` |
| test | builds and runs the tests named | to run one test, or the tests matching a filter | `cargo test [FILTER]` |

`io-uring-x1 -V` prints the version and not the commit it was built from, so a rung's builds before
and after a fix read the same
([feat: name the build's commit in -V](TODO.md#feat-name-the-builds-commit-in--v)).

## Agents

What an agent working here reads beyond the agent-files, read at acquaint after `custom.md`
([Acquaint](AGENTS.md#acquaint)). It is the project's layer over the agent-files, committed, so
every clone has it, and a workspace's `custom.md`, local and gitignored, overrides it.

- Agent-files: the version this project carries is named by `agent-data/agent-files-v*`, adopted
  from vc-x1 unedited. `vc-x1 agent-files diff --from ../vc-x1` compares the two.
