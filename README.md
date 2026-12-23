# mdbook-course-branch

For authors of coding courses whose lectures are git branches. It compares a lecture's branch with the one
before it, and writes the lecture's pages in an [mdBook](https://rust-lang.github.io/mdBook/): the changes, edit
by edit, and the finished code.

`stub` and `init`, below, start a course from `.mdbook-course-branch/settings.toml`. Adding a lecture doesn't read
that file yet: it still uses the older `course-branch.toml`, which [DESIGN.md](DESIGN.md) describes.

## Add it to a course

You need Rust 1.100 or later, a C compiler and mdBook. In the course's repository, add this one as a submodule:

```shell
git submodule add https://github.com/TonyMarkham/mdbook-course-branch.git tools/mdbook-course-branch
```

Then install the command, and again whenever the tool changes:

```shell
cargo install --path tools/mdbook-course-branch
```

In a fresh clone of the course, get the submodule first:

```shell
git submodule update --init
```

### Leave the submodule out of the lectures

The submodule isn't a file a page can show, so a lecture where it is new or has changed stops with an error. Leave
out both it and the file git lists it in:

```toml
exclude = ["tools/mdbook-course-branch", ".gitmodules"]
```

### Run the command from the course

Run it from the course's own folders, not from inside `tools/mdbook-course-branch`. The command works on the
repository it is run in, and in there that is the tool's own.

### Add it before making the lecture branches

Each branch of the course remembers its own version of the submodule. Add it to the finished course, such as
`course/done`, before making the blank branch and the lectures from it, so that they all have it.

After switching branches, `git submodule update` checks out the version that branch remembers, which may be older.
The installed command stays as it was.

### Or keep it outside the course

To work on the tool without the course tracking it, clone it beside the course and install it from there:

```shell
cargo install --path ../mdbook-course-branch
```

## Start a book

Both commands work from any folder in the course.

1. Add the settings, in `.mdbook-course-branch/settings.toml` at the root of the repository:

   ```shell
   mdbook-course-branch stub
   ```

2. In that file, set `book`, the folder for the new book, and `course_title`. Add the two names above to `exclude`.

3. Make the book:

   ```shell
   mdbook-course-branch init
   ```

4. Look at it, using the folder you gave as `book`:

   ```shell
   mdbook serve docs/mdbook/coding-book --open
   ```

Neither command replaces a file that is already there.
