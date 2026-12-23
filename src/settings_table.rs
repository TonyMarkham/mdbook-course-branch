use crate::{
    MdbookCourseBranchError, MdbookCourseBranchResult,
    constants::{COURSE_FOLDER, COURSE_SETTINGS_FILE},
};

use std::{fs, io::ErrorKind, path::Path};
use toml::Table;

/// Reads a course's settings: `custom` if it is given, or else
/// `.mdbook-course-branch/settings.toml` in the project at `root`.
pub(crate) fn settings_table(
    root: &Path,
    custom: Option<&Path>,
) -> MdbookCourseBranchResult<Table> {
    let file = custom.map_or_else(
        || root.join(COURSE_FOLDER).join(COURSE_SETTINGS_FILE),
        Path::to_owned,
    );
    let text = fs::read_to_string(&file).map_err(|e| {
        MdbookCourseBranchError::book(if custom.is_none() && e.kind() == ErrorKind::NotFound {
            format!(
                "there is no {}: the stub command makes one to start from",
                file.display()
            )
        } else {
            format!("failed to read {}: {e}", file.display())
        })
    })?;

    text.parse().map_err(|e| {
        MdbookCourseBranchError::book(format!("failed to read {}: {e}", file.display()))
    })
}
