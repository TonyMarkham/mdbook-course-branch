use mdbook_course_branch::add;

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use tempfile::TempDir;

const ONE: &str = "course/one";
const TWO: &str = "two";

const LAYOUT: &str = "
[[section]]
title = \"Core\"

[[section.lecture]]
title = \"The first\"
branch = \"course/one\"

[[section.lecture]]
title = \"The second\"
branch = \"two\"

[[section.lecture]]
title = \"The third\"
branch = \"missing\"
";

/// A repository with two lectures, and an empty book in `book/` that isn't in
/// either. The second lecture is checked out.
fn course(one: &[(&str, &str)], two: &[(&str, &str)]) -> TempDir {
    let folder = TempDir::new().unwrap();
    git(folder.path(), &["init", "-q"]);
    fs::write(folder.path().join(".git/info/exclude"), "/book/\n").unwrap();
    lecture(folder.path(), ONE, one);
    git(folder.path(), &["rm", "-rq", "."]);
    lecture(folder.path(), TWO, two);
    save(folder.path(), "book/book.toml", "[book]\ntitle = \"t\"\n");
    save(folder.path(), "book/src/SUMMARY.md", "# Summary\n");
    save(folder.path(), "book/course-branch.toml", LAYOUT);
    folder
}

fn lecture(folder: &Path, name: &str, files: &[(&str, &str)]) {
    git(folder, &["checkout", "-q", "-b", name]);
    for (path, text) in files {
        save(folder, path, text);
    }
    git(folder, &["add", "-A"]);
    git(folder, &["commit", "-qm", name]);
}

fn save(folder: &Path, path: &str, text: &str) {
    let path = folder.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn git(folder: &Path, arguments: &[&str]) {
    let settings = [
        "user.name=t",
        "user.email=t@example.com",
        "core.autocrlf=false",
    ];
    let status = Command::new("git")
        .args(settings.iter().flat_map(|setting| ["-c", setting]))
        .args(arguments)
        .current_dir(folder)
        .status()
        .unwrap();
    assert!(status.success(), "{arguments:?}");
}

fn page(course: &TempDir, path: &str) -> String {
    fs::read_to_string(course.path().join("book/src").join(path)).unwrap()
}

/// The block of one file on the "Finished code" page.
fn file_block<'a>(page: &'a str, path: &str) -> &'a str {
    page.split("<section ")
        .find(|block| block.contains(&format!("<span class=\"course-file\">{path}</span>")))
        .unwrap()
}

/// The names in the "Finished code" page's tree, indented by their depth.
fn tree_lines(page: &str) -> Vec<String> {
    let tree = page.split("<nav ").nth(1).unwrap();
    let tree = tree.split("</nav>").next().unwrap();
    let mut depth: usize = 0;
    let mut lines = Vec::new();
    for line in tree.lines() {
        depth += line.matches("<ul>").count();
        if line.contains("course-entry") {
            let name = line.split("<span>").nth(1).unwrap();
            let name = name.split("</span>").next().unwrap();
            lines.push(format!("{}{name}", "  ".repeat(depth - 1)));
        }
        depth -= line.matches("</ul>").count();
    }
    lines
}

#[test]
fn given_a_checked_out_lecture_when_added_then_only_its_pages_are_written() {
    // given
    let manifest = "[package]\nname = \"app\"\n";
    let long = "fn long() {\n    one();\n    two();\n    three();\n}\n";
    let course = course(
        &[
            ("Cargo.toml", manifest),
            ("src/main.rs", "fn main() {\n}\n"),
            ("src/gone.rs", "gone\n"),
            ("src/old.rs", long),
        ],
        &[
            ("Cargo.toml", manifest),
            ("src/main.rs", "fn main() {\n    go();\n}\n"),
            ("src/new/mod.rs", "pub fn go() {}\n"),
            ("src/moved.rs", long),
        ],
    );

    // when
    let report = add(&course.path().join("book"), None).unwrap();

    // then
    assert!(report.contains("The second"), "{report}");
    assert!(report.contains(ONE), "{report}");
    let changes = page(&course, "two.md");
    for wanted in [
        "# The second\n",
        "Crate app",
        "Create file",
        "It goes in a new folder, <span class=\"course-file\">src/new</span>",
        "Insert code",
        "data-code=\"    go();\"",
        "Rename file",
        "course-delete-file",
        "src/old.rs → src/moved.rs",
        "Delete the whole file <span class=\"course-file\">src/gone.rs</span>",
    ] {
        assert!(
            changes.contains(wanted),
            "{wanted} is missing from {changes}"
        );
    }
    // The lecture's two pages, and `SUMMARY.md`.
    let files = fs::read_dir(course.path().join("book/src")).unwrap();
    assert_eq!(files.count(), 3);
    let summary = page(&course, "SUMMARY.md");
    assert!(summary.contains("[L02 The second](two.md)"), "{summary}");
    assert!(!summary.contains("L01"), "{summary}");
}

