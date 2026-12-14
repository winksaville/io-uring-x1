# Todo and cycle record

This file contains near term tasks with a short description and reference links to more details.
Its shape is [Todo format](agent-data/notes.md#todo-format).

## Continuation notes

Where the agent was, for the agent that comes next. Ephemeral, never a record, read first at
acquaint, acted on, and reset to `_None._` by the reader.

- Messages: two threads of vc-x1-messages are pending for this project, read from the clone in
  `tmp/`. `m-13` takes our `done` and is ours to close, its fix landed. `m-15` takes our `done`, the
  shared clone's path being updated by this cycle. Each write is a push, the user's to approve.

## In Progress

A cycle's record has one home at a time, and while the cycle runs this is it. The block's shape is
the specimen in [cycle-model.md](agent-data/cycle-model.md), and the rules are in [The In Progress
block](agent-data/notes.md#the-in-progress-block).

### agent-files(adoption): v0.3.3

#### Problem

The workspace carries the agent-files `v0.3.1-13` draft. `v0.3.3` hands every build, validate, and
install to the project's own tasks and names them from a `CONTRIBUTING.md`, which this project does
not have. Its xtask has no build or install task and one validation level of the three the rules
name, and `.vc-config.md` still holds the tables of `vc-x1` commands since retired.

#### Solution

Take the `v0.3.3` set as vc-x1 has it, and bring the project up to what it asks: vc-x1's `xtask/`
copied verbatim in place of ours, `xtask-lib` removed with it, the config's retired tables dropped
and its `bump` named, and a `CONTRIBUTING.md` with the project's tasks and what its agents read.

#### Acceptance check

- `vc-x1 agent-files diff --from ../vc-x1` and `vc-x1 xtask diff --from ../vc-x1` both exit zero.
- `cargo xtask validate full` and `cargo xtask validate full --release` pass.
- `cargo xtask install` places `io-uring-x1-dev`, and its `-V` prints the version in `Cargo.toml`.
- `vc-x1 check config` passes, and no file outside the records names `xtask-lib`, `vc-x1 build`, or
  `vc-x1 install`.
- Every command in `CONTRIBUTING.md > ## Tasks` is one `cargo xtask -h` or cargo itself has.

#### Deliberation

- One cycle: the agent-files and the tasks they name land together.
  - Apart, `main` would carry rules citing tasks and a file that do not exist.
- The set in the opening: the agent-files are committed with the plan, not by a rung.
  - The cycle runs by these rules from its first commit, and the copy is verbatim, so there is
    nothing in it to review apart from the choice to take it.
- A verbatim xtask: `xtask/` is vc-x1's, unedited, and what is this project's goes in `Cargo.toml`'s
  `[workspace.metadata.xtask]`.
  - `vc-x1 xtask copy` then brings later versions, where an edit here would make each a merge.
  - A trial copy of this workspace passed `validate full` with the defaults, so no list is set.
- No `xtask-lib`: the copied xtask holds its own tasks and depends on no library of ours.
  - Four Todos go with it. Build and install by xtask, and completion handed to the binary, are what
    the copy does. Typed cargo metadata and sharing the library were about the code removed.
- Validation that formats: `validate full` runs `cargo fmt`, where ours only checked the format.
  - The per-rung flow formats before the diff is read, so the full run has nothing left to rewrite.
- The commit in `-V` is left out: the rules' install names `@-`'s commit, and this binary prints the
  version alone.
  - It needs a `build.rs`, a change to the artifact and not to the adoption, so it is a Todo. Each
    rung has its own version until then.

#### Rungs

The rung subsections, in the ladder's order. The ladder itself is in `zTOC.md > ## Ladder`.

##### agent-files(adoption): v0.3.3 (opening)

The cycle's first commit, carrying its plan and the `v0.3.3` agent-files, so the rungs after it run
by the rules they adopt.

##### build: replace our xtask with vc-x1's

Our xtask cannot build or install and has no smoke, fast, and full levels. `vc-x1 xtask copy` puts
vc-x1's in its place, `xtask-lib` and its workspace member go, xtask is optimized in dev for the
hashing it does, and the Todos the copy answers are deleted.

##### chore: drop the config's retired tables

`.vc-config.md` configures `vc-x1 build` and `vc-x1 install`, which refuse to run. `[build]`,
`[install]`, and `[profile.*]` go, and `[version]` gains the `bump` that `rung next --ver` runs.

##### docs: add CONTRIBUTING.md

The agent-files find the project's tasks and its agents' reading in a file that is not there. It is
written from the set's starter, the README's tasks section points to it, and the README's claim that
zc-ring-x1 is a sibling path is corrected. `custom.md`, ignored and so in no commit, drops what is
out of date or now in `CONTRIBUTING.md`.

##### agent-files(adoption): v0.3.3 (closing)

Closing out the cycle.

## Waiting

Important work that cannot start yet. Each entry names what it waits on, in a form that can be
checked, and the rank it takes in `## Todo` once unblocked. Every opening checks each condition and
promotes what is met ([Opening](AGENTS.md#opening)).

_None._

## Todo

Entries are in priority order, the first highest, and reprioritizing is moving an entry. Each is a
`###` heading, so a citation is a link to its anchor. Long-tail entries live in
[todo-backlog.md](notes/todo-backlog.md). Use the [Prose form](agent-data/prose.md#prose-form).

### feat: build and install by cargo xtask

`[build]`, `[install]`, and `[profile.*]` in `.vc-config.md` are the project's knowledge in vc-x1's
config, as `[validate]` was before `cargo xtask validate`. Move them into xtask, `cargo xtask install
--profile dev` for one, with a `custom.md` override where the agent-files name `vc-x1 install`.

### feat: name the build's commit in -V

`io-uring-x1 -V` prints the version alone, so two builds of one rung, before and after a fix, read
the same. A `build.rs` compiles in `XTASK_BUILD_COMMIT` and `XTASK_BUILD_STATE`, which every xtask
build passes, and `-V` prints `<version>+<commit>`, `.dirty` after it when `@` held edits.

### feat: io-uring-x1 completes its own flags

`io-uring-x1` has a CLI, `--sq-entries` and `--cq-entries`, and no completion. Give it clap's
`CompleteEnv`, as xtask has, so `source <(COMPLETE=bash io-uring-x1)` registers it, and
`io-uring-x1-dev` its own the same way. The depths complete to the powers of two up to the kernel's
limits, 32768 for the SQ and 65536 for the CQ, the values the kernel rounds to. It needs
`clap_complete` with `unstable-dynamic`, as xtask's does.

### feat: cx run hands completion to the binary

Once the binary's arguments have begun, `cargo xtask run` completes nothing, where it could ask the
binary. In `xtask-lib`'s `run`, run the built `target/debug/<bin>` with `COMPLETE=bash`, the words
after `run` given with the binary's name first, and relay its answer, so `cx run --sq-entries <tab>`
offers the depths. A tab never builds: no binary built, no completion, and one a build behind
completes a build behind. Waits on `feat: io-uring-x1 completes its own flags`, and serves any
binary with `CompleteEnv`.

### refactor: read cargo metadata into typed structs

`xtask-lib`'s `run` reads `cargo metadata` as a `serde_json::Value`, indexed by name, so a typo or a
schema change reads as a silent `Null`, and `binaries` falls back with `unwrap_or(&empty)` twice.
Deserialize into `Metadata`, `Package`, and `Target` structs with serde's derive, owned `String`s,
so a missing field is a parse error and the fallbacks go. Clarity, not speed: the parse is
microseconds beside the `cargo metadata` process.

### feat: share the xtask library across repos

This cycle makes xtask a library within this workspace. Moving it into its own repo, a git or path
dependency, lets vc-x1, whose xtask this one was modelled on, and other projects use one copy.

## Ideas

Items not yet solid enough for `## Todo`. Triaged at the next opening: promote, fold into a
picked-up cycle, or drop.

## Bugs

_See [bugs.md](notes/bugs.md).

## Closed

The last cycle's finished record, moved here whole by its closing commit and deleted by the next
opening ([Cycle-record](AGENTS.md#cycle-record)).

# References
