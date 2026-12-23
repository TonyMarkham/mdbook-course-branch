use crate::{course_lecture::CourseLecture, course_summary::course_summary};

fn lecture(section: &str, title: &str) -> CourseLecture {
    CourseLecture::builder()
        .section_title(Some(section.to_owned()))
        .title(Some(title.to_owned()))
        .branch(Some(format!("{section}/{title}")))
        .changes_doc(Some("c.md".to_owned()))
        .finished_doc(Some("f.md".to_owned()))
        .finished_title(Some("Code".to_owned()))
        .build()
        .unwrap()
}

fn course() -> [CourseLecture; 4] {
    [
        lecture("S 1", "A"),
        lecture("S 1", "B"),
        lecture("S 1", "C"),
        lecture("S 2", "D"),
    ]
}

const WHOLE: &str = "\
# Summary

[Home](README.md)

- [S 1]()
  - [A](<S 1/A/c.md>)
    - [Code](<S 1/A/f.md>)
  - [B](<S 1/B/c.md>)
    - [Code](<S 1/B/f.md>)
  - [C](<S 1/C/c.md>)
    - [Code](<S 1/C/f.md>)
- [S 2]()
  - [D](<S 2/D/c.md>)
    - [Code](<S 2/D/f.md>)

[The end](end.md)
";

#[test]
fn given_any_order_when_lectures_are_listed_then_they_are_in_the_courses_order() {
    let course = course();
    for order in [[0, 1, 2, 3], [3, 2, 1, 0], [2, 0, 3, 1], [1, 3, 0, 2]] {
        // given
        let mut text = "# Summary\n\n[Home](README.md)\n".to_owned();

        // when
        for index in order {
            text = course_summary(&text, &course, &course[index]);
        }

        // then
        assert_eq!(
            text,
            WHOLE.replace("\n[The end](end.md)\n", ""),
            "{order:?}"
        );
    }
}

#[test]
fn given_a_listed_lecture_when_listed_again_then_nothing_changes() {
    // given
    let course = course();
    let by_hand = WHOLE.replace("[B](<S 1/B/c.md>)", "[My own name](S%201/B/c.md)");

    // when
    let text = course_summary(&by_hand, &course, &course[1]);

    // then
    assert_eq!(text, by_hand);
}

#[test]
fn given_the_authors_own_lines_when_a_lecture_is_listed_then_they_stay_as_they_are() {
    // given
    let course = course();
    let text = "# Mine\r\n\r\n- [Notes](notes.md)  \r\n- [S 1]()\r\n  - [Extra](extra.md)\r\n\r\n[The end](end.md)";

    // when
    let listed = course_summary(text, &course, &course[3]);

    // then
    let new = "- [S 2]()\r\n  - [D](<S 2/D/c.md>)\r\n    - [Code](<S 2/D/f.md>)\r\n";
    assert!(listed.contains(new), "{listed}");
    assert_eq!(listed.replace(new, ""), text);
}
