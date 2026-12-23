use crate::{
    MdbookCourseBranchError, MdbookCourseBranchResult,
    constants::{BOOK_KEY, COURSE_SETTINGS_FILE, TITLE_KEY},
    course_settings::CourseSettings,
};

use std::path::{Component, PathBuf};

#[must_use]
#[derive(Debug, Default)]
pub(crate) struct Builder {
    book: Option<String>,
    course_title: Option<String>,
}

impl Builder {
    pub(crate) fn book(mut self, folder: String) -> Self {
        self.book = Some(folder);
        self
    }

    pub(crate) fn course_title(mut self, title: String) -> Self {
        self.course_title = Some(title);
        self
    }

    pub(crate) fn build(self) -> MdbookCourseBranchResult<CourseSettings> {
        let book = Self::get_valid_book(self.book)?;
        let course_title = Self::get_valid_course_title(self.course_title)?;

        Ok(CourseSettings { book, course_title })
    }

    /// `docs/book` is accepted. `../book`, `/book`, `.` and `docs/{root}` are
    /// refused.
    fn get_valid_book(book: Option<String>) -> MdbookCourseBranchResult<PathBuf> {
        let book = book.ok_or_else(|| {
            MdbookCourseBranchError::book(format!(
                "{COURSE_SETTINGS_FILE} needs a {BOOK_KEY}, which is the folder of the mdBook"
            ))
        })?;
        if book.contains(['{', '}']) {
            return Err(MdbookCourseBranchError::book(format!(
                "{BOOK_KEY} in {COURSE_SETTINGS_FILE} is {book}, but it can't use names in braces"
            )));
        }

        let folder = PathBuf::from(&book);
        let is_inside = folder
            .components()
            .all(|part| matches!(part, Component::Normal(_)));
        if book.is_empty() || !is_inside {
            return Err(MdbookCourseBranchError::book(format!(
                "{BOOK_KEY} in {COURSE_SETTINGS_FILE} is \"{book}\", which isn't a folder inside \
                 the project"
            )));
        }

        Ok(folder)
    }

    /// One line that isn't blank, as it is a heading and a link in the book.
    fn get_valid_course_title(title: Option<String>) -> MdbookCourseBranchResult<String> {
        title
            .filter(|title| !title.trim().is_empty() && !title.contains(['\n', '\r']))
            .ok_or_else(|| {
                MdbookCourseBranchError::book(format!(
                    "{COURSE_SETTINGS_FILE} needs a {TITLE_KEY}, which is one line of text"
                ))
            })
    }
}
