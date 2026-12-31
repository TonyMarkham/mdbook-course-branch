use mdbook_course_branch::{add_current, init, stub};

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use tempfile::TempDir;

const FOLDER: &str =
    "docs/mdbook/coding-book/src/S01 - Getting Started/S01 - L01 - Getting Started";
const SUMMARY: &str = "docs/mdbook/coding-book/src/SUMMARY.md";

/// A project with the stub's settings and book, on the branch of its lecture.
/// `base` has `a.txt`, which the lecture changes.
fn course() -> TempDir {
    let project = TempDir::new().unwrap();
    let path = project.path();
    git(path, &["init", "-q", "-b", "course/00-blank"]);
    save(path, "a.txt", "1\n");
    git(path, &["add", "-A"]);
    git(path, &["commit", "-qm", "blank"]);
    git(path, &["checkout", "-q", "-b", "course/S01/L01"]);
    save(path, "a.txt", "2\n");
    stub(path).unwrap();
    init(path, None).unwrap();
    project
}

fn save(folder: &Path, path: &str, text: &str) {
    let path = folder.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn read(folder: &Path, path: &str) -> String {
    fs::read_to_string(folder.join(path)).unwrap()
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

/// Every file in the project outside `.git`, with its contents.
fn files(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut files = Vec::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_file() {
                files.push((path.clone(), fs::read(path).unwrap()));
            } else if !path.ends_with(".git") {
                folders.push(path);
            }
        }
    }
    files.sort();
    files
}

#[test]
fn given_the_stubs_settings_when_added_then_the_lecture_is_compared_with_base() {
    // given
    let course = course();

    // when
    let report = add_current(&course.path().join("docs"), None).unwrap();

    // then
    assert!(report.contains("from course/00-blank to course/S01/L01"));
    let changes = read(course.path(), &format!("{FOLDER}/changes.md"));
    assert!(
        changes.contains("# S01 - L01 - Getting Started\n"),
        "{changes}"
    );
    assert!(changes.contains("Find and replace"), "{changes}");
    let code = read(course.path(), &format!("{FOLDER}/code.md"));
    assert!(code.contains("\n# Code\n"), "{code}");
    for unwanted in ["settings.toml", "book.toml", "Create file"] {
        assert!(!changes.contains(unwanted), "{unwanted}");
        assert!(!code.contains(unwanted), "{unwanted}");
    }
    assert!(read(course.path(), SUMMARY).ends_with(
        "\n\n- [S01 - Getting Started]()\n  \
         - [S01 - L01 - Getting Started](<S01 - Getting Started/S01 - L01 - Getting Started/changes.md>)\n    \
         - [Code](<S01 - Getting Started/S01 - L01 - Getting Started/code.md>)\n"
    ));
}

#[test]
fn given_full_when_added_then_the_code_page_is_every_text_file_with_no_tags() {
    // given
    let course = course();
    let path = course.path();
    let settings = ".mdbook-course-branch/settings.toml";
    let text = read(path, settings)
        .replace("full = false", "full = true")
        .replace("exclude = [", "generated = [\"made.txt\"]\nexclude = [");
    git(path, &["checkout", "-q", "course/00-blank"]);
    save(path, "a.txt", "1\n");
    save(path, "same.txt", "not changed\n");
    save(path, "made.txt", "old\n");
    fs::write(path.join("image.png"), [0x89, 0, 0xff]).unwrap();
    git(path, &["add", "a.txt", "same.txt", "made.txt", "image.png"]);
    git(path, &["commit", "-qm", "more"]);
    git(path, &["checkout", "-q", "-B", "course/S01/L01"]);
    save(path, "a.txt", "2\n");
    save(path, "made.txt", "by a tool\n");
    save(path, settings, &text);

    // when
    add_current(path, None).unwrap();

    // then
    let code = read(path, &format!("{FOLDER}/code.md"));
    for wanted in ["2", "not changed", "by a tool"] {
        assert!(
            code.contains(&format!("data-code=\"{wanted}&#10;\"")),
            "{wanted}: {code}"
        );
    }
    for unwanted in ["course-tag", "course-slim", "image.png", "settings.toml"] {
        assert!(!code.contains(unwanted), "{unwanted}: {code}");
    }
    let changes = read(path, &format!("{FOLDER}/changes.md"));
    assert!(changes.contains("a.txt"), "{changes}");
    assert!(!changes.contains("same.txt"), "{changes}");
}

#[test]
fn given_a_lecture_in_the_book_when_added_again_then_only_its_pages_change() {
    // given
    let course = course();
    add_current(course.path(), None).unwrap();
    let summary = read(course.path(), SUMMARY);
    save(course.path(), "a.txt", "3\n");

    // when
    let report = add_current(course.path(), None).unwrap();

    // then
    assert_eq!(report.matches("wrote").count(), 2, "{report}");
    assert!(read(course.path(), &format!("{FOLDER}/changes.md")).contains("data-code=\"3\""));
    assert_eq!(read(course.path(), SUMMARY), summary);
}

#[test]
fn given_a_branch_that_is_not_in_the_settings_when_added_then_nothing_is_written() {
    // given
    let course = course();
    git(course.path(), &["checkout", "-q", "-b", "other"]);
    let before = files(course.path());

    // when
    let error = add_current(course.path(), None).unwrap_err().to_string();

    // then
    assert!(
        error.contains("other isn't the branch of a lecture"),
        "{error}"
    );
    assert_eq!(files(course.path()), before);
}

#[test]
fn given_no_book_when_added_then_the_error_names_the_init_command() {
    // given
    let course = course();
    fs::remove_dir_all(course.path().join("docs")).unwrap();
    let before = files(course.path());

    // when
    let error = add_current(course.path(), None).unwrap_err().to_string();

    // then
    assert!(error.contains("init command"), "{error}");
    assert_eq!(files(course.path()), before);
}

#[test]
fn given_other_settings_when_used_then_the_default_ones_are_not() {
    // given
    let course = course();
    let default = course.path().join(".mdbook-course-branch/settings.toml");
    let elsewhere = TempDir::new().unwrap();
    let custom = elsewhere.path().join("mine.toml");
    let text = fs::read_to_string(&default)
        .unwrap()
        .replace("docs/mdbook/coding-book", "docs/other")
        .replace("changes.md", "steps.md");
    fs::write(&custom, text).unwrap();
    fs::write(&default, "not toml").unwrap();

    // when
    init(course.path(), Some(&custom)).unwrap();
    add_current(course.path(), Some(&custom)).unwrap();

    // then
    let folder = FOLDER.replace("docs/mdbook/coding-book", "docs/other");
    assert!(course.path().join(folder).join("steps.md").is_file());
    assert!(!course.path().join(FOLDER).exists());
}
