use crate::{
    MdbookCourseBranchError, MdbookCourseBranchResult,
    constants::{
        BOOK_FILE, COURSE_FOLDER, DEFAULT_SOURCE_FOLDER, FINISHED_NAME, FINISHED_SUFFIX, PAGE_NOTE,
        PAGE_SUFFIX, SETTINGS_FILE, SUMMARY_FILE,
    },
    git::Git,
    lecture::Lecture,
    render::{changes_html, finished_page},
    settings::Settings,
    summary::summary,
};

use std::{
    fs,
    path::{Path, PathBuf},
};
use toml::Table;

/// Writes one lecture's two pages in a book, and lists them in its `SUMMARY.md`.
/// With no `branch`, it is the lecture of the branch that is checked out. Files
/// that are already right are left alone, and so are all other lectures' pages.
///
/// The lecture is compared with the last commit of the one before it in the
/// book's layout. The checked-out branch is read from its files as they are now,
/// committed or not. Any other is read from its last commit.
///
/// Gives a few lines saying what was done.
///
/// # Errors
///
/// When the branch isn't in the layout, the book can't be read or written, or
/// the lecture has something a page can't show. Nothing is written until the
/// pages are ready.
pub fn add(book: &Path, branch: Option<&str>) -> MdbookCourseBranchResult<String> {
    let source = source_folder(book)?;
    let mut settings = Settings::parse(&read(&book.join(SETTINGS_FILE))?)?;
    let git = Git::open(book)?;
    // The course's own settings aren't part of its code.
    settings.exclude_folder(COURSE_FOLDER.to_owned());
    // The book is about the project, not part of what a student types.
    let book_folder = git.folder_in_project(book)?;
    if !book_folder.is_empty() {
        settings.exclude_folder(book_folder);
    }

    let (branch, is_checked_out) = match branch {
        Some(branch) => (branch.to_owned(), git.is_checked_out(branch)?),
        None => (git.current_branch()?, true),
    };
    let (previous, listed) = settings.find(&branch)?;
    let from = match previous {
        Some(previous) => git.branch_files(&previous.branch)?,
        None => git.no_files()?,
    };
    let (to, read_from) = if is_checked_out {
        (git.files_now()?, "its files as they are now")
    } else {
        (git.branch_files(&branch)?, "its last commit")
    };

    let lecture = Lecture::read(&git, from, to, &settings, false)?;
    let changes = format!(
        "{PAGE_NOTE}\n# {}\n\n{}",
        listed.title,
        changes_html(&lecture.changes)
    );
    let finished = format!(
        "{PAGE_NOTE}\n{}",
        finished_page(FINISHED_NAME, &lecture.finished)
    );

    let page = |branch: &str| source.join(format!("{branch}{PAGE_SUFFIX}"));
    let summary_file = source.join(SUMMARY_FILE);
    let summary = summary(&read(&summary_file)?, settings.sections(), |other| {
        other == branch || page(other).exists()
    });

    let mut report = format!(
        "{}: from {} to {branch}, read from {read_from}",
        listed.title,
        previous.map_or("an empty project", |previous| &previous.branch)
    );
    for (file, text) in [
        (page(&branch), changes),
        (source.join(format!("{branch}{FINISHED_SUFFIX}")), finished),
        (summary_file, summary),
    ] {
        let done = if write_if_changed(&file, &text)? {
            "wrote"
        } else {
            "no change"
        };
        report.push_str(&format!("\n  {done}: {}", file.display()));
    }

    Ok(report)
}

/// Where the book keeps its pages, which `book.toml` can change.
pub(crate) fn source_folder(book: &Path) -> MdbookCourseBranchResult<PathBuf> {
    let file = book.join(BOOK_FILE);
    let settings: Table = read(&file)?.parse().map_err(|e| {
        MdbookCourseBranchError::book(format!("failed to read {}: {e}", file.display()))
    })?;
    let folder = settings
        .get("book")
        .and_then(|book| book.get("src"))
        .and_then(toml::Value::as_str)
        .unwrap_or(DEFAULT_SOURCE_FOLDER);

    Ok(book.join(folder))
}

pub(crate) fn read(file: &Path) -> MdbookCourseBranchResult<String> {
    fs::read_to_string(file).map_err(|e| {
        MdbookCourseBranchError::book(format!("failed to read {}: {e}", file.display()))
    })
}

/// Leaves a file that already has this text alone, so that mdBook doesn't build
/// the book again for nothing.
pub(crate) fn write_if_changed(file: &Path, text: &str) -> MdbookCourseBranchResult<bool> {
    let is_same = fs::read(file).is_ok_and(|old| old == text.as_bytes());
    if !is_same {
        write(file, text)?;
    }

    Ok(!is_same)
}

fn write(file: &Path, text: &str) -> MdbookCourseBranchResult<()> {
    file.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(file, text))
        .map_err(|e| {
            MdbookCourseBranchError::book(format!("failed to write {}: {e}", file.display()))
        })
}
