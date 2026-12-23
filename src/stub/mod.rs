use crate::{
    MdbookCourseBranchError, MdbookCourseBranchResult,
    constants::{COURSE_FOLDER, COURSE_SETTINGS_FILE, STUB},
    git::Git,
};

use std::{
    fs::{self, File},
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

/// Writes a `settings.toml` to start a course from, in `.mdbook-course-branch/`
/// at the root of the repository that `folder` is in, and gives its path.
///
/// # Errors
///
/// When `folder` isn't in a repository, or the file can't be written. A
/// `settings.toml` that is already there is never replaced.
pub fn stub(folder: &Path) -> MdbookCourseBranchResult<PathBuf> {
    let settings_folder = Git::open(folder)?.root()?.join(COURSE_FOLDER);
    let file = settings_folder.join(COURSE_SETTINGS_FILE);

    fs::create_dir_all(&settings_folder)
        .and_then(|()| File::create_new(&file))
        .and_then(|mut new| new.write_all(STUB.as_bytes()))
        .map_err(|e| {
            MdbookCourseBranchError::book(if e.kind() == ErrorKind::AlreadyExists {
                format!("{} is already there, so it was left alone", file.display())
            } else {
                format!("failed to write {}: {e}", file.display())
            })
        })?;

    Ok(file)
}
