# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

A command-line tool that turns the difference between two git branches into mdBook pages: one of step-by-step
edits a student follows by hand, and one of the finished code. It is not an mdBook preprocessor; it writes
Markdown files that mdBook then builds as usual.

`DESIGN.md` is the specification: page behaviour, how edits are chosen, what stops a run, a table of what each
module holds, and what is still to do. Read it before changing behaviour, and keep it in step with the code.

## Commands

Building needs a C compiler, because the `git2` crate compiles its own copy of libgit2.

Rust work must pass all four of these before it is done (Bash syntax):

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --no-deps -- -D warnings
cargo test --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

One test, by part of its name, and the integration tests alone:

```bash
cargo test given_two_changes
cargo test --test add
```

## Rust standards

Use the `rust-standards` skill (`.claude/skills/rust-standards/SKILL.md`) for any Rust change. The rules most
easily missed:

- One type per file, and every shared constant in `src/constants/mod.rs`.
- Imports start at `crate::` (no `super::`, `self::` or globs), with one `use` per source crate.
- Errors are made only through the `#[track_caller]` constructors on `src/error/mod.rs`'s enum, with the source
  error in the message. `unwrap`, `expect` and `panic!` are denied outside tests.
- Unit tests go in `src/tests/`, never in source files. Names follow `given_…_when_…_then_…`, and bodies are
  marked `// given`, `// when`, `// then`.

## Architecture

`main.rs` only parses arguments, with clap, for the library's four public functions. `stub::stub` writes a starter
`.mdbook-course-branch/settings.toml`. `init::init` makes the empty book it names, from the files of `src/init/book/`,
which are built in: changing them changes every new book. 
`add_current::add_current` adds the checked-out branch's lecture, from that file or the one `--settings` names:
`Course` reads it, `Names` fills in `{names}`, and `course_summary` adds one entry to `SUMMARY.md`. `run::add` adds a
lecture from a book's own `course-branch.toml`. From `Git` on, both work the same way:

1. `Settings` reads the book's `course-branch.toml` and finds the lecture and the one before it.
2. `Git`, over the `git2` crate, finds the files of both sides, each named by a tree's `Oid`. The previous lecture is always its last commit, or an empty tree for the first.
   The checked-out branch is read from the working files, any other from its last commit.
3. `Lecture::read` turns what differs (`RawChange` for files, `Hunk` for lines) into `Change`s and `FinishedFile`s, each in a
   `Group` per crate.
4. `render` makes the HTML, and `summary` replaces the course's lines in `SUMMARY.md`.
5. `run` writes the files that differ.

Things to preserve that no single file makes obvious:

- **The repository is never written to.** `Git::open` adds an in-memory store that takes everything saved, so
  uncommitted files can become a tree. The index is changed in memory too: never call its `write`.
- **Nothing is written until everything has succeeded.** Any new check must come before the first write in `add`.
- **Edits are ordered bottom to top, and proved.** `edit::plan` applies each edit to the text as it goes,
  through the same unique search a student would do, and fails unless the result is the lecture's file.
- **The HTML and the assets are one contract.** `render` and the style constants emit `course-*` classes and
  `data-code` attributes that `src/init/book/assets/course-branch.css` and `course-branch.js` rely on. Change them
  together.
- **Code passes through mdBook unchanged.** `utils::fence` lengthens fences, adds `noplayground` and escapes
  Rust lines mdBook would hide. The book must keep `use-default-preprocessors = false`.

The integration tests in `tests/add.rs` build throwaway git repositories and call `add` on them.
