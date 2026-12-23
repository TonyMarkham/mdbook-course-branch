use mdbook_course_branch::stub;

use git2::Repository;
use std::fs;
use tempfile::TempDir;
use toml::Table;

const SETTINGS: &str = ".mdbook-course-branch/settings.toml";

#[test]
fn given_a_folder_inside_a_project_when_stubbed_then_the_settings_are_at_its_root() {
    // given
    let project = TempDir::new().unwrap();
    Repository::init(project.path()).unwrap();
    let inside = project.path().join("docs/book");
    fs::create_dir_all(&inside).unwrap();

    // when
    let file = stub(&inside).unwrap();

    // then
    let expected = project.path().join(SETTINGS);
    assert_eq!(
        file.canonicalize().unwrap(),
        expected.canonicalize().unwrap()
    );
    let settings: Table = fs::read_to_string(expected).unwrap().parse().unwrap();
    for key in ["book", "root", "base", "exclude", "section"] {
        assert!(settings.contains_key(key), "{key} is missing");
    }
}

#[test]
fn given_settings_when_stubbed_then_they_are_left_alone() {
    // given
    let project = TempDir::new().unwrap();
    Repository::init(project.path()).unwrap();
    let file = stub(project.path()).unwrap();
    fs::write(&file, "mine").unwrap();

    // when
    let error = stub(project.path()).unwrap_err();

    // then
    assert!(error.to_string().contains("already there"), "{error}");
    assert_eq!(fs::read_to_string(file).unwrap(), "mine");
}

#[test]
fn given_a_folder_outside_every_repository_when_stubbed_then_nothing_is_written() {
    // given
    let folder = TempDir::new().unwrap();

    // when
    let result = stub(folder.path());

    // then
    assert!(result.is_err());
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
}
