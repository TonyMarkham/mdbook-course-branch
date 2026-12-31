pub(crate) const BOOK_FILE: &str = "book.toml";
pub(crate) const SUMMARY_FILE: &str = "SUMMARY.md";
/// Where mdBook looks for pages when `book.toml` doesn't say.
pub(crate) const DEFAULT_SOURCE_FOLDER: &str = "src";

/// This program's own settings, beside `book.toml`.
pub(crate) const SETTINGS_FILE: &str = "course-branch.toml";

/// Where a course's settings go, at the root of its repository.
pub(crate) const COURSE_FOLDER: &str = ".mdbook-course-branch/";
pub(crate) const COURSE_SETTINGS_FILE: &str = "settings.toml";
/// The settings a new course starts from.
pub(crate) const STUB: &str = include_str!("../stub/settings.toml");

/// The settings that name the book's folder and title.
pub(crate) const BOOK_KEY: &str = "book";
pub(crate) const TITLE_KEY: &str = "course_title";
/// The other settings, at the top, in a section, and in a lecture.
pub(crate) const BASE_KEY: &str = "base";
pub(crate) const EXCLUDE_KEY: &str = "exclude";
pub(crate) const GENERATED_KEY: &str = "generated";
pub(crate) const SECTION_KEY: &str = "section";
pub(crate) const SECTION_TITLE_KEY: &str = "section_title";
pub(crate) const LECTURE_KEY: &str = "lecture";
pub(crate) const LECTURE_TITLE_KEY: &str = "lecture_title";
pub(crate) const BRANCH_KEY: &str = "branch";
pub(crate) const CHANGES_DOC_KEY: &str = "changes_doc";
pub(crate) const FULL_KEY: &str = "full";
pub(crate) const FINISHED_DOC_KEY: &str = "finished_doc";
pub(crate) const FINISHED_TITLE_KEY: &str = "finished_title";
/// The start of a path in `exclude` or `generated` that is from the project's
/// root only.
pub(crate) const ROOT_PREFIX: &str = "./";
/// What a page's file and folders can't have in their names: Windows refuses
/// all but the last two, which mean something else in a web address.
pub(crate) const NOT_IN_FILE_NAMES: &str = "<>:\"/\\|?*#%";

/// A new book's `book.toml`. `TITLE_PLACEHOLDER` is where its own title goes.
pub(crate) const NEW_BOOK_CONFIG: &str = include_str!("../init/book/book.toml");
pub(crate) const TITLE_PLACEHOLDER: &str = "\"My Course\"";
/// A new book's list of pages, and its first page, which is the author's to
/// write.
pub(crate) const NEW_BOOK_SUMMARY: &str = "src/SUMMARY.md";
pub(crate) const STARTER_PAGE: &str = "src/README.md";
/// The other files of a new book. `.gitignore` leaves out what mdBook builds.
pub(crate) const NEW_BOOK_FILES: [(&str, &str); 9] = [
    (".gitignore", "/book/\n"),
    (
        "assets/book.css",
        include_str!("../init/book/assets/book.css"),
    ),
    (
        "assets/callouts.css",
        include_str!("../init/book/assets/callouts.css"),
    ),
    (
        "assets/callouts.js",
        include_str!("../init/book/assets/callouts.js"),
    ),
    (
        "assets/course-branch.css",
        include_str!("../init/book/assets/course-branch.css"),
    ),
    (
        "assets/course-branch.js",
        include_str!("../init/book/assets/course-branch.js"),
    ),
    (
        "assets/layout.css",
        include_str!("../init/book/assets/layout.css"),
    ),
    (
        "assets/themes.css",
        include_str!("../init/book/assets/themes.css"),
    ),
    (
        "assets/themes.js",
        include_str!("../init/book/assets/themes.js"),
    ),
];

/// The start of every page this program writes.
pub(crate) const PAGE_NOTE: &str =
    "<!-- Written by mdbook-course-branch, which replaces any change made here. -->\n";
pub(crate) const PAGE_SUFFIX: &str = ".md";
pub(crate) const FINISHED_NAME: &str = "Finished code";
pub(crate) const FINISHED_SUFFIX: &str = "-finished-code.md";

/// The start of every line for a section in `SUMMARY.md`, before its number.
pub(crate) const SECTION_START: &str = "- [S";

/// Git's name for what is checked out.
pub(crate) const HEAD: &str = "HEAD";
/// The pattern for every file in the project, in any folder.
pub(crate) const ALL_FILES: &str = "*";
/// Saves to memory before anywhere else: libgit2 gives the repository's own
/// folders 1 and 2, and the highest number goes first.
pub(crate) const MEMORY_PRIORITY: i32 = 1000;
/// The start of a local branch's full name.
pub(crate) const LOCAL_BRANCHES: &str = "refs/heads/";
/// Tried when a course branch exists only on the remote, as in a fresh clone.
pub(crate) const REMOTE_PREFIX: &str = "origin/";

pub(crate) const MANIFEST: &str = "Cargo.toml";

/// Two changes with this many unchanged lines or fewer between them are shown
/// as one edit.
pub(crate) const MERGE_GAP: usize = 2;

/// The shortest fence Markdown allows.
pub(crate) const MIN_FENCE: usize = 3;

/// The highlighter's name for each file extension it knows.
pub(crate) const LANGUAGES: [(&str, &str); 15] = [
    ("bash", "bash"),
    ("css", "css"),
    ("html", "html"),
    ("js", "javascript"),
    ("json", "json"),
    ("md", "markdown"),
    ("py", "python"),
    ("rs", "rust"),
    ("sh", "bash"),
    ("sql", "sql"),
    ("toml", "toml"),
    ("ts", "typescript"),
    ("xml", "xml"),
    ("yaml", "yaml"),
    ("yml", "yaml"),
];
pub(crate) const PLAIN_LANGUAGE: &str = "text";
pub(crate) const RUST_LANGUAGE: &str = "rust";
/// Stops mdBook wrapping Rust code in a hidden `fn main`.
pub(crate) const RUST_FENCE: &str = "rust,noplayground";

/// The style of code the student searches for, pastes, and leaves alone.
pub(crate) const FIND_STYLE: &str = "course-old";
pub(crate) const PASTE_STYLE: &str = "course-new";
pub(crate) const KEEP_STYLE: &str = "course-keep";
