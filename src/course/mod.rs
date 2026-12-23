mod builder;

// -------------------------------------------------------------------------- //

use crate::{
    MdbookCourseBranchError, MdbookCourseBranchResult,
    constants::{BASE_KEY, BOOK_KEY, EXCLUDE_KEY, GENERATED_KEY, LECTURE_KEY, SECTION_KEY},
    course::builder::Builder,
    course_lecture::CourseLecture,
    names::Names,
};

use std::path::{Path, PathBuf};
use toml::Table;

/// The whole course in `settings.toml`, with its lectures in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Course {
    book: PathBuf,
    base: String,
    exclude: Vec<String>,
    generated: Vec<String>,
    lectures: Vec<CourseLecture>,
}

impl Course {
    pub(crate) fn builder() -> Builder {
        Builder::default()
    }

    pub(crate) fn read(settings: &Table) -> MdbookCourseBranchResult<Self> {
        let top = Names::new(settings);
        let mut lectures = Vec::new();
        for section in tables(settings, SECTION_KEY)? {
            let names = top.inside(section);
            for lecture in tables(section, LECTURE_KEY)? {
                lectures.push(CourseLecture::read(&names, &names.inside(lecture))?);
            }
        }

        Self::builder()
            .book(top.text(BOOK_KEY)?)
            .base(top.text(BASE_KEY)?)
            .exclude(top.list(EXCLUDE_KEY)?)
            .generated(top.list(GENERATED_KEY)?)
            .lectures(lectures)
            .build()
    }

    /// The folder that holds `book.toml`, from the project's root.
    pub(crate) fn book(&self) -> &Path {
        &self.book
    }

    pub(crate) fn exclude(&self) -> &[String] {
        &self.exclude
    }

    pub(crate) fn generated(&self) -> &[String] {
        &self.generated
    }

    pub(crate) fn lectures(&self) -> &[CourseLecture] {
        &self.lectures
    }

    /// The branch before this one, and the lecture made on it. Before the first
    /// lecture is `base`.
    pub(crate) fn find(&self, branch: &str) -> MdbookCourseBranchResult<(&str, &CourseLecture)> {
        let mut previous = self.base.as_str();
        for lecture in &self.lectures {
            if lecture.branch() == branch {
                return Ok((previous, lecture));
            }
            previous = lecture.branch();
        }

        Err(MdbookCourseBranchError::book(format!(
            "{branch} isn't the branch of a lecture in the settings, so nothing was written"
        )))
    }
}

/// A list of tables, such as the sections. One that isn't there is empty.
fn tables<'a>(table: &'a Table, key: &str) -> MdbookCourseBranchResult<Vec<&'a Table>> {
    let Some(value) = table.get(key) else {
        return Ok(Vec::new());
    };

    value
        .as_array()
        .and_then(|entries| entries.iter().map(toml::Value::as_table).collect())
        .ok_or_else(|| MdbookCourseBranchError::book(format!("{key} isn't a list of tables")))
}
