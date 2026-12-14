# Commit model

Two commit bodies from the `config loader` cycle in [cycle-model.md](cycle-model.md), shown as
specimens rather than a skeleton: a work rung's body and a bookend's. Copy the shape, not the
words. The rules are in [Commit-body form](prose.md#commit-body-form).

## A work rung

Title: `refactor: split loader from parser`

```
Config loading and parsing are one function, so the CLI cannot load a
config without parsing it and a test cannot parse one without a file on
disk. The move into its own module is what forces the split.

Solution: a loader finds and reads the file and a parser takes text and
returns the schema, so a test hands the parser a string, and `main` gets
the schema from one call.

See details in TODO.md:
##### refactor: split loader from parser
```

The first paragraph states this commit's problem and defines "split", the word the title assumes.
The second opens "Solution:", nothing names a file that the diff already lists, and the pointer
is the rung's subsection heading, a line of its own, which a search of `TODO.md` finds at any
commit.

## A work rung that does several things

Title: `feat: the loader reads includes`

```
A config cannot include another, so a shared setting is copied into each
config that needs it, and a loop of includes would hang the loader.

Solution: the loader follows `include =` lines, each file read once:

- an include is read relative to the file naming it
- a file included twice is read once, and a loop is refused, naming it
- `--show-includes` prints the files read, in order

See details in TODO.md:
##### feat: the loader reads includes
```

The sentence says what the commit does as a whole, and the list names each thing it does, a few
words an item, the record holding the why. One `--body` carries the sentence, a blank line, and
the list, the newlines in the value, so no value opens with a hyphen. The list is a local trial,
its fate decided at agent-files v0.3.1.

## A bookend

Title: `refactor: extract config loader (opening)`

```
Opens the cycle "refactor: extract config loader".

See details in TODO.md:
### refactor: extract config loader
```

A bookend resolves no problem of its own, so its body names the cycle by its title and points at
its record, the cycle's heading. The closing's body is the same shape with "Closes".
