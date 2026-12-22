# mdbook-course-branch: design

An mdBook preprocessor for courses whose lectures are git branches. Each lecture's page tells the
student, edit by edit, how to turn the last lecture's code into this one's. The build applies those
edits to the real code and stops if they don't end up at exactly the lecture's branch.

## A lecture page

A page says once which two branches it goes between:

```markdown
<!-- course-branch from=course/S01-core/L01-errors to=course/S01-core/L02-the-app -->
```

`from` and `to` take anything git accepts: a branch, a tag or a commit. The crate knows nothing about
how a course names its branches.

The page then holds the author's own text, with edit blocks between it. The crate numbers the blocks
in the order they appear.

## The edit blocks

| Block | The student | Header |
| --- | --- | --- |
| Create file | makes a file and pastes all of it | Orange |
| Find and replace | finds some code and swaps it | Purple |
| Insert code | pastes code between two lines they can see | Teal |
| Delete | removes some code, or a whole file | Dark red |
| Rename file | gives a file a new name or folder | Grey |

Every block has:

- a header holding a chevron that collapses the block, its number, an icon, what to do, and the file;
- small numbered instructions in plain words, one for each thing the student does;
- a copy button on code they paste or search for, and on nothing else; and
- a "Done" tick, which the browser remembers, so a student can stop and come back.

Inside a block, red code is to be found and swapped out or deleted, green is to be pasted, and grey
is to be left alone. The instructions say the same in words, so nobody has to rely on colour.

### How the author writes them

A new file. Its code comes from the lecture's branch:

````markdown
```course-create path=src/config/mod.rs
```
````

If a later block on the page edits the new file, its first version goes inside the block.

Find and replace:

````markdown
```course-replace path=src/main.rs
--- find
    let greeting = Greeting::new("friend");
--- replace
    let greeting = Greeting::new(&config.name);
```
````

Insert. `--- after` is the line above the new code, and `--- before` the line below it. One of them
can be left out at the start or end of a file:

````markdown
```course-insert path=src/main.rs
--- after
    println!("Welcome to the greeter.");
--- insert
    let config = Config::from_args(std::env::args().skip(1));
--- before
    let greeting = Greeting::new(&config.name);
```
````

Delete a whole file, or only the code after `--- delete`:

````markdown
```course-delete path=src/defaults.rs
```
````

Rename:

````markdown
```course-rename from=src/greeting.rs to=src/greeter.rs
```
````

Blocks work in whole lines. The author never writes a line number: the crate works each one out from
the file as it stands at that step.

## The files in the lecture

A tree of the files the lecture changes, each tagged new, changed, deleted or renamed, with its steps
under it. Unchanged files are left out. It comes from git, and the page needs only:

````markdown
```course-files
```
````

- It sits in the right margin and stays there while the page scrolls.
- The step the student has reached is highlighted. Clicking a step goes to it, and opens it if it is
  collapsed.
- Where there is no room for a margin, it is a collapsible block at the top of the page instead.

## What stops the build

The message names the page and the block. The build stops when:

- a branch doesn't exist;
- the code to find or delete isn't in the file at that step, or is there more than once;
- an insert's two lines aren't next to each other, or are there more than once;
- a file git says has changed has no block, or ends up different from the lecture's branch; or
- a block has an option or a part the crate doesn't know.

So a student who follows every block has exactly the lecture's code. This doesn't check that the code
compiles between two blocks, only that the end is right.

Files a student doesn't type, such as `Cargo.lock`, are left out of the tree and the check:

```toml
[preprocessor.course-branch]
exclude = ["Cargo.lock"]
```

## What it doesn't do

- **Write explanations,** or choose the edits and their order. That is the author's work.
- **Create or change branches.** Every git command it runs is read-only.

## Setting up a book

```text
cargo install mdbook-course-branch
mdbook-course-branch install <book folder>
```

`install` copies the CSS and JavaScript into the book, and adds them and the preprocessor to
`book.toml`, keeping everything already there. mdBook 0.5 only: version 0.4 passes books to a
preprocessor in another format.

## How it works

1. mdBook sends the book as JSON, read with the `mdbook-preprocessor` crate.
2. The blocks are found with a Markdown parser, so a block shown as an example inside another code
   block is left alone.
3. `git diff` runs once for each pair of branches, over the whole repository. Limiting it to one path
   would make a renamed file look like a new one. Files are read from git, not from the working copy.
4. The page's blocks are applied, in order, to the files of the `from` branch, and the result is
   compared with the `to` branch.
5. Each block becomes HTML around ordinary Markdown code blocks, so mdBook highlights the code. Rust
   code gets the `noplayground` class, which stops mdBook wrapping it in a hidden `fn main`. mdBook
   hides Rust lines that start with `# `, so the crate escapes them.

The HTML holds all the text. The JavaScript adds the chevrons, copy buttons, ticks and highlight, so a
page can still be read without it.

It runs the `git` program instead of linking a git library. Anyone with course branches has git.

## The code

One package holding a library and a small program. It follows the `rust-standards` skill.

| Module | Holds |
| --- | --- |
| `page` | Finding the page's branches and its blocks. No I/O. |
| `git` | Running git. |
| `edit` | Applying the blocks to the files, and working out line numbers. No I/O. |
| `render` | Turning the blocks and the tree into HTML. No I/O. |
| `install` | Copying the CSS and JavaScript, and changing `book.toml`. |

## The sample

`sample/start` and the `sample/…` branches after it hold a small Rust app, and nothing of the crate.
Each branches from the one before, as a course's lectures do. `sample-book/` is a book about them.

| Branch | What it is there to test |
| --- | --- |
| `sample/start` | The starting point. |
| `sample/S01-Basics/L01-Greeting` | New files, and simple inserts. |
| `sample/S01-Basics/L02-Names` | Several edits to one file. |
| `sample/S01-Basics/L03-Config` | A rename, a deleted file, a new folder, and a `Cargo.lock` change. |
| `sample/S01-Basics/L04-Awkward` | Code that appears twice, long lines, deep indentation, a path with a space, and files that aren't Rust. |

## Order of work

1. One page of the sample book by hand, for L03, with the real CSS and JavaScript, until it looks
   right.
2. The crate, until it makes that same page from the branches, and then the other lectures' pages.
3. `install`, the README and the licence file.
4. A few real lectures, then publish. A published version can't be replaced, only withdrawn.

## To decide

1. **The order of a file's edits.** Either any order, with the crate working out the line numbers at
   each step, or always from the bottom up, so the numbers also hold for a student who skips an edit.
2. **The licence.** `MIT`, or `MIT OR Apache-2.0`, which is usual for Rust.
3. **A lecture that isn't committed yet.** Suggested: not in the first version.
4. **A fresh clone,** which has only `origin/course/…`. Suggested: use that when `course/…` doesn't
   exist.
