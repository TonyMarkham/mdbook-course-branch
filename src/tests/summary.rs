use crate::{listed_lecture::ListedLecture, section::Section, summary::summary};

const WHOLE: &str = "\
# Summary

[Introduction](README.md)

- [S01 Core]()
  - [L01 One](one.md)
    - [Finished code](one-finished-code.md)
  - [L02 Two](two.md)
    - [Finished code](two-finished-code.md)
- [S02 More]()
  - [L01 Three](three.md)
    - [Finished code](three-finished-code.md)

[The end](end.md)
";

fn section(title: &str, lectures: &[(&str, &str)]) -> Section {
    Section {
        title: title.to_owned(),
        lectures: lectures
            .iter()
            .map(|(title, branch)| ListedLecture {
                title: (*title).to_owned(),
                branch: (*branch).to_owned(),
            })
            .collect(),
    }
}

fn course() -> [Section; 2] {
    [
        section("Core", &[("One", "one"), ("Two", "two")]),
        section("More", &[("Three", "three")]),
    ]
}

#[test]
fn given_an_empty_book_when_summarised_then_only_lectures_with_pages_are_listed() {
    // given
    let text = "# Summary\n";

    // when
    let text = summary(text, &course(), |branch| branch == "two");

    // then
    assert_eq!(
        text,
        "# Summary\n\n- [S01 Core]()\n  - [L02 Two](two.md)\n    \
         - [Finished code](two-finished-code.md)\n"
    );
}

#[test]
fn given_a_changed_layout_when_summarised_then_the_authors_lines_are_kept() {
    // given
    let sections = [section("Renamed", &[("Three", "three"), ("One", "one")])];

    // when
    let changed = summary(WHOLE, &sections, |_| true);
    let back = summary(&changed, &course(), |_| true);

    // then
    assert!(changed.contains("[Introduction](README.md)\n\n- [S01 Renamed]()\n"));
    assert!(changed.contains("  - [L02 One](one.md)"));
    assert!(!changed.contains("two.md"));
    assert!(changed.ends_with("\n\n[The end](end.md)\n"));
    assert_eq!(back, WHOLE);
}
