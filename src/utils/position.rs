/// The index of the first line of `find` in `lines`.
pub(crate) fn position(lines: &[String], find: &[String]) -> Option<usize> {
    if find.is_empty() {
        return lines.is_empty().then_some(0);
    }

    lines.windows(find.len()).position(|window| window == find)
}
