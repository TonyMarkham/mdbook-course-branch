mod builder;

// -------------------------------------------------------------------------- //

use crate::{
    MdbookCourseBranchResult,
    constants::{BOOK_KEY, TITLE_KEY},
    course_settings::builder::Builder,
    names::Names,
};

use std::path::{Path, PathBuf};
use toml::Table;

/// What `settings.toml` says about a new book.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CourseSettings {
    book: PathBuf,
    course_title: String,
}

impl CourseSettings {
    pub(crate) fn builder() -> Builder {
        Builder::default()
    }

    pub(crate) fn read(settings: &Table) -> MdbookCourseBranchResult<Self> {
        let names = Names::new(settings);

        Self::builder()
            .book(names.text(BOOK_KEY)?)
            .course_title(names.text(TITLE_KEY)?)
            .build()
    }

    /// The folder that holds `book.toml`, from the project's root.
    pub(crate) fn book(&self) -> &Path {
        &self.book
    }

    pub(crate) fn course_title(&self) -> &str {
        &self.course_title
    }
}