#[test]
fn given_a_lecture_in_the_book_when_another_is_added_then_it_is_not_touched() {
    // given
    let course = course(&[("a.txt", "1\n")], &[("a.txt", "2\n")]);
    let book = course.path().join("book");
    add(&book, Some(TWO)).unwrap();
    let path = "two.md";
    save(&book, &format!("src/{path}"), "changed by hand");

    // when
    add(&book, Some(ONE)).unwrap();

    // then
    assert_eq!(page(&course, path), "changed by hand");
    assert!(page(&course, "course/one.md").contains("Create file"));
    let summary = page(&course, "SUMMARY.md");
    assert!(summary.find("L01 The first").unwrap() < summary.find("L02 The second").unwrap());
}

#[test]
fn given_a_workspace_when_added_then_files_are_grouped_by_crate() {
    // given
    let course = course(
        &[("Cargo.toml", "[workspace]\n")],
        &[
            ("Cargo.toml", "[workspace]\n"),
            ("a/Cargo.toml", "[package]\nname = \"first\"\n"),
            ("b/Cargo.toml", "[package]\nname = \"second\"\n"),
            ("README.md", "Hello\n"),
        ],
    );

    // when
    add(&course.path().join("book"), None).unwrap();

    // then
    let changes = page(&course, "two.md");
    let places: Vec<usize> = ["\">Project root<", "\">Crate first<", "\">Crate second<"]
        .iter()
        .map(|name| changes.find(name).unwrap())
        .collect();
    assert!(places.is_sorted());
}

#[test]
fn given_a_lecture_when_added_then_a_page_of_whole_files_follows_it() {
    // given
    let kept = "same\n";
    let course = course(
        &[
            ("Cargo.lock", "1\n"),
            (".secret/a.txt", kept),
            ("changed.txt", "one\ntwo\n"),
            ("gone.txt", "a file that goes away\n"),
            ("kept.txt", kept),
        ],
        &[
            ("Cargo.lock", "2\n"),
            (".secret/a.txt", kept),
            ("changed.txt", "one\n2\n"),
            ("empty.txt", ""),
            ("kept.txt", kept),
            ("new.txt", "new\n"),
        ],
    );
    save(
        course.path(),
        "book/course-branch.toml",
        &format!("exclude = [\".secret/\"]\ngenerated = [\"Cargo.lock\"]\n{LAYOUT}"),
    );

    // when
    add(&course.path().join("book"), None).unwrap();

    // then
    let finished = page(&course, "two-finished-code.md");
    assert!(file_block(&finished, "changed.txt").contains("data-code=\"one&#10;2&#10;\""));
    assert!(file_block(&finished, "new.txt").contains("data-code=\"new&#10;\""));
    assert!(file_block(&finished, "empty.txt").contains("This file is empty."));
    for (path, label) in [("kept.txt", "UNCHANGED"), ("Cargo.lock", "GENERATED")] {
        let block = file_block(&finished, path);
        assert!(block.contains(label), "{block}");
        assert!(!block.contains("data-code"), "{block}");
    }
    for unwanted in ["gone.txt", ".secret", "course-step", "course-do"] {
        assert!(!finished.contains(unwanted), "{unwanted} is in {finished}");
    }
    assert!(!page(&course, "two.md").contains("Cargo.lock"));
}

