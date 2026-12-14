# Agent-files size

The line count of the agent-files, one row per landing that changed them, so the set's size is
tracked over time. A cycle that leaves the agent-files untouched adds no row, since a row saying
the count did not move records nothing. Smaller is the quasi-goal: a rule stated once is shorter
than a rule stated three times, and a shrinking count is evidence the set is converging, while a
growing one is a prompt to ask what arrived as a paragraph that should have been a line. The count
is not a rule, and a rule is never cut to move it.

A finding from the proposal cycle (2026-08-27), for whoever next tries a cut: a draft that cut
AGENTS.md from 370 to 320 lines with every rule kept found that the remaining bulk is the rules
themselves, so a further cut has to cut rules, and that is a convention decision, not an edit.

The count is `wc -l` over `AGENTS.md` and `agent-data/*.md`, the total leaving out `rationale.md`,
taken at the close-out of a cycle that changed an agent-file and recorded here as the closing rung's
last edit, with the cycle title as the row's label. `rationale.md` is out of the total because it is
the rules' why and grows with every rule that gains one, so a rule gaining a why does not read as
the set growing. Rows before v0.2.5 counted it, and the v0.3.1-13 row counted `custom.md`, 22 lines,
one workspace's and no longer the set's.

`vc-x1 agent-files size` takes the count and slides the per-file table, a new leftmost column in
and the oldest out. It is dry-run by default and `--no-dry-run` writes the file, `--label=TEXT`
names a column the set's version file cannot, and the `## Counts` row above stays a hand's work,
since its note is prose.

## Counts

| Landed | Cycle | Files | Lines | Note |
|---|---|---|---|---|
| 2026-11-13 | feat: configure repo for vc | 10 | 2009 | the set adopted, v0.3.1-13 |
| 2026-12-13 | agent-files(adoption): v0.3.3 | 9 | 2246 | v0.3.3, its cycle flow, recipes, and tasks by `CONTRIBUTING.md` |

Per file for the three most recent rows, newest on the left, the window sliding at each close-out
so the earlier history is in the commits. A column is labeled by the set version it carries, the
landings before the set was versioned relative to the first version (`- v0.1.0` one before it,
`-- v0.1.0` two before), and a landed local change updates the newest column in place and has
its own row above. A cell in angle brackets, `<543>`, is a file the total leaves out, shown so a
reader sees what it costs, and an empty cell is a file that was not in the set that landing.

| File | v0.3.3 | v0.3.1-13 | |
|---|---:|---:|---:|
| AGENTS.md | 701 | 570 | |
| custom.md | | 22 | |
| agent-data/code.md | 107 | 90 | |
| agent-data/commit-model.md | 64 | 35 | |
| agent-data/cycle-model.md | 146 | 141 | |
| agent-data/jj.md | 368 | 332 | |
| agent-data/notes.md | 194 | 191 | |
| agent-data/prose.md | 415 | 384 | |
| agent-data/rationale.md | <1015> | <800> | |
| agent-data/session-lock.md | 43 | 43 | |
| agent-data/versioning.md | 208 | 201 | |
| total | 2246 | 2009 | |
