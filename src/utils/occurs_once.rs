/// Whether an editor's search for this code finds exactly one place. A search
/// also matches part of a line, so this compares text, not whole lines.
pub(crate) fn occurs_once(lines: &[String], find: &[String]) -> bool {
    let text = lines.join("\n");
    let find = find.join("\n");
    let Some(first) = text.find(&find) else {
        return false;
    };
    let next = first + find.chars().next().map_or(0, char::len_utf8);

    !text[next..].contains(&find)
}