#[test]
fn given_two_workspaces_when_added_then_the_tree_shows_every_file_in_its_own_folder() {
    // given
    let course = course(
        &[("a.txt", "1\n")],
        &[
            ("a.txt", "1\n"),
            ("one/Cargo.toml", "[workspace]\n"),
            (
                "one/crates/first/Cargo.toml",
                "[package]\nname = \"first\"\n",
            ),
            ("one/crates/first/src/lib.rs", "\n"),
            ("two/Cargo.toml", "[workspace]\n"),
            (
                "two/crates/second/Cargo.toml",
                "[package]\nname = \"second\"\n",
            ),
        ],
    );

    // when
    add(&course.path().join("book"), None).unwrap();

    // then
    let finished = page(&course, "two-finished-code.md");
    assert_eq!(
        tree_lines(&finished),
        [
            "Project root",
            "  a.txt",
            "  one",
            "    Cargo.toml",
            "    crates",
            "      first",
            "        Cargo.toml",
            "        src",
            "          lib.rs",
            "  two",
            "    Cargo.toml",
            "    crates",
            "      second",
            "        Cargo.toml",
        ]
    );
    // The page has the crates after the files outside them, so the tree is not
    // in the page's order. Every link must still go to its own file's block.
    for (name, path) in [
        ("lib.rs", "src/lib.rs"),
        ("a.txt", "a.txt"),
        ("Cargo.toml", "two/Cargo.toml"),
    ] {
        let block = file_block(&finished, path);
        let id = block.split("id=\"").nth(1).unwrap().split('"').next();
        let link = format!("href=\"#{}\"><span>{name}</span>", id.unwrap());
        assert!(finished.contains(&link), "{link} is not in {finished}");
    }
}

#[test]
fn given_a_branch_that_cannot_be_added_when_added_then_nothing_is_written() {
    // given
    let course = course(&[("a.txt", "1\n")], &[("a.txt", "a\0b")]);
    let book = course.path().join("book");

    for (branch, reason) in [
        ("main", "isn't in the layout"),
        ("missing", "there is no branch missing"),
        (TWO, "isn't text"),
    ] {
        // when
        let error = add(&book, Some(branch)).unwrap_err().to_string();

        // then
        assert!(error.contains(reason), "{error}");
        assert_eq!(page(&course, "SUMMARY.md"), "# Summary\n");
        assert!(!book.join("src/two.md").exists());
    }
}

#[test]
fn given_changes_that_are_not_committed_when_added_then_they_are_on_the_pages() {
    // given
    let course = course(
        &[("a.txt", "1\n"), ("b.txt", "1\n")],
        &[
            ("a.txt", "2\n"),
            ("b.txt", "1\n"),
            (".gitignore", "*.tmp\n"),
        ],
    );
    // The book is now a new folder like any other.
    fs::write(course.path().join(".git/info/exclude"), "").unwrap();
    save(course.path(), "a.txt", "changed since\n");
    save(course.path(), "new.txt", "never added\n");
    save(course.path(), "junk.tmp", "junk\n");
    save(course.path(), ".mdbook-course-branch/settings.toml", "\n");
    fs::remove_file(course.path().join("b.txt")).unwrap();
    let before = repository_files(course.path());

    // when
    let report = add(&course.path().join("book"), Some(TWO)).unwrap();

    // then
    assert!(report.contains("as they are now"), "{report}");
    let changes = page(&course, "two.md");
    for wanted in [
        "data-code=\"changed since\"",
        "data-code=\"never added\"",
        "Delete the whole file <span class=\"course-file\">b.txt</span>",
    ] {
        assert!(
            changes.contains(wanted),
            "{wanted} is missing from {changes}"
        );
    }
    let finished = page(&course, "two-finished-code.md");
    for unwanted in ["junk.tmp", "book.toml", "b.txt", "settings.toml"] {
        assert!(!finished.contains(unwanted), "{unwanted} is in {finished}");
    }
    assert_eq!(repository_files(course.path()), before);
}

/// Every file git keeps for a repository, with its contents.
fn repository_files(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut folders = vec![folder.join(".git")];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                files.insert(path.clone(), fs::read(path).unwrap());
            }
        }
    }
    files
}

#[test]
fn given_a_lecture_already_in_the_book_when_added_again_then_nothing_is_written() {
    // given
    let course = course(&[("a.txt", "1\n")], &[("a.txt", "2\n")]);
    let book = course.path().join("book");
    let first = add(&book, None).unwrap();

    // when
    let second = add(&book, None).unwrap();

    // then
    assert_eq!(first.matches("wrote").count(), 3, "{first}");
    assert_eq!(second.matches("no change").count(), 3, "{second}");
}
