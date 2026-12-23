use crate::{MdbookCourseBranchResult, git::Git, raw_change::RawChange};

use git2::{FileMode, Oid, Repository};
use tempfile::TempDir;

/// Long enough for git to see that a file was renamed.
const LONG: &str = "one\ntwo\nthree\nfour\nfive\n";

/// A project with these files, each with its text and whether it is a link.
fn project(repository: &Repository, files: &[(&str, &str, bool)]) -> Oid {
    let mut tree = repository.treebuilder(None).unwrap();
    for (name, text, is_link) in files {
        let mode = if *is_link {
            FileMode::Link
        } else {
            FileMode::Blob
        };
        let blob = repository.blob(text.as_bytes()).unwrap();
        tree.insert(name, blob, mode.into()).unwrap();
    }
    tree.write().unwrap()
}

fn changes(
    from: &[(&str, &str, bool)],
    to: &[(&str, &str, bool)],
) -> MdbookCourseBranchResult<Vec<RawChange>> {
    let folder = TempDir::new().unwrap();
    let repository = Repository::init(folder.path()).unwrap();
    let from = project(&repository, from);
    let to = project(&repository, to);

    Git::open(folder.path())?.changes(from, to)
}

#[test]
fn given_every_status_when_compared_then_each_file_keeps_its_path() {
    // given
    let from = [
        ("a.rs", LONG, false),
        ("main.rs", "1\n", false),
        ("old.rs", "gone\n", false),
    ];
    let to = [
        ("b.rs", LONG, false),
        ("getting started.md", "new\n", false),
        ("main.rs", "2\n", false),
    ];

    // when
    let mut changes = changes(&from, &to).unwrap();

    // then
    changes.sort_by(|one, other| one.path().cmp(other.path()));
    assert_eq!(
        changes,
        [
            RawChange::Renamed {
                from: "a.rs".to_owned(),
                to: "b.rs".to_owned()
            },
            RawChange::Added {
                path: "getting started.md".to_owned()
            },
            RawChange::Modified {
                path: "main.rs".to_owned()
            },
            RawChange::Deleted {
                path: "old.rs".to_owned()
            },
        ]
    );
}

#[test]
fn given_a_file_that_became_a_link_when_compared_then_it_is_refused() {
    // given
    let from = [("main.rs", LONG, false)];
    let to = [("main.rs", "other.rs", true)];

    // when
    let result = changes(&from, &to);

    // then
    assert!(result.is_err());
}
