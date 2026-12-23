use crate::{group::Group, utils::escape_html};

/// A crate's block, around the blocks of its files.
pub(crate) fn crate_html<T>(group: &Group<T>, number: usize, files: &str) -> String {
    let (label, name) = group
        .crate_name
        .as_deref()
        .map_or(("", "Project root"), |name| ("Crate ", name));

    format!(
        "<section class=\"course-group course-crate\" id=\"crate-{number}\">\n\
         <header class=\"course-head\"><span class=\"course-title\">{label}{}</span>\
         <span class=\"course-path\">{}</span></header>\n\
         <div class=\"course-body\">\n{files}</div>\n</section>\n\n",
        escape_html(name),
        escape_html(&group.folder)
    )
}
