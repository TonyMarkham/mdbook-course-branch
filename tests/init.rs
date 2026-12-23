use mdbook_course_branch::{init, stub};

use git2::Repository;
use std::{
    fs,
    path::{Path, PathBuf},
};
use tempfile::TempDir;
use toml::Table;

/// The book's folder in the settings that `stub` writes.
const BOOK: &str = "docs/mdbook/coding-book";

fn project() -> TempDir {
    let project = TempDir::new().unwrap();
    Repository::init(project.path()).unwrap();
    project
}

/// A project whose settings are this text.
fn project_with(settings: &str) -> TempDir {
    let project = project();
    fs::write(stub(project.path()).unwrap(), settings).unwrap();
    project
}

fn read_toml(file: PathBuf) -> Table {
    fs::read_to_string(file).unwrap().parse().unwrap()
}

/// The files `book.toml` names in one of its lists.
fn listed(config: &Table, key: &str) -> Vec<String> {
    config["output"]["html"][key]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| name.as_str().unwrap().to_owned())
        .collect()
}

fn holds_only_settings(project: &Path) -> bool {
    fs::read_dir(project).unwrap().count() == 2
}

#[test]
fn given_a_folder_inside_a_project_when_initialised_then_the_whole_book_is_made_from_its_root() {
    // given
    let project = project();
    stub(project.path()).unwrap();
    let inside = project.path().join("crates/app");
    fs::create_dir_all(&inside).unwrap();

    // when
    init(&inside, None).unwrap();

    // then
    let book = project.path().join(BOOK);
    let config = read_toml(book.join("book.toml"));
    assert_eq!(config["book"]["title"].as_str(), Some("My Course"));
    for key in ["additional-css", "additional-js"] {
        for name in listed(&config, key) {
            assert!(book.join(&name).is_file(), "{name} is missing");
        }
    }
    assert_eq!(
        fs::read_to_string(book.join("src/README.md")).unwrap(),
        "# My Course\n"
    );
    // The stub's settings have a section with a lecture, which is ignored.
    assert_eq!(
        fs::read_to_string(book.join("src/SUMMARY.md")).unwrap(),
        "# Summary\n\n[My Course](README.md)\n"
    );
    assert_eq!(fs::read_dir(book.join("src")).unwrap().count(), 2);
    assert_eq!(fs::read_dir(inside).unwrap().count(), 0);
}

#[test]
fn given_part_of_a_book_when_initialised_then_nothing_is_written() {
    // given
    let project = project();
    stub(project.path()).unwrap();
    let book = project.path().join(BOOK);
    fs::create_dir_all(book.join("src")).unwrap();
    fs::write(book.join("src/SUMMARY.md"), "mine").unwrap();

    // when
    let error = init(project.path(), None).unwrap_err();

    // then
    assert!(error.to_string().contains("already there"), "{error}");
    assert_eq!(
        fs::read_to_string(book.join("src/SUMMARY.md")).unwrap(),
        "mine"
    );
    assert_eq!(fs::read_dir(book).unwrap().count(), 1);
}

#[test]
fn given_no_settings_when_initialised_then_the_error_names_the_stub_command() {
    // given
    let project = project();

    // when
    let error = init(project.path(), None).unwrap_err();

    // then
    assert!(error.to_string().contains("stub command"), "{error}");
}

#[test]
fn given_a_bad_book_folder_when_initialised_then_nothing_is_written() {
    for book in ["", ".", "../book", "/book", "docs/{root}"] {
        // given
        let project = project_with(&format!("book = \"{book}\"\ncourse_title = \"t\"\n"));

        // when
        let result = init(project.path(), None);

        // then
        assert!(result.is_err(), "{book}");
        assert!(holds_only_settings(project.path()), "{book}");
    }
}

#[test]
fn given_a_bad_title_when_initialised_then_nothing_is_written() {
    for title in ["", "course_title = \" \"", "course_title = \"a\\nb\""] {
        // given
        let project = project_with(&format!("book = \"book\"\n{title}\n"));

        // when
        let error = init(project.path(), None).unwrap_err();

        // then
        assert!(error.to_string().contains("course_title"), "{error}");
        assert!(holds_only_settings(project.path()), "{title}");
    }
}

#[test]
fn given_a_title_with_quotes_when_initialised_then_the_book_can_be_read() {
    // given
    let project = project_with("book = \"book\"\ncourse_title = 'Say \"hi\"'\n");

    // when
    init(project.path(), None).unwrap();

    // then
    let config = read_toml(project.path().join("book/book.toml"));
    assert_eq!(config["book"]["title"].as_str(), Some("Say \"hi\""));
}
