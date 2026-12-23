/// What happened to a file, as a label.
pub(crate) fn tag(name: &str) -> String {
    format!(
        "<span class=\"course-tag course-tag-{}\">{name}</span>",
        name.to_lowercase()
    )
}
