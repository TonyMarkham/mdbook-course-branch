use crate::course_lecture::CourseLecture;

/// Lists a lecture in a book's `SUMMARY.md`, in its place in the course. Every
/// line that is there stays as it is, and a lecture that is already listed
/// changes nothing.
pub(crate) fn course_summary(
    text: &str,
    lectures: &[CourseLecture],
    lecture: &CourseLecture,
) -> String {
    let lines: Vec<&str> = text.lines().collect();
    if entry(&lines, lecture).is_some() {
        return text.to_owned();
    }

    let end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let (at, new) = section(&lines, lecture.section_title()).map_or_else(
        || new_section(&lines, lectures, lecture),
        |section| in_section(&lines, section, lectures, lecture),
    );

    let mut kept: Vec<&str> = text.split_inclusive('\n').collect();
    let below = kept.split_off(at);
    let mut summary = kept.concat();
    if !summary.is_empty() && !summary.ends_with('\n') {
        summary.push_str(end);
    }
    for line in new {
        summary.push_str(&line);
        summary.push_str(end);
    }
    summary.push_str(&below.concat());

    summary
}

/// Where a new lecture goes in a section that is listed, and its lines.
fn in_section(
    lines: &[&str],
    section: usize,
    lectures: &[CourseLecture],
    lecture: &CourseLecture,
) -> (usize, Vec<String>) {
    let (before, after) = around(lectures, lecture);
    let block = section..block_end(lines, section);
    let find = |other: &CourseLecture| {
        entry(lines, other)
            .filter(|at| other.section_title() == lecture.section_title() && block.contains(at))
    };
    let at = before
        .iter()
        .rev()
        .find_map(find)
        .map(|at| block_end(lines, at))
        .or_else(|| after.iter().find_map(find))
        .unwrap_or(block.end);

    (at, lecture_lines(lecture, indent(lines[section])))
}

/// Where a section that isn't listed goes, and its lines.
fn new_section(
    lines: &[&str],
    lectures: &[CourseLecture],
    lecture: &CourseLecture,
) -> (usize, Vec<String>) {
    let (before, after) = around(lectures, lecture);
    let find = |other: &CourseLecture| section(lines, other.section_title());
    let at = before
        .iter()
        .rev()
        .find_map(find)
        .map(|at| block_end(lines, at))
        .or_else(|| after.iter().find_map(find))
        .or_else(|| {
            let last = lines
                .iter()
                .rposition(|line| is_entry(line) && indent(line) == 0)?;
            Some(block_end(lines, last))
        })
        .unwrap_or_else(|| {
            lines
                .iter()
                .rposition(|line| !line.trim().is_empty())
                .map_or(0, |last| last + 1)
        });

    let mut new = vec![format!("{}()", link_text(lecture.section_title()))];
    new.extend(lecture_lines(lecture, 0));
    // A list needs a blank line between it and a line of another kind.
    let is_other = |line: &&&str| !line.trim().is_empty() && !is_entry(line) && indent(line) == 0;
    if at
        .checked_sub(1)
        .and_then(|above| lines.get(above))
        .filter(is_other)
        .is_some()
    {
        new.insert(0, String::new());
    }
    if lines.get(at).filter(is_other).is_some() {
        new.push(String::new());
    }

    (at, new)
}

/// The lectures before and after this one in the course.
fn around<'a>(
    lectures: &'a [CourseLecture],
    lecture: &CourseLecture,
) -> (&'a [CourseLecture], &'a [CourseLecture]) {
    lectures
        .iter()
        .position(|other| other == lecture)
        .map_or((lectures, &[]), |at| (&lectures[..at], &lectures[at + 1..]))
}

fn lecture_lines(lecture: &CourseLecture, section_indent: usize) -> Vec<String> {
    let indent = " ".repeat(section_indent);

    vec![
        format!(
            "{indent}  {}(<{}>)",
            link_text(lecture.title()),
            lecture.changes_path()
        ),
        format!(
            "{indent}    {}(<{}>)",
            link_text(lecture.finished_title()),
            lecture.finished_path()
        ),
    ]
}

fn link_text(title: &str) -> String {
    format!("- [{}]", title.replace('[', "\\[").replace(']', "\\]"))
}

/// The line that links to a lecture's page of changes, however it is written.
fn entry(lines: &[&str], lecture: &CourseLecture) -> Option<usize> {
    let wanted = format!("]({})", lecture.changes_path());
    lines.iter().position(|line| {
        line.replace("%20", " ")
            .replace(['<', '>'], "")
            .contains(&wanted)
    })
}

fn section(lines: &[&str], title: &str) -> Option<usize> {
    let wanted = format!("{}(", link_text(title));
    lines
        .iter()
        .position(|line| line.trim_start().starts_with(&wanted))
}

/// The line after an entry and everything under it.
fn block_end(lines: &[&str], start: usize) -> usize {
    let mut end = start + 1;
    for (at, line) in lines.iter().enumerate().skip(start + 1) {
        if line.trim().is_empty() {
            continue;
        }
        if indent(line) <= indent(lines[start]) {
            break;
        }
        end = at + 1;
    }

    end
}

fn is_entry(line: &str) -> bool {
    line.trim_start().starts_with(['-', '*', '+']) && line.contains('[')
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}
