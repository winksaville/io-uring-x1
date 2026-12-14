# Todo and cycle record

This file contains near term tasks with a short description and reference links to more details.
Its shape is [Todo format](agent-data/notes.md#todo-format).

## Continuation notes

Where the agent was, for the agent that comes next. Ephemeral, never a record, read first at
acquaint, acted on, and reset to `_None._` by the reader.

_None._

## In Progress

A cycle's record has one home at a time, and while the cycle runs this is it. The block's shape is
the specimen in [cycle-model.md](agent-data/cycle-model.md), and the rules are in [The In Progress
block](agent-data/notes.md#the-in-progress-block).

_No cycle currently in progress._

## Waiting

Important work that cannot start yet. Each entry names what it waits on, in a form that can be
checked, and the rank it takes in `## Todo` once unblocked. Every opening checks each condition and
promotes what is met ([Opening](AGENTS.md#opening)).

_None._

## Todo

Entries are in priority order, the first highest, and reprioritizing is moving an entry. Each is a
`###` heading, so a citation is a link to its anchor. Long-tail entries live in
[todo-backlog.md](notes/todo-backlog.md). Use the [Prose form](agent-data/prose.md#prose-form).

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

## Ideas

Items not yet solid enough for `## Todo`. Triaged at the next opening: promote, fold into a
picked-up cycle, or drop.

## Bugs

_See [bugs.md](notes/bugs.md).

## Closed

The last cycle's finished record, moved here whole by its closing commit and deleted by the next
opening ([Cycle-record](AGENTS.md#cycle-record)).

### agent-files(adoption): v0.3.3

#### Problem

The workspace carries the agent-files `v0.3.1-13` draft. `v0.3.3` hands every build, validate, and
install to the project's own tasks and names them from a `CONTRIBUTING.md`, which this project does
not have. Its xtask has no build or install task and one validation level of the three the rules
name, and `.vc-config.md` still holds the tables of `vc-x1` commands since retired.

#### Solution

The `v0.3.3` set is taken as vc-x1 has it, and the project has what it asks for. vc-x1's `xtask/`,
unedited, replaces ours and `xtask-lib`. Both configs are in the style `vc-x1 config` prints,
without the retired tables and with `bump` named. `CONTRIBUTING.md` names each task as the
agent-files do, with its command.

#### Acceptance check

- `vc-x1 agent-files diff --from ../vc-x1` and `vc-x1 xtask diff --from ../vc-x1` both exit zero.
- `cargo xtask validate full` and `cargo xtask validate full --release` pass.
- `cargo xtask install` places `io-uring-x1-dev`, and its `-V` prints the version in `Cargo.toml`.
- `vc-x1 check config` passes, and no file outside the records names `xtask-lib`, `vc-x1 build`, or
  `vc-x1 install`.
- Every command in `CONTRIBUTING.md > ## Tasks` is one `cargo xtask -h` or cargo itself has.

Passed at the closing, the install run at each rung, since it takes a build of a commit and not of
the closing's edits.

#### Deliberation

- One cycle: the agent-files and the tasks they name land together.
  - Apart, `main` would carry rules citing tasks and a file that do not exist.
- The set in the opening: the agent-files are committed with the plan, not by a rung.
  - The cycle runs by these rules from its first commit, and the copy is verbatim, so there is
    nothing in it to review apart from the choice to take it.
- A verbatim xtask: `xtask/` is vc-x1's, unedited, and what is this project's goes in `Cargo.toml`'s
  `[workspace.metadata.xtask]`.
  - `vc-x1 xtask copy` then brings later versions, where an edit here would make each a merge.
  - The one list set is `validate-fast`. Its default, `cargo test --bins`, leaves out the library's
    tests, where the ring and the driver are. The other levels are the defaults.
- No `xtask-lib`: the copied xtask holds its own tasks and depends on no library of ours.
  - Four Todos go with it. Build and install by xtask, and completion handed to the binary, are what
    the copy does. Typed cargo metadata and sharing the library were about the code removed.
- Validation that formats: `validate full` runs `cargo fmt`, where ours only checked the format.
  - The per-rung flow formats before the diff is read, so the full run has nothing left to rewrite.
- The configs replaced, not trimmed: the new style comes in with the retired tables' removal.
  - The file is edited once, and the merge is `[version]` alone, every other setting of ours being
    in the new output or at its default.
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

* xtask is vc-x1's directory as it is, so its own version says which copy this is and `vc-x1 xtask
  diff` says whether it is still one.
  - validation has three levels, and the full one formats where ours only checked the format
  - install copies the binary the last validation kept, so what is installed is what was tested
  - a binary that answers clap's completion requests completes after `cargo xtask run`
* `validate-fast` adds `--lib` to the default, so a review's validation runs the ring's and the
  driver's tests. `smoke` has no test of ours to run, so it is a build.

##### chore: move the configs to the new style

Both repos' `.vc-config.md` are in the old style, one fence with its documentation in comments, and
hold tables of `vc-x1` commands that refuse to run. Each is replaced by what `vc-x1 config -s work`
and `-s agent` print, our settings merged in, `[version]` gaining the `bump` that `rung next --ver`
runs.

* The documentation is prose and each table has a fence of its own, so a setting is made by
  uncommenting its line, and a later config is merged by carrying over the uncommented lines alone.
  - the settings before and after, read as TOML, differ by the retired tables and by `bump`
* One edit to what `vc-x1 config` prints, beside the merge: its first line names this machine's path
  and says later settings are not shown, so a plain "This workspace's configuration" replaces it.
  - each repo's config is printed by its own `-s`, since the two together in one file would define
    `[repos]` twice

##### docs: add CONTRIBUTING.md

The agent-files find the project's tasks and its agents' reading in a file that is not there. It is
written from the set's starter, the README's tasks section points to it, and the README's claim that
zc-ring-x1 is a sibling path is corrected. `custom.md`, ignored and so in no commit, drops what is
out of date or now in `CONTRIBUTING.md`.

* The tasks have one home: the README says how to run it and points at the table, and the table
  names each task as the agent-files do, so a rule's "validate fast" is found by its name.
* `custom.md` is left with the messaging rule alone.
  - messaging is the family's, and `CONTRIBUTING.md` is in anyone's clone, so it is not there
  - the validation override described the xtask that is gone
  - the long-output commands are ones the agent-files' own rule covers, a validation, build, or test
    run, and an unbounded log or diff
* The table has no smoke: with no `tests/smoke.rs` it is a build, which validate fast does.

##### agent-files(adoption): v0.3.3 (closing)

Closing out the cycle.

* A copied default is checked against this project's shape, not only run: xtask's fast level passed
  while leaving out the library's tests, where the ring and the driver are, and the count of tests
  showed it, not the result.
* A message to `everyone` names no member, so a search for this project's name missed vc-x1's
  request for this adoption until the closing. Reading the open threads found it.

# References
