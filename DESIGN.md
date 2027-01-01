# mdbook-course-branch: design

A command that adds one lecture to an mdBook, for courses whose lectures are git branches. It turns the
difference between two branches into a page that tells a student, edit by edit, how to get from one
lecture's code to the next, and adds a page of the finished code. Nobody writes the edits.

## Starting a course

```text
mdbook-course-branch stub
```

This adds a `settings.toml` to start from, in `.mdbook-course-branch/` at the root of the repository, wherever
in the repository it is run. One that is already there is left alone. The folder is on no lecture's pages.

```text
mdbook-course-branch init
```

This makes the mdBook in the folder that `book` in `settings.toml` names: a `book.toml`, a `SUMMARY.md`, a
`README.md` for the author to write, the CSS and JavaScript, and a `.gitignore` for what mdBook builds.
`course_title` is the title of the book and of the `README.md`, which is its first page. The rest are
the files in `src/init/book/`, built into the command. If any of the files is already there, nothing is written.

`init` reads only `book` and `course_title`. It ignores the sections on purpose, as a lecture is listed only once it has been
added from its branch.

## Adding a lecture from `settings.toml`

With the lecture's branch checked out:

```text
mdbook-course-branch
```

- **Only the checked-out branch is used,** from its files as they are now. If it isn't a lecture's branch in the
  settings, nothing is written.
- **It is compared with the lecture above it** in the settings, in the section before if need be. The first is
  compared with `base`.
- **Its two pages go in a folder named after the section and the lecture:**
  `<section_title>/<lecture_title>/`, holding `changes_doc` and `finished_doc`. The titles are used as written, so
  one that can't be a folder's name is refused.
- **`full` is `true` or `false`,** without quotes, and `false` if it isn't there. With `true`, the page of finished
  code is the project's whole source, as described below.
- **It is added to `SUMMARY.md`** in its place in the course, if it isn't there. No other line changes.
- **A name in braces,** such as `{root}`, is filled in from the lecture's settings, then its section's, then those
  at the top. One that isn't there is refused.
- **`exclude` and `generated`** name files a student doesn't type, as described below. The book and
  `.mdbook-course-branch/` are always left out.

`--settings <PATH>` uses another file in place of `.mdbook-course-branch/settings.toml`, here and with `init`. Paths
in it are still from the root of the repository.

## Adding a lecture from `course-branch.toml`

A book can be named instead, with its layout in a `course-branch.toml` of its own. With the lecture's branch
checked out:

```text
mdbook-course-branch docs/coding-book
```

The pages are made from the files as they are now, so a lecture can be seen in the book while it is being
written. Nothing has to be committed, or added to git.

Another branch can be named instead: `mdbook-course-branch docs/coding-book <branch>`. It is read from its
last commit.

One run makes one lecture's two pages, and lists them in `SUMMARY.md`. Pages that are already right are not
written again, and no other lecture's pages are touched. mdBook then builds the book as it would any other.

## The layout in `course-branch.toml`

`course-branch.toml`, beside the book's `book.toml`, lists the sections, their lectures and the branch of
each, in order:

```toml
[[section]]
title = "Install and talk"
lecture = [
    { title = "The app", branch = "any/branch-name" },
    { title = "The server", branch = "another" },
]
```

- **A lecture is compared with the one above it,** in the section before if need be. The course's first
  lecture starts from an empty project.
- **The numbers come from the order.** The section above is `S01`, and its lectures `L01` and `L02`.
- **`SUMMARY.md` follows the layout,** listing the lectures that have pages. The author's own lines above and
  below the course are kept.
- **The pages are named after the branch,** so they keep their addresses when the order changes.

The pages explain what to change, not why. That is for the course notes.

## The lecture's page

**Crates, holding files, holding edits.** A file belongs to the nearest crate above it, found from its
`Cargo.toml`. Files outside every crate are under "Project root".

| In the diff | On the page | Header |
| --- | --- | --- |
| A new file | Create file | Orange |
| Only new lines | Insert code, between the lines above and below | Blue |
| Only removed lines | Delete code | Plum |
| Lines removed and added together | Find and replace | Purple |
| Code added to a file of blank lines | Replace everything | Purple |
| A deleted file | Delete file | Red |
| A file with a new path | Rename or move file, then its edits | Mustard |

- Every header is a strong colour, over a body in a muted form of it. Red and green are kept for the code,
  so that it stands out. Only "Delete file" is red too, as it holds no code.
- Red code is to be found and swapped out or deleted, green is to be pasted, and grey is to be left
  alone. The instructions say the same in words.
