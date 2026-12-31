use crate::{MdbookCourseBranchResult, constants::STUB, course::Course};

/// A course of two sections, whose lectures use names from every level.
const COURSE: &str = "\
book = \"docs/{root}\"
root = \"course\"
base = \"{root}/00\"
exclude = [\"{root}.txt\"]

[[section]]
n = \"01\"
section_title = \"S{n} - Start\"
lecture = [
    { m = \"01\", lecture_title = \"L{m}\", branch = \"{root}/S{n}/L{m}\", changes_doc = \"c.md\", finished_doc = \"f.md\", finished_title = \"Code\" },
    { m = \"02\", lecture_title = \"L{m}\", branch = \"{root}/S{n}/L{m}\", changes_doc = \"c.md\", finished_doc = \"f.md\", finished_title = \"Code\" },
]

[[section]]
section_title = \"More\"
lecture = [{ lecture_title = \"Last\", branch = \"last\", changes_doc = \"c.md\", finished_doc = \"f.md\", finished_title = \"All\" }]
";

fn read(text: &str) -> MdbookCourseBranchResult<Course> {
    Course::read(&text.parse().unwrap())
}

#[test]
fn given_the_stub_when_read_then_every_name_is_filled_in() {
    // when
    let course = read(STUB).unwrap();

    // then
    let (previous, lecture) = course.find("course/S01/L01").unwrap();
    assert_eq!(previous, "course/00-blank");
    assert_eq!(lecture.title(), "S01 - L01 - Getting Started");
    assert_eq!(lecture.finished_title(), "Code");
    assert_eq!(
        lecture.changes_path(),
        "S01 - Getting Started/S01 - L01 - Getting Started/changes.md"
    );
    assert_eq!(
        lecture.finished_path(),
        "S01 - Getting Started/S01 - L01 - Getting Started/code.md"
    );
}

#[test]
fn given_a_course_when_a_branch_is_found_then_so_is_the_one_before() {
    // given
    let course = read(COURSE).unwrap();

    for (branch, before) in [
        ("course/S01/L01", "course/00"),
        ("course/S01/L02", "course/S01/L01"),
        ("last", "course/S01/L02"),
    ] {
        // when
        let (previous, lecture) = course.find(branch).unwrap();

        // then
        assert_eq!(lecture.branch(), branch);
        assert_eq!(previous, before);
    }
    assert!(course.find("course/00").is_err());
    assert_eq!(course.exclude(), ["course.txt"]);
}

#[test]
fn given_full_or_not_when_read_then_it_is_false_unless_it_says_true() {
    for (setting, expected) in [
        ("", false),
        ("full = false, ", false),
        ("full = true, ", true),
    ] {
        // given
        let text = COURSE.replace(
            "branch = \"last\", ",
            &format!("branch = \"last\", {setting}"),
        );

        // when
        let course = read(&text).unwrap();

        // then
        let (_, lecture) = course.find("last").unwrap();
        assert_eq!(lecture.is_full(), expected, "{setting}");
    }
}

#[test]
fn given_bad_settings_when_read_then_they_are_refused() {
    for (old, new, reason) in [
        ("{root}/00", "{rot}/00", "nothing is called {rot}"),
        (
            "root = \"course\"",
            "root = \"{root}\"",
            "leads back to itself",
        ),
        ("{root}/00", "{root/00", "with no }"),
        ("n = \"01\"", "n = 1", "n isn't text"),
        ("base = \"{root}/00\"\n", "", "need a base"),
        (
            "exclude = [\"{root}.txt\"]",
            "exclude = \"a\"",
            "exclude isn't a list",
        ),
        ("\"More\"", "\"Why?\"", "can't be the name"),
        ("\"Last\"", "\"a/b\"", "can't be the name"),
        ("branch = \"last\"", "branch = \"course/S01/L01\"", "twice"),
        ("L{m}\", branch", "Same\", branch", "two lectures called"),
        (
            "\"last\", changes_doc = \"c.md\"",
            "\"last\", changes_doc = \"F.md\"",
            "are both",
        ),
        (
            "branch = \"last\"",
            "branch = \"last\", full = \"true\"",
            "full isn't true or false",
        ),
        ("docs/{root}", "../docs", "isn't a folder inside"),
    ] {
        // given
        assert!(COURSE.contains(old), "{old}");
        let text = COURSE.replace(old, new);

        // when
        let error = read(&text).unwrap_err().to_string();

        // then
        assert!(error.contains(reason), "{error}");
    }
}
