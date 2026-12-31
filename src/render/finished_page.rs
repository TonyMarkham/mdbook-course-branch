use crate::{
    finished_file::FinishedFile,
    group::Group,
    render::{crate_html::crate_html, tag::tag},
    tree::{Entry, Tree},
    utils::{escape_html, fence, split_lines},
};

/// The page that ends a lecture: the project's files, with the whole text of
/// those that have it.
pub(crate) fn finished_page(title: &str, groups: &[Group<FinishedFile>]) -> String {
    let mut crates = String::new();
    let mut tree = Tree::default();
    let mut on_page = Vec::new();

    for (group, number) in groups.iter().zip(1..) {
        let mut files = String::new();
        for file in &group.files {
            // The blocks are grouped by crate. The tree shows the real folders.
            tree.add(&file.path, on_page.len());
            on_page.push(file);
            files.push_str(&file_html(group, file, on_page.len()));
        }

        crates.push_str(&crate_html(group, number, &files));
    }

    let entries = tree_html(&tree, &on_page);
    format!(
        "# {title}\n\n\
         <nav class=\"course-files\" aria-label=\"Project files\">\n\
         <div class=\"course-panel\">\n\
         <div class=\"course-head\"><span class=\"course-title\">Project files</span></div>\n\
         <div class=\"course-body\">\n<ul>\n\
         <li><div class=\"course-entry course-crate-name\"><span>Project root</span></div>\n\
         {entries}</li>\n</ul>\n</div>\n</div>\n</nav>\n\n{crates}"
    )
}

fn tree_html(tree: &Tree, files: &[&FinishedFile]) -> String {
    let entries: String = tree
        .entries()
        .map(|(name, entry)| {
            let name = escape_html(name);
            match entry {
                Entry::Folder(folder) => format!(
                    "<li><div class=\"course-entry\"><span>{name}</span></div>\n{}</li>\n",
                    tree_html(folder, files)
                ),
                Entry::File(index) => {
                    let state = &files[*index].state;
                    // A label on every unchanged file would hide the others.
                    let label = state
                        .name()
                        .filter(|_| state.text().is_some())
                        .map_or_else(String::new, tag);
                    format!(
                        "<li><a class=\"course-entry\" href=\"#file-{}\">\
                         <span>{name}</span>{label}</a></li>\n",
                        index + 1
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
        file.state.name().map_or_else(String::new, tag)
    )
}
