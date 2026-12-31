use crate::{
    MdbookCourseBranchError, MdbookCourseBranchResult,
    constants::{BOOK_FILE, COURSE_FOLDER, PAGE_NOTE, SUMMARY_FILE},
    course::Course,
    course_summary::course_summary,
    git::Git,
    lecture::Lecture,
    render::{changes_html, finished_page},
    run::{read, source_folder, write_if_changed},
    settings::Settings,
    settings_table::settings_table,
};

use std::path::Path;

/// Writes the two pages of the lecture whose branch is checked out, and lists it
/// in the book's `SUMMARY.md` if it isn't there. No other lecture's pages or
/// lines are touched.
///
/// Everything else is in the course's settings: the file `settings` names, or
/// `.mdbook-course-branch/settings.toml` in the project that `folder` is in. The
/// lecture is read from its files as they are now, committed or not, and
/// compared with the last commit of the one before it, or of `base`.
///
/// Gives a few lines saying what was done.
///
/// # Errors
///
/// When the checked-out branch isn't a lecture's, the settings or the book can't
/// be read or written, or the lecture has something a page can't show. Nothing
/// is written until the pages are ready.
pub fn add_current(folder: &Path, settings: Option<&Path>) -> MdbookCourseBranchResult<String> {
    let git = Git::open(folder)?;
    let root = git.root()?;
    let course = Course::read(&settings_table(root, settings)?)?;
    let branch = git.current_branch()?;
    let (previous, listed) = course.find(&branch)?;

    let book = root.join(course.book());
    if !book.join(BOOK_FILE).exists() {
        return Err(MdbookCourseBranchError::book(format!(
            "there is no book in {}: the init command makes one",
            book.display()
        )));
    }
    let source = source_folder(&book)?;

    let mut left_out =
        Settings::leaving_out(course.exclude().to_vec(), course.generated().to_vec());
    left_out.exclude_folder(COURSE_FOLDER.to_owned());
    left_out.exclude_folder(git.folder_in_project(&book)?);

    let from = git.branch_files(previous)?;
    let to = git.files_now()?;
    let lecture = Lecture::read(&git, from, to, &left_out, listed.is_full())?;
    let changes = format!(
        "{PAGE_NOTE}\n# {}\n\n{}",
        listed.title(),
        changes_html(&lecture.changes)
    );
    let finished = format!(
        "{PAGE_NOTE}\n{}",
        finished_page(listed.finished_title(), &lecture.finished)
    );
    let summary_file = source.join(SUMMARY_FILE);
    let summary = course_summary(&read(&summary_file)?, course.lectures(), listed);

    let mut report = format!("{}: from {previous} to {branch}", listed.title());
    for (file, text) in [
        (source.join(listed.changes_path()), changes),
        (source.join(listed.finished_path()), finished),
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
