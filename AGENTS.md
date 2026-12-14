# AGENTS.md - Agent Instructions

The universal core of the agent instructions: the dual-repo model, the hard rules, the cycle
protocol, and a map of the rest. One of the [agent-files](#terminology), carried by every adopter.
The rules are an index: each is a sentence and a link to the section that holds it, and a
section's why is in [rationale.md](agent-data/rationale.md) under the mirrored heading.

## Terminology

Repos: the two repos of [the dual-repo model](#the-dual-repo-model), "work-repo" and "agent-repo",
always hyphenated.

Agent-files: the instruction set an agent reads, `AGENTS.md` and `agent-data/*`. `TODO.md` is not
one, since its content is the project's record, but the agent-files require that there is one, of
the shape in [Todo format](agent-data/notes.md#todo-format), and a `zTOC.md` beside it holding the
cycle's ladder and the files worth knowing ([zTOC format](agent-data/notes.md#ztoc-format)). They
require a [CONTRIBUTING.md](CONTRIBUTING.md) too, the project's tasks and what its agents read,
under the headings `## Tasks` and `## Agents` ([CONTRIBUTING.md](#contributingmd)).

Agent-files version: the set's own version, `vX.Y.Z`, the name of an empty
`agent-data/agent-files-vX.Y.Z` file, bumped by `agent-files` proposal cycles and copied by
adoptions ([Agent-files version](agent-data/versioning.md#agent-files-version)).

Set: the agent-files as an adopter carries them, the copy a new repo starts from, by `vc-x1 init
--from <adopter>`, which copies what the adopter's `file-set.toml` lists. `scripts/vc-dr-apply.sh`
applies it too, from that adopter's working copy or with `--landed` from its `main`, until the
cycle that retires it.
Adopter: a project carrying a copy of the set.
Proposer: the adopter a proposal comes from. There is no maintainer and no template repository, only
adopters and proposers, and the copy a proposal starts from is whichever adopter's the proposer
took.

Cycle: one change, run from its plan to its closing as one commit or a ladder of them, each made by
`vc-x1 cycle`, whose stages are its subcommands, and `vc-x1 rung`, a rung's acts
([Cycle protocol](#cycle-protocol)). A single-step cycle is one commit and a multi-step one more,
the shape said by the stage that ends it, `cycle close` and its option
([Cycle shape](#cycle-shape)). Both run on a bookmark, and each commit is draft-pushed as it is
made unless the user decides otherwise.

Land: the sequence that makes a cycle permanent, on the user's go at the close-out: sync, integrate,
publish ([Land](agent-data/jj.md#cycle-bookmarks-create-and-land)). Install is a task of its own
after it ([Close-out](#close-out)). `vc-x1 cycle land` names its integrate step alone, and a rule
writes "Land" for the sequence and `cycle land` for the command. Land is onto the cycle's target, a
fast-forward unless the user asks for a merge.
Before it the cycle is a draft on its bookmark, after it the commits are permanent.

Target: the bookmark a cycle lands on, named on the command each time, `cycle land <target>` and
a trapezoid's `cycle close <target>`, stored nowhere, and never assumed, since a bookmark made is
likely, not certainly, the one a cycle lands on. `main` by convention, and a release branch is a
target as much as `main` is.

Draft push and publish: the two kinds of push. A draft push is of the cycle's own bookmark, made
by default with each commit, the opening, every rung, and the closing, and leaves the cycle a
draft. The publish is the Land's push of the target, which makes the cycle permanent and removes
the draft.

Trapezoid: the default close-out shape, a merge commit whose first parent is the target's line and
whose second is the cycle's ladder ([Close-out shapes](agent-data/jj.md#close-out-shapes)). Names
both the merge commit and the figure the graph draws around it.

Artifact: the work-repo's built product, installed under its plain name, `<name>`, by the install
release task after the Land, from the build validate closing passed on. A cycle runs its own dev
build, installed beside it as `<name>-dev`
([Dev artifact name](agent-data/versioning.md#dev-artifact-name)).

Rationale: a rule's why, in [rationale.md](agent-data/rationale.md) under the heading that mirrors
the rule's, reached by `[why](agent-data/rationale.md#<same-slug>)`. Read when changing a rule,
not when following one.

## The dual-repo model

Two separate jj-git colocated repos ([jj.md](agent-data/jj.md)), located by a `.vc-config.md`,
never by the current directory ([.vc-config.md](agent-data/jj.md#vc-configmd),
[why](agent-data/rationale.md#the-dual-repo-model)):

1. Work-repo: the project's work product. Its directory is the workspace root, the directory
   holding the work-repo's `.vc-config.md`, whose `[repos] work` is `"."`.
2. Agent-repo: the agent's session data, in the directory that file's `[repos] agent` names, a
   path relative to the workspace root or an absolute one, so it may sit anywhere. Written
   `<agent-dir>` wherever a command below needs it, and reached by Claude Code through a symlink
   at `~/.claude/projects/<mangled-project-path>`, which `vc-x1 init` creates for a dual
   workspace and `vc-x1 symlink` creates on demand.

## Rules

The rules, indexed: each a one-sentence summary and a link to the section that states it, this
file's rules first and then the outer files' in their order ([why](agent-data/rationale.md#rules)).
The section is the rule, the sentence its handle. None is absolute: a rule bends only when the
user says so explicitly, at the moment or as a scoped delegation ([Stop and ask](#stop-and-ask) is
the path), and the exception is recorded in the cycle's records, naming what the bend covers and
what it does not, so a waiver over a cycle's pushes says whether Land is inside it. No rule bends
silently.

- Read custom.md first: when a `custom.md` exists, the agent must read it first, it overrides
  anything in the agent-files, and it holds what is local to the workspace
  ([custom.md](#custommd)).
- The project's layer: a committed `CONTRIBUTING.md`, required, holds the project's tasks and what
  its agents read, every clone carrying it, and `custom.md` overrides it
  ([CONTRIBUTING.md](#contributingmd)).
- Acquaint before work: a session acquaints first, and what its repo check finds is reported and
  left as found until the user says how to proceed ([Acquaint](#acquaint)).
- Sync where `main` matters: a look at acquaint and a sync at the opening, the closing, and Land,
  each reported, and a repo held back stops the step ([Sync](#sync)).
- A session's rules are its own agent-files: the ones it started in, binding in every repo it
  writes, and another repo's rules bind only by delegation
  ([A session's rules are its own agent-files](#a-sessions-rules-are-its-own-agent-files)).
- Bookmark per cycle: a cycle runs on one topic bookmark in the work-repo, and `main` advances
  only when the cycle lands ([Cycles run on a bookmark](#cycles-run-on-a-bookmark)).
- One commit or a ladder: `cycle close <target>` makes a ladder's closing, a trapezoid by default,
  `--linear` a plain one, and `--squash` the cycle one commit, its agent side re-pointed
  ([Cycle shape](#cycle-shape)).
- Recipes: each shape's commands in order, a command defined by its `--help`
  ([Recipes](#recipes)).
- Pushed by default: each commit of a cycle is draft-pushed as it is made, so a copy is off the
  machine after every step, and the user's word makes a cycle local
  ([A cycle is pushed by default](#a-cycle-is-pushed-by-default)).
- Read the step before the action: [The per-rung flow](#the-per-rung-flow) before commit work,
  [Before any push](#before-any-push) before a push, from the file, not from memory.
- Commit by the tool: a cycle's commits are made only by `vc-x1 cycle` and `vc-x1 rung`, the plan by
  `cycle plan commit`, a rung by `rung commit` and its fixes by `rung squash`, and the end by
  `cycle close`
  ([Committing vs pushing](#committing-vs-pushing)).
- The ladder is the tool's: a rung is written once, as its heading under `#### Rungs`, and no
  marker is typed, `rung next` marking a rung `(current)` until the next `rung next`, its review
  commit included ([Cycle-record](#cycle-record)).
- The version is the project's: `vc-x1` never writes it, `--ver` running the project's own bump at a
  step's start, and it refuses a commit that leaves it unchanged when the config asks
  ([The per-rung flow](#the-per-rung-flow)).
- Approval per push: only a push publishes, and every push needs the user's explicit approval, or an
  explicit waiver, a commit's approval covering its draft push, and the agent names what it pushes
  ([Before any push](#before-any-push)).
- Hard stop after the publish: after the Land's publish nothing until the user speaks, unless an
  explicit waiver, and a draft push stops nothing ([At rest](#at-rest)).
- One command per invocation: no bundled steps, except a genuine pipeline or a tight pair
  ([Working practices](#working-practices)).
- Exit status: the command under test runs bare and last, `set -o pipefail` first when piped, and
  `bash-guard.sh` denies the masks it can see ([Working practices](#working-practices)).
- Long output: a command known to print more than the Bash tool returns keeps its output in a file
  and shows its tail, and a pass is its exit status ([Working practices](#working-practices)).
- Stop and ask: on ambiguous input, on any deviation from the agreed plan, and when 5+ minutes
  on a simple task has produced no progress ([Stop and ask](#stop-and-ask)).
- Changing the agent-files: a change to the rules is tried in the local copy, then proposed as one
  set of diffs, which an adopter accepts as is, negotiates, or declines
  ([Changing the agent-files](#changing-the-agent-files)).
- vc-x1, then jj, never git: in a cycle version-control operations use vc-x1, a write by raw jj
  being a vc-x1 gap filed as a Todo, and read-only jj stays for inspection and recovery
  ([jj basics](agent-data/jj.md#jj-basics)).
- No hand-written trailers: the tool stamps the trailers, never write one by hand
  ([ochid trailers](agent-data/jj.md#cross-repo-linking-ochid-trailers)).
- No re-describe without coordinating: never `jj describe` a published or trailer-carrying
  commit ([Re-describing](agent-data/jj.md#re-describing-coordinate-first-and-keep-the-trailer)).
- Prose style: durable text is in the prose form, typeable punctuation included
  ([Prose form](agent-data/prose.md#prose-form)).
- One title per step: the ladder rung and the commit title are verbatim identical
  ([Conventional-commit shape](agent-data/prose.md#conventional-commit-shape-ladder--commit)).
- Alert on unwrap: say so when introducing an `unwrap` / `expect` / `unwrap_or*` site, with its
  `// OK: ...` comment ([`// OK` comments](agent-data/code.md#-ok--comments-on-unwrap-calls-rust)).
- Dogfood: a cycle that changes the tool it runs runs its own dev build for its stages, rungs, and
  Land, strongly recommended, the plain name the fallback
  ([Dev artifact name](agent-data/versioning.md#dev-artifact-name)).

## Acquaint

What a session does first, at its start and whenever the user says "acquaint" or "reacquaint",
in this order ([why](agent-data/rationale.md#acquaint)):

1. custom.md and CONTRIBUTING.md: when there is a `custom.md`, read it, then
   [CONTRIBUTING.md > ## Agents](CONTRIBUTING.md#agents), and do what they ask for at acquaint
   ([custom.md](#custommd), [CONTRIBUTING.md](#contributingmd)).
2. Hooks: `bash agent-data/hooks.sh check`, and what it finds missing, different, or
   unregistered is reported for the user to install ([Working practices](#working-practices)).
3. Tools: `vc-x1 -V` and `vc-x1-dev -V`, both reported, and a dev build newer than the plain one
   is the one the session runs, strongly recommended and the user's to decline
   ([Dev artifact name](agent-data/versioning.md#dev-artifact-name)).
4. Repo check: look at each repo of the workspace for the four findings below, and report what is
   found before anything else. Nothing is opened, pushed, rebased, committed, or discarded until
   the user says how to proceed.
   - Not up to date: a repo whose `main` is behind, ahead of, or diverged from its remote's, as
     the look reports it ([Sync](#sync)), run again with `--bookmark <bookmark>` when a cycle is
     in flight. A look that fails is reported as the check not made.
   - Uncommitted work: a work-repo `@` that is not empty, as `jj st` prints it. What the
     continuation notes account for, the notes themselves or a rung in flight they describe, is
     theirs to direct at step 5, and any other change is a finding. The agent-repo's `@` holds the
     session's own data and is never one.
   - Work off `main`: commits on a bookmark, a cycle's or any other, that do not descend from the
     remote's `main`. The user is told, and a rebase onto `main` is suggested.
   - Conflicts: a conflicted commit or working copy, as `jj st` and `jj log -r 'conflicts()'` show
     them. The acquaint stops there and the user is informed.
5. TODO.md: read the acquaint slice
   ([File reads](agent-data/notes.md#file-reads-read-the-slice-you-need)), the continuation notes
   first, each acted on, filed or kept, and the section reset
   ([Todo format](agent-data/notes.md#todo-format)).
6. Report: say where things stand, the cycle in flight, its ladder in `zTOC.md`, or the top of `##
   Todo`, and wait.

## Sync

One command, `vc-x1 sync -s b`, brings both repos up to date, each `main` at the commit
its remote's `main` is at. It runs at the moments a cycle depends on `main`, and what it prints
is reported ([why](agent-data/rationale.md#sync)):

- Acquaint looks: with `--dry-run`, which moves nothing, so each repo is reported as found.
- Opening syncs: as its first step, which is its rung's step 0, so the cycle's bookmark is
  created on an up-to-date `main`.
- Closing syncs: at its rung's step 0, so the record and version it carries are made from an
  up-to-date `main`. A rung between may sync at its step 0, the agent's or the user's call.
- Land syncs: as its first step, and a `main` the sync moved stops the Land.

A sync that fails or holds a repo back stops the step until the user says how to proceed, as does
one at a rung's step 0 that moved a `main`, and `--force` and `--rebase` are the user's to ask
for.

## Cycle protocol

How a [cycle](#terminology) runs ([why](agent-data/rationale.md#cycle-protocol)). Its record is
`TODO.md > ## In Progress` and nothing else ([Cycle-record](#cycle-record)). The project's tasks,
validate, install, and the rest, are the commands [CONTRIBUTING.md > ## Tasks](CONTRIBUTING.md#tasks)
names, cited here by the task's name.

### Cycles run on a bookmark

A cycle runs on one topic bookmark in the work-repo, made first by `vc-x1 cycle plan start` and
named by the cycle title's slug ([why](agent-data/rationale.md#cycles-run-on-a-bookmark)). `main`
advances only when the finished cycle lands on it, so development is never done on `main`, a
single-step cycle included. The agent-repo needs no bookmark. Commands in
[Cycle bookmarks](agent-data/jj.md#cycle-bookmarks-create-and-land), the long-lived case in
[Long-lived bookmarks][llb].

### Cycle shape

A cycle's shape is said by the stage that ends it, `cycle close`, and only there: a trapezoid by
default, `--linear`, or `--squash` one commit, so nothing is decided before the end and no count is
guessed at ([why](agent-data/rationale.md#cycle-shape)).

- Every cycle starts with `vc-x1 cycle plan start`, which makes its bookmark on the work `@` and
  writes its record, a single-step cycle included. `cycle plan commit` commits the plan, the
  cycle's opening, and `rung next` and `rung commit` then run each work rung.
- A trapezoid, the default close-out: `cycle close <target>` makes the closing a merge of the
  target, its first parent, and the tip, `--join <REV,...>` another head joined, and `--land`, bare,
  lands it on the target in the same invocation. The target is named each time, a bare `cycle
  close` refused. `--linear` makes the closing a plain commit on the ladder, the user's to ask for.
- One commit: `cycle close --squash --body "..."` makes the cycle one commit under the bare cycle
  title, its closing in it, whatever the branch holds. With no commit the work `@` is committed now,
  so a one-off is `plan start`, the work, and `close --squash`, and a single-step is the plan, one
  rung, and `close --squash`. With the opening and rungs, each rung is squashed into the opening,
  whose change id is kept, after the agent side is re-pointed: each agent commit naming a rung is
  rewritten, its description alone, to name the one work commit, which names every agent commit,
  the 1:M shape, so every `ochid:` still resolves and the agent-repo keeps its per-rung history. A
  work commit a remote bookmark other than the cycle's reaches is never rewritten, and an agent
  commit `main@origin` reaches only with `--yes`. `cycle squash` is the same squash, a stage of its
  own.
- A closed draft converts: `close --squash` on a cycle closed and not landed, from an empty `@` on
  its closing, squashes the closing in with the rungs and makes the closed record a single-step's,
  refused when the trapezoid's target moved since.
- The titles and bodies default. The opening's is the cycle title plus " (opening)" and
  `[opening] body`, a ladder's closing the title plus " (closing)" and `[closing] body`, and the one
  commit of `--squash` gives its `--body`, since it holds the work. A work rung gives its body, its title the
  ladder's.
- A dead end still closes and lands: a cycle abandoned after its opening keeps what is worth
  keeping, reverts the rest, and records what was tried, why it stopped, and what replaces it. Its
  closing is `cycle close <target> --dead-end`, titled with the cycle title plus
  " (dead-end closing)".

### Recipes

The commands of each shape, in order. A command is defined by its `--help`, a task, validate or
install, by [CONTRIBUTING.md > Tasks](CONTRIBUTING.md#tasks), and a step's when and why by
[The per-rung flow](#the-per-rung-flow). `<target>` is named each time, `main` by convention
([why](agent-data/rationale.md#recipes)).

- Multi-step, a ladder closed as a trapezoid:
  1. `vc-x1 sync -s b`, then `vc-x1 cycle plan start "<title>" --ver <X.Y.Z-0>`, the plan written,
     and `vc-x1 cycle ladder`.
  2. The plan read as a rung's diff is, then `vc-x1 cycle plan commit -s b`, validate, and install.
  3. Each work rung: `vc-x1 rung next --ver <X.Y.Z-N>`, the work, format, validate fast, and install
     review, and the diff read in `@`. On its approval `vc-x1 rung commit -s b --body "..."`,
     validate, and install, for the test, each fix after it read as its diff and folded by `vc-x1
     rung squash -s b`, then validate and install. On approval `vc-x1 rung squash -s b` and `vc-x1
     cycle push -s b`.
  4. The closing: `vc-x1 sync -s b`, `vc-x1 rung next --ver <X.Y.Z>`, the record finalized, `vc-x1
     cycle close <target> -s b`, and validate closing.
  5. On the user's go, `vc-x1 sync -s b` and `vc-x1 cycle land <target> -s b --push`, and install
     release on their word.
- Single-step: the multi-step through one work rung, `vc-x1 cycle close --squash -s b --body "..."`
  in place of the closing, and the Land.
- One-off: `vc-x1 sync -s b`, `vc-x1 cycle plan start "<title>"`, the work, `vc-x1 cycle close
  --squash -s b --body "..."`, and the Land.
- Dead end: the closing made by `vc-x1 cycle close <target> --dead-end -s b`, what is worth keeping
  kept.
- A rung stopped or inserted: `vc-x1 rung stop`, the inserted rung's heading written, `vc-x1 cycle
  ladder`, and `vc-x1 rung next --ver <X.Y.Z-N>`.
- Commits with no cycle: `vc-x1 rung commit -s b --title "..." --body "..." --bookmark`, more on
  that bookmark, and `vc-x1 cycle land <target> -s b`.

### Unplanned work

Work that arrives while a cycle runs goes one of two ways, and the user picks which
([why](agent-data/rationale.md#unplanned-work)):

- A rung inserted into the ladder, usually when it is inside the cycle's subject or blocks it.
- A `## Todo` or `## Waiting` entry, run as its own cycle later.

A rung inserted while the working copy already holds the next rung's edits sets those edits aside
first, as a jj commit with a local bookmark, never a patch file, so the inserted rung's commit
carries its own change alone, and they return once it is made.

### Cycle-record

A cycle's record is its `TODO.md > ## In Progress` block and nothing else, the cycle-record
([why](agent-data/rationale.md#cycle-record)).

- Items: title, problem, solution, acceptance check, deliberation, and the rung subsections, the
  ladder over them being `zTOC.md`'s, all provisional until close-out
  ([The In Progress block](agent-data/notes.md#the-in-progress-block)).
- Life: written at the opening, revised as rungs land, finalized by the closing commit, which moves
  it whole to `## Closed` (a single-step cycle's one commit writes it there directly), deleted by
  the next opening.
  - `## In Progress` reads `_No cycle currently in progress._` between cycles.
  - Its ladder, each rung with its marker, is `zTOC.md`'s, made by the tool from the rung headings
    under `#### Rungs` and rewritten into every cycle commit, `(done)` computed from the cycle's
    commits. `(current)` is written by `rung next` and kept by the rung's review commit until the
    next `rung next` marks it done, so no commit's tree claims work not yet begun or approved. The ladder is kept by the closing
    so the landmark holds it and replaced by the next opening
    ([zTOC format](agent-data/notes.md#ztoc-format)).
  - Every commit of a cycle is a rung's: a commit whose title is no rung heading is refused, so an
    unplanned rung gets its heading before its commit.
  - The closing commit's tree carries the final form, and the file never grows.
- After that jj holds it: `git log --grep "<cycle title>"` finds the commits, on the title the
  pushed bookends carry when a rename came mid-cycle, and the landmark on `main` (the trapezoid
  merge, or the single-step commit) holds the finished block in its `TODO.md > ## Closed`.
- No backfill: a rung carries no `[[N]]` placeholder, no SHA, and no version.
- Never amended: a late finding about a closed cycle is recorded where it is found, citing the
  landmark.
- May be reworked while a draft: while a cycle's work commits are local or draft-pushed alone, an
  earlier commit's record may be reworked. By default it is unnecessary, a later rung revising the
  record, and it is permitted when the error is significant, a word left to whoever is reading.
  A reworked commit's tree is validated again, and a pushed one's next draft push is forced.
- Design findings that must outlive the cycle go into a `notes/` file by the rung that made them,
  never left in the block.
- Frozen history: `notes/chores/` and `notes/done.md` are never appended, still linked.

### Opening

The plan is a phase of its own, started by `cycle plan start` and committed by `cycle plan
commit`, its commit the cycle's opening: the record `plan start` scaffolds is deliberated and
laddered before it is committed, so the opening's review is of the plan, where a wrong direction
costs the least. The user is free to commit the setup first. A one-off does all of it in its one
commit, `cycle close --squash` after `plan start` ([Cycle shape](#cycle-shape)). Before the plan's
commit ([why](agent-data/rationale.md#opening)):

1. Sync: sync both repos ([Sync](#sync)), whatever the cycle's form.
2. Open: `vc-x1 cycle plan start "<bare cycle title>"` makes the bookmark on the work `@`,
   first, so every edit of the cycle is on its branch, and it reaches `origin` with the opening's
   draft push. It then writes the record: what
   `## Closed` holds is deleted, the `## Todo` entry of that title is moved into the `## In
   Progress` scaffold ([The In Progress block](agent-data/notes.md#the-in-progress-block), the
   specimen in [cycle-model.md](agent-data/cycle-model.md)), and `zTOC.md`'s ladder is replaced
   with the opening and the closing.
3. Waiting: check each `## Waiting` entry's condition, and promote what is met into `## Todo` at
   the rank it names.
4. Deliberate and plan: write the problem, the solution, the acceptance check, and the
   deliberation, and ladder the work rungs, each a `##### ` heading under `#### Rungs` with its
   intent. `vc-x1 cycle ladder` makes the ladder from the headings. A small cycle's deliberation
   reads `_None._`, and the plan stays provisional, later rungs revising it.
5. Bump: bump the version-of-record to the opening's version
   ([Suffix scheme](agent-data/versioning.md#suffix-scheme)), by the project's own tool,
   `plan start --ver` running the config's `[version] bump`, and the agent-files version with it
   when the cycle is an `agent-files` proposal
   ([Agent-files version](agent-data/versioning.md#agent-files-version)). The plan is then committed
   by the per-rung flow, its commit `vc-x1 cycle plan commit -s b`.

Rungs are named, not numbered ([Steps are named, not numbered][snn]), and a multi-step cycle's
bookends are the cycle title plus " (opening)" and " (closing)" ([Cycle bookend titles][cbt]).

### The per-rung flow

Every commit (opening, each rung between, closing) goes through these steps, read from here
immediately before acting ([why](agent-data/rationale.md#the-per-rung-flow)). `vc-x1 cycle
status` says where the cycle stands and which rung is next:

0. Sync: sync both repos ([Sync](#sync)), required at the opening and the closing, optional
   between, the agent's or the user's call.
1. Start and bump: a work rung is started by `vc-x1 rung next --ver <version>`, which marks it
   `(current)` and bumps the version-of-record to this commit's version
   ([Suffix scheme](agent-data/versioning.md#suffix-scheme)) by the config's `[version] bump`, the
   project's own tool, the agent-files version beside it in an `agent-files` proposal cycle, and the
   opening's is the plan's start, [Opening](#opening). The version is the project's and `vc-x1`
   never writes it. With `[version]` in the config it refuses a commit that leaves the version
   unchanged, and `--same-version`, which commits anyway, is the user's to allow.
2. Work: do the work. On any deviation from the agreed plan, or any question, stop
   ([Stop and ask](#stop-and-ask)).
3. Rung subsection: write what this rung changed, conceptually, into its subsection under `####
   Rungs`.
4. Diff review: the work stays in the work `@`, uncommitted, so an editor's list of changed files
   shows the rung's and any one of them is opened. The format task and validate fast run first, so
   the full validate rewrites nothing after the read, then install review when the rung changes the
   artifact, so the reviewer's dev build runs the diff's code, not the previous rung's. The ask is
   its own message, "please review the diff", of `jj diff`, and what the read asks for is changed
   in `@` and read the same way, install review run again after it.
5. Review commit, validate, install: on the diff's approval, `vc-x1 rung commit -s b --body "..."`
   makes the rung's review commit, its description written in
   [Commit-body form](agent-data/prose.md#commit-body-form), read from the file first with its
   specimen, [commit-model.md](agent-data/commit-model.md)
   ([Commit description](#commit-description)), the rung kept `(current)`, and nothing pushed. A
   local description can still be changed before the Land, so it has no review of its own. Then the
   validate task, doc-only commits included, run on the clean `@` the commit left. A failure is
   read and its cause named before validation runs again, and a failure that does not repeat is a
   finding, reported and given a Todo entry. A rung that changes the artifact then runs the install
   task for the review commit's dev build, so the test runs the code that was read, its version
   naming `@-`'s commit, which every squash rewrites, and install refusing a build made with edits
   in `@` ([Dev artifact name](agent-data/versioning.md#dev-artifact-name)). A bump changes the
   artifact, since `-V` prints the version, so a rung that bumps installs even when its code
   changes are outside the artifact. A rung has its own test and no more, the acceptance check
   being the closing's.
6. Test and approve: "please test", its own message, of the dev build naming `@-`, and of the
   commit, `vc-x1 show -s b -r @-`. A rung that leaves the artifact as it was, a record's words or a
   comment, asks no test, and its commit is reported for the approval. A fix after the commit is as
   the first read was: it stays in the work `@`, "please review the diff", and on its approval
   `vc-x1 rung squash -s b` folds it in, checking `@-` is the rung's review commit first, the
   description kept unless the fix warrants new words, then step 5's validate and install and
   "please test" again, validate fast and install review being what a fix waiting in `@` gets.
   Iterate over steps 2 through 6 until the user approves the rung, and the word approving says what
   follows: "commit" approves and stops, so the user reviews the commit, the ladder, and the Todos
   and says what is next, and "go" or "continue" approves and starts the next rung.
7. Approve: a last `vc-x1 rung squash -s b` folds the session's tail into the pair, and `vc-x1
   cycle push -s b` draft-pushes it, the approval covering the push
   ([Committing vs pushing](#committing-vs-pushing),
   [A cycle is pushed by default](#a-cycle-is-pushed-by-default)). Approving changes nothing in the
   commit, so the commit approved is the one tested. The opening is `vc-x1 cycle plan commit -s b`
   and needs neither title nor body, its review and approval a rung's. A cycle made local pushes
   nothing. The next `rung next` marks the rung `(done)`, so no marker is typed or flipped. The end
   is `vc-x1 cycle close <target> -s b`, `--linear`, or `--squash` ([Cycle shape](#cycle-shape),
   [Close-out](#close-out)). Then, by step 6's word, the turn stops or the next rung begins at its
   step 0, and a rung that changed the artifact runs the committed build, the cycle's own commands
   `vc-x1-dev`, strongly recommended
   ([Dev artifact name](agent-data/versioning.md#dev-artifact-name)).

### Committing vs pushing

A cycle's commits are made *by* `vc-x1 cycle` and `vc-x1 rung`, the plan by `cycle plan commit`, a
rung by `rung commit`, and the end by `cycle close`, never by `jj commit`, and
published only by a push ([why](agent-data/rationale.md#committing-vs-pushing)).

- `cycle plan commit`, `rung commit`, `cycle close`, and `cycle land` stay on this
  machine without `--push`. Each takes a scope, `-s`, `b` by default in a dual workspace, `p`
  in a plain repo, and the agent names it anyway: `b` the pair, `w` the work half, `p` a plain repo.
- `--push` on any of them publishes, exactly like `vc-x1 push`, as does `squash-push`. On a commit
  it is a draft push, of the cycle's bookmark, the default, and with `--land` it is the publish, of
  the target. A draft push that would be forced, a pushed rung rewritten, is asked about, the
  stage's `--yes` answering, and a Land's is refused.
- With no cycle in progress, `rung commit --title "..." --body "..."` commits the work `@`
  verbatim, with no record, onto the bookmark on `@-`, advancing it, so a run of them iterates on
  one bookmark and `cycle land <target>` lands it once. `--bookmark [NAME]` makes or moves one
  first, the title's slug when bare: made when absent, moved forward when behind `@-`, asked about
  when sideways or ahead, `--yes` answering, and never a target, `main` among them.
- `vc-x1 rung squash` continues a rung under review, folding the working copies into its review
  commit after checking `@-` is it, and `vc-x1 squash` is the same fold unchecked, for a commit
  outside a cycle. `squash --title --body` is the sanctioned re-describe of `@-`. `vc-x1 commit` is the plain commit of a pair, for work outside a
  cycle, and `commit -r REV --title --body` describes a commit made by hand.
- A bare `jj commit` is asked for by name and is for local saves and [local ladder](#local-ladders)
  intermediates, which collapse before the rung commits. What the commands do is in
  [vc-x1 commit and push][vpush].

#### A cycle is pushed by default

Each commit of a cycle is draft-pushed as it is made, so a copy is off the machine after every
step, and the user decides when a cycle, a session, or a machine is local instead, the Land still
taking its own approval ([why](agent-data/rationale.md#a-cycle-is-pushed-by-default)).

- The default: every commit is a pair, `vc-x1 rung commit -s b` for a rung's review commit, the
  agent commit holding the session to that moment, draft-pushed by `cycle push -s b` on its
  approval, and the cycle's bookmark on `origin` from the opening on. The approval of a commit,
  "commit", "go", or "continue", covers its draft push.
- Local: the user's word makes a cycle or a session local, a flight's or a disconnected one's, and
  `custom.md` a machine, recorded as any bend is ([Rules](#rules)). A local cycle's commits stay on
  this machine until its Land, a draft push then being asked for.
- A pushed rung rewritten, by `vc-x1 squash` or `cycle close --squash`, makes the next draft push a
  forced one, asked about and answered by the user, as the routine `squash-push -s a` after a
  session rewrites the agent's `main`.
- Any mix of work and agent commits is valid. `rung commit -s b` makes a 1:1 pair, `rung commit -s
  w` rungs then `commit -s a --covers <REVSET>`, the next `-s b` commit, or the Land make N:1, the
  `-s b` commit's agent commit naming each work commit below that names it, and several agent
  commits naming one work commit make 1:M, as `cycle close --squash` leaves a squashed ladder. The
  rule is the links: a work commit's `ochid:` names each agent change it pairs with, an agent
  commit's names each work commit it covers, each below an `orepo:` naming the other repo, and a
  squash folds into a commit an `ochid:` names, never that commit away, since jj keeps the change id
  of the commit squashed into
  ([Cross-repo linking](agent-data/jj.md#cross-repo-linking-ochid-trailers)).
- A local cycle is draft-pushed by `push -s b <bookmark>`, for a backup, a move between machines,
  or someone else to see it, and `-s w` rungs first get their agent commit, `commit -s a --covers
  <REVSET>`.
- The Land commits the agent `@` first, one `ochid:` per work commit it has not yet covered, none
  when every rung is a pair or a `-s b` commit followed the `-s w` rungs, the agent `main` then
  moved to the tip's partner, and the trailers landed as made.

### Commit description

The title is a Conventional Commit, distinct within its cycle
([Commit titles and descriptions][cdd]). The body is in
[Commit-body form](agent-data/prose.md#commit-body-form), the problem and the solution, the
solution's list of what the commit does when it does several things: no version, file list, or
deliberation ([why](agent-data/rationale.md#commit-description)).

### Pushing

Pushing is by `vc-x1 cycle push -s b`, which publishes what the cycle's state calls for, a
draft's bookmark or a Land made here, by a stage's `--push`, or by `vc-x1 push`, and the Land's
bookmark moves are `cycle land`'s and `bookmark delete`'s.

#### Before any push

([why](agent-data/rationale.md#before-any-push))

- This specific push has the user's explicit approval, or an explicit waiver covers it. A commit's
  approval covers its draft push ([A cycle is pushed by default](#a-cycle-is-pushed-by-default)).
  `vc-x1 push --yes` is for that approval alone, since an agent can type it as easily as anything
  else.
- The agent names what it pushes: `vc-x1 push <bookmark>`, `-b`, `-r`, or a stage's `--push`, never
  a bare `vc-x1 push` with `--yes`, which answers a list the user never saw. `push --dry-run` shows
  that list.
- A push that would be forced, a published commit rewritten, is asked about by `push`,
  `squash-push`, and a stage's draft push, and refused by a Land's and by `commit`, and the `--yes`
  flag answers, so the agent passes it only for a forced push the user approved, a commit's
  approval not covering it.
- Validation ran, and passed, after the last edit.
- Closing words are written before the Land's publish. Nothing follows it.

#### At rest

The contract that keeps the work-repo clean, the rule **Hard stop after the publish** its first
item's tail ([why](agent-data/rationale.md#at-rest)):

1. The agent publishes: the Land's publish is complete when its command is issued. The agent says
   what is worth saying *before* it, responds with the one word "Published", and does nothing
   further until the user speaks. A draft push stops nothing, so "go" runs on to the next rung.
2. Clean by squash-push: a Land is published by the agent only with the user's permission. A run of
   delegated cycles follows each `cycle land --push` with the next cycle's opening, which carries
   the session's tail. A Land the agent made locally is published by the user after the session:
   `vc-x1 squash-push -s b` pushes the work target first, the shared repo and so the push likely to
   be refused, then folds the tail into the Land's agent commit and pushes it, so the work `main`
   moves once, forward.

"Clean" means the work `@` is empty. The agent's `@` is the session's data and no finding, as
[Acquaint](#acquaint) says, since a session writes its last lines after the agent's last command:
they go into the next agent commit, or the user's squash-push folds them after the session. A
late work-repo tweak after a push is a remote rewrite and takes approval like any push
([vc-x1 commit and push][vpush]).

### Close-out

The cycle's last commit is bookkeeping and its body describes that bookkeeping. A single-step cycle
does all of it in its one commit, step 5 aside ([Cycle shape](#cycle-shape)):

1. Acceptance check: run the check the opening stated, as the first thing in closing, and record
   pass or fail. A rung may run it and the closing record the result, since some checks run only
   mid-ladder. A failure is a finding, and why it failed is determined.
2. Finalize the cycle-record in place ([Cycle-record](#cycle-record)):
   - sync the title if the scope shifted, and every anchor back-reference with it, by `vc-x1 cycle
     retitle`. A published rung title and the bookend pair keep their names, so a rename then
     reaches the block's text and the rungs not yet published only, `--force` renaming the bookends
     of a draft, and an unopened cycle's retitle taking its bookends and bookmark
   - replace the provisional solution statement with what was done
   - add the design subsections the deliberation grew
   - complete the closing rung's subsection
   - ask what in the block must outlive the cycle, and write it into the `notes/` file it
     belongs to
   - the block is moved whole to `## Closed`, leaving `## In Progress` reading
     `_No cycle currently in progress._`, and `zTOC.md`'s ladder is rewritten with every marker
     final, both by `vc-x1 cycle close`.
3. Validate: the validate closing task, which may test more than a rung's, an optimized build for
   one, and update `notes/README.md` if functionality changed.
4. Size: when an agent-file changed, record the line count in `notes/agent-files-size.md`,
   smaller being the quasi-goal. A cycle that touched none adds no row.
5. Close-out shape ([Close-out shapes](agent-data/jj.md#close-out-shapes)): a ladder closes as a
   trapezoid, `cycle close <target> -s b`, the closing commit carrying the shape, so nothing is
   reshaped at Land, or as a plain closing by `--linear`, or is made one commit by `cycle close
   --squash -s b --body "..."`, the last two the user's to ask for. A closed draft is made one
   commit by `--squash` before its Land.
6. Continuation notes: `_None._` at the closing by default, each note done, made a `## Todo` or
   `## Waiting` entry, or a rung, before the closing commit, which carries the section. A note stays
   only for state recorded nowhere else that the next session must see before acting, a working copy
   holding something, in a line. The next acquaint reads it first, files or keeps each item, and
   resets the section ([Todo format](agent-data/notes.md#todo-format)).
7. Test the closed cycle: the acceptance check again, as the last thing, on the closed tree. It is
   the first run on that tree when a merge brought the target's changes in, and otherwise a
   confirmation the user may skip. A fault found here stops the flow
   ([Stop and ask](#stop-and-ask)), and the way back is the user's choice: reopen the cycle, fix
   inside the closing, fix on top, or their own, the test itself being what may be wrong.
8. Land: on the user's go, the sequence in [Land](agent-data/jj.md#cycle-bookmarks-create-and-land).
   A Land is a fast-forward, and a target that moved is refused naming the ways on: a merge at the
   Land, `cycle land <target> -s b --merge`, which the user asks for and which lands a tree no
   rung validated, the closing made again, or a rebase.
9. Install: on the user's word after the Land, the install release task places the build validate
   closing passed on as the plain name. It is not part of the Land, since landing the source and
   placing a binary on the machine are separate acts.
10. Restart: the user restarts the agent.

### Local ladders

A rung that wants incremental review runs as a local ladder: a chain of jj commits that never leaves
the machine and collapses into the rung before the cycle continues, each validated with
validate fast ([Local ladders](agent-data/jj.md#local-ladders),
[why](agent-data/rationale.md#local-ladders)).

[cbt]: agent-data/prose.md#conventional-commit-shape-ladder--commit
[cdd]: agent-data/prose.md#commit-titles-and-descriptions
[llb]: agent-data/jj.md#long-lived-bookmarks-merge-only-by-default-deletable-once-merged
[snn]: agent-data/prose.md#steps-are-named-not-numbered
[vpush]: agent-data/jj.md#vc-x1-commit-and-push-what-they-do-and-do-not-do

## Working practices

([why](agent-data/rationale.md#working-practices))

- One command per invocation: no bundled steps (`a && b; c`), except a genuine pipeline or a tight
  pair where the join is the point.
- Exit status: never mask a command's exit status. The command under test runs bare and last in
  its invocation, since the Bash tool reports a nonzero exit, with `set -o pipefail` first when it
  is piped. No `&&` after a piped stage, no trailing `; echo "exit=$?"`. To report and still fail:
  `cmd || { rc=$?; echo failed=$rc; exit $rc; }`.
- Long output: the Bash tool returns only part of a long output, and the part it drops may hold
  the result. A validation, build, or test run, an unbounded log or diff, each command `custom.md`
  names, and any command whose length is in doubt runs as
  `set -o pipefail; <command> 2>&1 | tee tmp/last.log | tail -25`. A pass is the exit status, so
  nothing runs again to see one, and a failure is read from the file, the slice it needs.
- Hooks: the Claude Code hooks are in `agent-data/` and `bash agent-data/hooks.sh install`, the
  user's to run, puts them in `~/.claude/hooks/` and registers them in `~/.claude/settings.json`.
  `bash-guard.sh` denies the two masks it can see, an echo of `$?` or `PIPESTATUS` and a `cargo`
  or `vc-x1` command piped into `tail`, `head`, `grep`, or `rg` without `pipefail`. `bash-allow.sh`
  skips the prompt for `cargo`, `jj`, and `vc-x1`, and `inhibit-sleep.sh` keeps the machine awake
  while a session works.
- Scratch files: where a thing goes is decided by whether it can be reproduced.
  - `tmp/`: disposable, cleared at any time, gitignored, `mkdir -p tmp` on demand. `/tmp` is for
    out-of-project temporaries.
  - `tmp-durable/`, gitignored beside it: what we would rather not lose and can reproduce, a built
    index for one.
  - `notes/`: what must last, committed and pushed. It holds no pointer into `tmp-durable/`.
  - Code set aside: a jj commit with a local bookmark, not pushed, so either of us can address it,
    never a patch file.
- Slice reads: read the slice you need from long notes files. The acquaint read is `TODO.md`
  `offset=0, limit=60` ([notes.md](agent-data/notes.md#file-reads-read-the-slice-you-need)).
- https remotes: use https remotes, and check for an ssh remote first when a push dies at the
  network leg. A remote URL change needs the user's go.
- Delegate: mechanical subtasks go to lesser models (Opus/Haiku/Sonnet).
- No memory directory: `~/.claude/projects/<path>/memory/` is unused, the agent-files are.
- Speculation: mark it in durable text with "We think ..."
  ([Speculation marker](agent-data/prose.md#speculation-marker)).
- Plain synopsis: end a technical explanation in conversation with one, marked "The plain version:"
  ([Plain synopsis](agent-data/prose.md#plain-synopsis-after-technical-explanations)).

### A session's rules are its own agent-files

A session's rules are the agent-files of the project it started in, and its `custom.md`, and rules
living in any other repo are ignored unless these files or the user direct otherwise
([why](agent-data/rationale.md#a-sessions-rules-are-its-own-agent-files)). So another repo's own
protocol (a shared store's README, another project's agent-files) governs a write to it only as
far as the delegation reaches, and this file's conduct rules, the step reads, the reviews, the
per-push approval, and the stops, bind every commit and push the session makes, in any repo,
cycle or not. A repo with a live agent of its own is not written at all: message its agent.

### Stop and ask

Stop and ask on ambiguous input, on any deviation from the agreed plan, and when 5+ minutes on a
simple task has produced no progress ([why](agent-data/rationale.md#stop-and-ask)).

## Changing the agent-files

A new repo starts from an adopter's set, its working copy's by default, applied by
`scripts/vc-dr-apply.sh`, and every adopter carries its own copy
([why](agent-data/rationale.md#changing-the-agent-files)).

- Local experiments: a local agent-file may hold an unagreed experiment, diffed against the copy it
  started from while the rules are being tried. After the experiment there may be a proposal.
- Proposing: a proposal is one set of diffs, to the rules or beyond them, that an adopter may or
  may not accept as is.
- Convergence: the adopter reviews the diff between the proposal and its files and accepts it as is
  or proposes changes. It is a negotiation whose goal is everyone accepting the same thing, and
  that goal is not a requirement.
- Acceptance: the adopter and the proposer agree on the contents, identical or not.
- Retirement: a resolved experiment retires like a finished Todo, adopted and rejected alike: the
  cycle that resolved it is its record.

## CONTRIBUTING.md

The work-repo's [CONTRIBUTING.md](CONTRIBUTING.md) is the project's layer, committed, so every
clone carries it, and `vc-dr-apply` starts one ([why](agent-data/rationale.md#contributingmd)).
Two headings are fixed, since the agent-files find them by name:
[Tasks](CONTRIBUTING.md#tasks) names the commands that build, test, and install the work, and
[Agents](CONTRIBUTING.md#agents) is what an agent working there reads beyond the agent-files, read
at acquaint after `custom.md`, which overrides it.

## custom.md

When a `custom.md` exists at the workspace root, the agent must read it first, and it overrides
anything in the agent-files and `CONTRIBUTING.md` ([why](agent-data/rationale.md#custommd)). It is
the place for what is local to the workspace, one machine's paths and permissions, since a change
every clone needs is a cycle on the agent-file it belongs in, or on `CONTRIBUTING.md` when it is the
project's alone. It is committed or ignored, the user's choice: committed, every clone shares it
and it is published with the repo, so what is one person's or one machine's stays out of it, and
ignored, it stays private. The session lock, [session-lock.md](agent-data/session-lock.md), is an
experiment it may carry.
