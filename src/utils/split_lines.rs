/// The lines of a text, without their ends, so `\r\n` and `\n` give the same.
pub(crate) fn split_lines(text: &str) -> Vec<String> {
    text.lines().map(str::to_owned).collect()
}