- Code to find or paste has a copy button.
- Every block has a chevron that collapses it, and every edit a "Done" tick that the browser remembers.

## The page of finished code

"Finished code" is under the lecture in the sidebar. It shows the project as the branch has it, for a
student to check their work against, or to catch up from. It has no edits.

**Every file, in its crate's block:**

| File | Its block |
| --- | --- |
| New, changed or renamed in the lecture | The whole file, with a button that copies it |
| Not changed in the lecture | One line, tagged UNCHANGED, with no code |
| Changed, but written by a tool | One line, tagged GENERATED, with no code |

With `full = true` in `settings.toml`, the page has the whole source instead. Every file has its code and a copy
button, whether or not the lecture changed it, and so do those in `generated`. No file is tagged, here or in the
tree. A file that isn't text isn't there.

A deleted file isn't there, as it is no longer in the project. The code is on a plain background: green
means code to paste in as part of an edit.

**The whole project,** as a tree in the right margin that stays there while the page scrolls. It shows the
project's real folders, not the crates, so each crate is in its workspace's folder. New, changed
and renamed files are tagged, unless the page has the whole source. The file being read is highlighted, and clicking one goes to it. Where there
is no room for a margin, the tree is at the top of the page.

## How the edits are made

- **From the bottom of a file up.** An edit moves only the lines below it, so every line number is
  right in the file as the student opened it, even if they skip an edit.
- **A search finds one place.** When the code to find is in the file more than once, the lines around
  it are taken in until there is only one match.
- **Changes close together are one edit,** when two unchanged lines or fewer are between them. Two
  insertions stay apart.
- **A file of blank lines is replaced whole,** in one edit, as it has no code to find.
- **Every edit is tried.** Each is applied to the real file as it is made. If the result isn't the
  lecture's file, nothing is written.

## What stops a lecture being added

Nothing is written until both pages are ready. The command stops when:

- the branch isn't in the layout, or doesn't exist;
- there is no branch for the lecture before it;
- a changed file isn't text, or changed only in its line ends or permissions; or
- the edits don't give the lecture's file.

`course-branch.toml` also names files a student doesn't type. Those in `exclude`
are on no page. Those in `generated` are only on the "Finished code" page, with no code. A name with no `/`
means that file in any folder, and a name ending in `/` means everything in that folder. A name that starts
with `./` means only the file at the project's root. The book itself is always left out:

```toml
exclude = [".claude/"]
generated = ["Cargo.lock"]
```

## How it works

1. The `git2` crate, which has git built in, compares the lecture with the last commit of the one before it.
   For the branch that is checked out, it first saves the project's files in memory, not to the repository,
   which never changes. Files that `.gitignore` names are left out.
2. Each page is HTML around ordinary Markdown code blocks, so mdBook highlights the code. Rust blocks get
   the `noplayground` class, which stops mdBook wrapping them in a hidden `fn main`, and lines mdBook would
   hide are escaped.
3. The book turns mdBook's own preprocessors off, because one of them would act on a link helper, such as
   an include, that is in a lecture's code.

The HTML holds all the text. The JavaScript adds the chevrons, copy buttons, ticks and highlight, and lets
a section's name open it. The CSS and JavaScript are in `src/init/book/assets/`, and `init` copies them to a new book.

| Module | Holds |
| --- | --- |
| `add_current` | Adding the checked-out lecture, from `settings.toml`. |
| `run` | Adding a lecture to a book, from its `course-branch.toml`. |
| `stub` | Adding a `settings.toml`, and the text it starts with. |
| `init` | Making a new book. |
| `settings_table`, `names` | Reading `settings.toml`, and filling in names such as `{root}`. |
| `course`, `course_lecture` | The course in `settings.toml`. |
| `course_settings` | What `settings.toml` says about a new book. |
| `course_summary` | Adding one lecture to `SUMMARY.md`. |
| `cli`, `command` | The command line. |
| `summary` | Putting the course in `course-branch.toml` in `SUMMARY.md`. |
| `git`, `raw_change`, `hunk` | Reading the repository, and what differs between branches and between files. |
| `settings`, `section`, `listed_lecture` | What `course-branch.toml` says. |
| `lecture`, `group` | A lecture's changes and its finished files, grouped by crate. |
| `change`, `kind` | A changed file, and what the student does about it. |
| `finished_file`, `finished_state` | A file at the end of a lecture. |
| `edit` | Making the edits, and applying them. |
| `render`, `tree` | The HTML. |

## Still to do

1. The licence: `MIT`, or `MIT OR Apache-2.0`, which is usual for Rust.
2. A few real lectures, then publish. A published version can't be replaced, only withdrawn.
