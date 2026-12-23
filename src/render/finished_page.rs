use crate::{
    constants::FINISHED_NAME,
    finished_file::FinishedFile,
    group::Group,
    render::{crate_html::crate_html, tag::tag},
    tree::{Entry, Tree},
    utils::{escape_html, fence, split_lines},
};

/// The page that ends a lecture: every file in the project, with the whole text
/// of those the lecture changed.
pub(crate) fn finished_page(groups: &[Group<FinishedFile>]) -> String {
    let mut crates = String::new();
    let mut entries = String::new();
    let mut count = 0;

    for (group, number) in groups.iter().zip(1..) {
        let first = count + 1;
        let mut files = String::new();
        let mut tree = Tree::default();
        for (index, file) in group.files.iter().enumerate() {
            count += 1;
            files.push_str(&file_html(group, file, count));
            tree.add(group.short(&file.path), index);
        }

        crates.push_str(&crate_html(group, number, &files));
        entries.push_str(&format!(
            "<li><div class=\"course-entry course-crate-name\"><span>{}</span></div>\n{}</li>\n",
            escape_html(group.crate_name.as_deref().unwrap_or("Project root")),
            tree_html(&tree, group, first)
        ));
    }

    format!(
        "# {FINISHED_NAME}\n\n\
         <nav class=\"course-files\" aria-label=\"Project files\">\n\
         <div class=\"course-panel\">\n\
         <div class=\"course-head\"><span class=\"course-title\">Project files</span></div>\n\
         <div class=\"course-body\">\n<ul>\n{entries}</ul>\n</div>\n</div>\n</nav>\n\n{crates}"
    )
}

fn tree_html(tree: &Tree, group: &Group<FinishedFile>, first: usize) -> String {
    let entries: String = tree
        .entries()
        .map(|(name, entry)| {
            let name = escape_html(name);
            match entry {
                Entry::Folder(folder) => format!(
                    "<li><div class=\"course-entry\"><span>{name}</span></div>\n{}</li>\n",
                    tree_html(folder, group, first)
                ),
                Entry::File(index) => {
                    let state = &group.files[*index].state;
                    // A label on every unchanged file would hide the others.
                    let label = if state.text().is_some() {
                        tag(state.name())
                    } else {
                        String::new()
                    };
                    format!(
                        "<li><a class=\"course-entry\" href=\"#file-{}\">\
                         <span>{name}</span>{label}</a></li>\n",
                        first + index
                    )
                }
            }
        })
        .collect();

    format!("<ul>\n{entries}</ul>\n")
}

/// The copy button uses `data-code`, which is the file exactly, because the
/// page's scripts change the code that is shown.
fn file_html(group: &Group<FinishedFile>, file: &FinishedFile, number: usize) -> String {
    let (style, body) = match file.state.text() {
        None => (" course-slim", String::new()),
        Some("") => (
            "",
            "<div class=\"course-body\">\n<p class=\"course-note\">This file is empty.</p>\n</div>\n"
                .to_owned(),
        ),
        Some(text) => (
            "",
            format!(
                "<div class=\"course-body\">\n<div class=\"course-code course-whole\" \
                 data-code=\"{}\">\n\n{}\n\n</div>\n</div>\n",
                escape_html(text),
                fence(&file.path, &split_lines(text))
            ),
        ),
    };

    format!(
        "<section class=\"course-group course-one-file{style}\" id=\"file-{number}\">\n\
         <header class=\"course-head\"><span class=\"course-title\">\
         <span class=\"course-file\">{}</span></span>{}</header>\n{body}</section>\n",
        escape_html(group.short(&file.path)),
        tag(file.state.name())
    )
}
