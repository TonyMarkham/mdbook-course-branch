use crate::{
    MdbookCourseBranchError, MdbookCourseBranchResult, constants::NOT_IN_FILE_NAMES,
    utils::required,
};

/// The name of one file or folder in the book, used as it is written.
/// `S01 - Start` is accepted. `Why?`, `a/b` and `Etc.` are refused, the last
/// because Windows drops the dot.
pub(crate) fn file_name(key: &str, name: Option<String>) -> MdbookCourseBranchResult<String> {
    let name = required(key, name)?;
    let is_refused =
        |character: char| character.is_control() || NOT_IN_FILE_NAMES.contains(character);
    if name.contains(is_refused) || name.trim() != name || name.ends_with('.') {
        return Err(MdbookCourseBranchError::book(format!(
            "{key} is \"{name}\", which can't be the name of a file or folder in the book"
        )));
    }

    Ok(name)
}
