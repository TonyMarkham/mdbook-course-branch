mod builder;

// -------------------------------------------------------------------------- //

use crate::{
    MdbookCourseBranchError, MdbookCourseBranchResult,
    constants::{BOOK_KEY, COURSE_FOLDER, COURSE_SETTINGS_FILE, TITLE_KEY},
    course_settings::builder::Builder,
};

use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};
use toml::Table;

/// What `.mdbook-course-branch/settings.toml` says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CourseSettings {
    book: PathBuf,
    course_title: String,
}

impl CourseSettings {
    pub(crate) fn builder() -> Builder {
        Builder::default()
    }

    /// Reads the settings of the project at `root`.
    pub(crate) fn read(root: &Path) -> MdbookCourseBranchResult<Self> {
        let file = root.join(COURSE_FOLDER).join(COURSE_SETTINGS_FILE);
        let text = fs::read_to_string(&file).map_err(|e| {
            MdbookCourseBranchError::book(if e.kind() == ErrorKind::NotFound {
                format!(
                    "there is no {}: the stub command makes one to start from",
                    file.display()
                )
            } else {
                format!("failed to read {}: {e}", file.display())
            })
        })?;
        let settings: Table = text.parse().map_err(|e| {
            MdbookCourseBranchError::book(format!("failed to read {}: {e}", file.display()))
        })?;

        let mut builder = Self::builder();
        if let Some(book) = settings.get(BOOK_KEY).and_then(toml::Value::as_str) {
            builder = builder.book(book.to_owned());
        }
        if let Some(title) = settings.get(TITLE_KEY).and_then(toml::Value::as_str) {
            builder = builder.course_title(title.to_owned());
        }

        builder.build()
    }

    /// The folder that holds `book.toml`, from the project's root.
    pub(crate) fn book(&self) -> &Path {
        &self.book
    }

    pub(crate) fn course_title(&self) -> &str {
        &self.course_title
    }
}
