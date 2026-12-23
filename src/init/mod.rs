use crate::{
    MdbookCourseBranchError, MdbookCourseBranchResult,
    constants::{
        BOOK_FILE, NEW_BOOK_CONFIG, NEW_BOOK_FILES, NEW_BOOK_SUMMARY, STARTER_PAGE,
        TITLE_PLACEHOLDER,
    },
    course_settings::CourseSettings,
    git::Git,
    settings_table::settings_table,
};

use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};

/// Makes the mdBook that the course's settings name: the file `settings` names,
/// or `.mdbook-course-branch/settings.toml`. The book is made with a
/// `README.md` for the author to write, and gives its folder. `folder` is
/// anywhere in the project.
///
/// The settings' sections are ignored on purpose: a lecture is listed only once
/// it has been added from its branch.
///
/// # Errors
///
/// When there are no settings, or a file can't be written. If any file of the
/// new book is already there, nothing is written.
pub fn init(folder: &Path, settings: Option<&Path>) -> MdbookCourseBranchResult<PathBuf> {
    let git = Git::open(folder)?;
    let root = git.root()?;
    let settings = CourseSettings::read(&settings_table(root, settings)?)?;
    let book = root.join(settings.book());

    let title = settings.course_title();
    let config =
        NEW_BOOK_CONFIG.replacen(TITLE_PLACEHOLDER, &toml::Value::from(title).to_string(), 1);
    let summary = format!("# Summary\n\n[{title}](README.md)\n");
    let starter_page = format!("# {title}\n");
    let files: Vec<(PathBuf, &str)> = [
        (BOOK_FILE, config.as_str()),
        (NEW_BOOK_SUMMARY, summary.as_str()),
        (STARTER_PAGE, starter_page.as_str()),
    ]
    .into_iter()
    .chain(NEW_BOOK_FILES)
    .map(|(name, text)| (book.join(name), text))
    .collect();

    // A link that leads nowhere is still something to leave alone.
    if let Some((file, _)) = files
        .iter()
        .find(|(file, _)| fs::symlink_metadata(file).is_ok())
    {
        return Err(MdbookCourseBranchError::book(format!(
            "{} is already there, so nothing was written",
            file.display()
        )));
    }
    for (file, text) in files {
        write_new(&file, text)?;
    }

    Ok(book)
}

fn write_new(file: &Path, text: &str) -> MdbookCourseBranchResult<()> {
    file.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| File::create_new(file))
        .and_then(|mut new| new.write_all(text.as_bytes()))
        .map_err(|e| {
            MdbookCourseBranchError::book(format!("failed to write {}: {e}", file.display()))
        })
}
