mod block;
mod crate_html;
mod finished_page;
mod steps;
mod tag;

// -------------------------------------------------------------------------- //

pub(crate) use crate::render::finished_page::finished_page;

// -------------------------------------------------------------------------- //

use crate::{
    change::Change,
    constants::{FIND_STYLE, KEEP_STYLE, PASTE_STYLE},
    edit::Edit,
    group::Group,
    kind::Kind,
    render::{block::Block, crate_html::crate_html, steps::Steps, tag::tag},
    utils::escape_html,
};

/// A lecture's edits, as HTML around Markdown code blocks.
pub(crate) fn changes_html(groups: &[Group<Change>]) -> String {
    let mut crates = String::new();
    let mut file_count = 0;
    let mut edit_count = 0;

    for (group, number) in groups.iter().zip(1..) {
        let mut files = String::new();
        for change in &group.files {
            let blocks = blocks(change);
            file_count += 1;
            files.push_str(&file_html(
                group,
                change,
                file_count,
                &blocks,
                edit_count + 1,
            ));
            edit_count += blocks.len();
        }
        crates.push_str(&crate_html(group, number, &files));
    }

    crates
}

fn file_html(
    group: &Group<Change>,
    change: &Change,
    number: usize,
    blocks: &[Block],
    first: usize,
) -> String {
    let path = match &change.kind {
        Kind::Renamed { from, .. } if group.holds(from) => {
            format!("{} → {}", group.short(from), group.short(&change.path))
        }
        Kind::Renamed { from, .. } => format!("{from} → {}", change.path),
        _ => group.short(&change.path).to_owned(),
    };
    let note = if change.kind.edits().len() > 1 {
        "<p class=\"course-note\">Do these in the order shown. They start at the bottom \
         of the file, so the line numbers stay right.</p>\n"
    } else {
        ""
    };
    let blocks: String = blocks
        .iter()
        .zip(first..)
        .map(|(block, number)| {
            format!(
                "<section class=\"course-step course-{}\" id=\"edit-{number}\">\n\
                 <header class=\"course-head\"><span class=\"course-title\">{}</span></header>\n\
                 <div class=\"course-body\">\n{}</div>\n</section>\n",
                block.style, block.title, block.body
            )
        })
        .collect();

    format!(
        "<section class=\"course-group course-one-file\" id=\"file-{number}\">\n\
         <header class=\"course-head\"><span class=\"course-title\"><span class=\"course-file\">{}</span></span>\
         {}</header>\n<div class=\"course-body\">\n{note}{blocks}</div>\n</section>\n",
        escape_html(&path),
        tag(change.kind.name())
    )
}

fn blocks(change: &Change) -> Vec<Block> {
    let path = &change.path;
    let first = match &change.kind {
        Kind::New { lines, new_folder } => Some(create(path, lines, new_folder.as_deref())),
        Kind::Renamed {
            from, new_folder, ..
        } => Some(rename(from, path, new_folder.as_deref())),
        Kind::Deleted => Some(Block {
            style: "delete-file",
            title: "Delete file",
            body: Steps::default()
                .tell(&format!("Delete the whole file {}", file(path)))
                .html,
        }),
        Kind::Changed { .. } => None,
    };

    first
        .into_iter()
        .chain(
            change
                .kind
                .edits()
                .iter()
                .map(|edit| edit_block(path, edit)),
        )
        .collect()
}

fn create(path: &str, lines: &[String], new_folder: Option<&str>) -> Block {
    let folder = in_new_folder(new_folder);
    let steps = Steps::default().tell(&format!("Create the file {}{folder}", file(path)));
    let steps = if lines.is_empty() {
        steps.tell("Leave it empty")
    } else {
        steps
            .tell("Paste all of this into it")
            .show(PASTE_STYLE, path, lines)
    };

    Block {
        style: "create",
        title: "Create file",
        body: steps.html,
    }
}

fn rename(from: &str, to: &str, new_folder: Option<&str>) -> Block {
    let folder = in_new_folder(new_folder);
    let (from_folder, from_name) = from.rsplit_once('/').unwrap_or(("", from));
    let (to_folder, to_name) = to.rsplit_once('/').unwrap_or(("", to));
    let title = match (from_folder == to_folder, from_name == to_name) {
        (false, true) => "Move file",
        (false, false) => "Move and rename file",
        (true, _) => "Rename file",
    };
    let action = if from_folder == to_folder {
        "Rename"
    } else {
        "Move"
    };

    Block {
        style: "rename",
        title,
        body: Steps::default()
            .tell(&format!("{action} {} to {}{folder}", file(from), file(to)))
            .html,
    }
}

fn edit_block(path: &str, edit: &Edit) -> Block {
    let line = edit.line();
    let steps = Steps::default();
    let (style, title, steps) = match edit {
        Edit::Insert {
            above, new, below, ..
        } => {
            let steps = if above.is_empty() && below.is_empty() {
                steps
                    .tell("Paste this into the empty file")
                    .show(PASTE_STYLE, path, new)
            } else if above.is_empty() {
                steps
                    .tell("Paste this at the very top of the file")
                    .show(PASTE_STYLE, path, new)
            } else {
                steps
                    .tell(&format!(
                        "Find {}, near line {line}. Leave {} as {}",
                        these_lines(above),
                        plural(above, "it", "them"),
                        plural(above, "it is", "they are")
                    ))
                    .show(KEEP_STYLE, path, above)
                    .tell("Paste this on the line below")
                    .show(PASTE_STYLE, path, new)
            };
            let steps = if below.is_empty() {
                steps.tell("This is now the end of the file")
            } else {
                steps
                    .tell(&format!(
                        "Check that {} {} next",
                        these_lines(below),
                        plural(below, "comes", "come")
                    ))
                    .show(KEEP_STYLE, path, below)
            };
            ("insert", "Insert code", steps)
        }
        Edit::Replace { find, new, .. } => (
            "replace",
            "Find and replace",
            steps
                .tell(&format!("Find this code, near line {line}"))
                .show(FIND_STYLE, path, find)
                .tell("Replace it with this")
                .show(PASTE_STYLE, path, new),
        ),
        Edit::Delete { find, .. } => (
            "delete",
            "Delete code",
            steps
                .tell(&format!("Find this code, near line {line}, and delete it"))
                .show(FIND_STYLE, path, find),
        ),
        Edit::ReplaceAll { new } => (
            "replace",
            "Replace everything",
            steps
                .tell("Replace everything in the file with this")
                .show(PASTE_STYLE, path, new),
        ),
    };

    Block {
        style,
        title,
        body: steps.html,
    }
}

fn in_new_folder(folder: Option<&str>) -> String {
    folder.map_or_else(String::new, |folder| {
        format!(". It goes in a new folder, {}", file(folder))
    })
}

fn file(path: &str) -> String {
    format!("<span class=\"course-file\">{}</span>", escape_html(path))
}

fn these_lines(lines: &[String]) -> &'static str {
    plural(lines, "this line", "these lines")
}

const fn plural(lines: &[String], one: &'static str, many: &'static str) -> &'static str {
    if lines.len() == 1 { one } else { many }
}
