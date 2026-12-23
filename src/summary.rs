use crate::{
    constants::{FINISHED_NAME, FINISHED_SUFFIX, PAGE_SUFFIX, SECTION_START},
    section::Section,
    utils::split_lines,
};

/// Puts the course in a book's `SUMMARY.md`, in place of the course that was
/// there. The author's own lines, above and below it, are kept.
///
/// `has_page` says whether the lecture on a branch has its pages yet. The others
/// are left out.
pub(crate) fn summary(text: &str, sections: &[Section], has_page: impl Fn(&str) -> bool) -> String {
    let mut lines = split_lines(text);
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }

    let start = lines
        .iter()
        .position(|line| is_section(line))
        .unwrap_or(lines.len());
    let end = lines[start..]
        .iter()
        .position(|line| !is_section(line) && !line.starts_with(' '))
        .map_or(lines.len(), |length| start + length);

    let mut course = course_lines(sections, has_page);
    // Under the page's own heading, a list needs a blank line first.
    if start > 0 && lines[start - 1].starts_with('#') {
        course.insert(0, String::new());
    }
    lines.splice(start..end, course);

    format!("{}\n", lines.join("\n"))
}

fn course_lines(sections: &[Section], has_page: impl Fn(&str) -> bool) -> Vec<String> {
    let mut lines = Vec::new();
    for (section, number) in sections.iter().zip(1..) {
        let lectures: Vec<_> = section
            .lectures
            .iter()
            .zip(1..)
            .filter(|(lecture, _)| has_page(&lecture.branch))
            .collect();
        if lectures.is_empty() {
            continue;
        }

        lines.push(format!("{SECTION_START}{number:02} {}]()", section.title));
        for (lecture, number) in lectures {
            let branch = &lecture.branch;
            lines.push(format!(
                "  - [L{number:02} {}]({branch}{PAGE_SUFFIX})",
                lecture.title
            ));
            lines.push(format!(
                "    - [{FINISHED_NAME}]({branch}{FINISHED_SUFFIX})"
            ));
        }
    }

    lines
}

/// A line this program wrote for a section, such as `- [S01 Basics]()`.
fn is_section(line: &str) -> bool {
    line.strip_prefix(SECTION_START)
        .is_some_and(|rest| rest.starts_with(|first: char| first.is_ascii_digit()))
        && line.ends_with("]()")
}
