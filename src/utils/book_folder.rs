use crate::{
    MdbookCourseBranchError, MdbookCourseBranchResult, constants::BOOK_KEY, utils::required,
};

use std::path::{Component, PathBuf};

/// The book's folder, from the project's root. `docs/book` is accepted.
/// `../book`, `/book` and `.` are refused.
pub(crate) fn book_folder(book: Option<String>) -> MdbookCourseBranchResult<PathBuf> {
    let book = required(BOOK_KEY, book)?;
    let folder = PathBuf::from(&book);
    let is_inside = folder
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    if !is_inside {
        return Err(MdbookCourseBranchError::book(format!(
            "{BOOK_KEY} is \"{book}\", which isn't a folder inside the project"
        )));
    }

    Ok(folder)
}
