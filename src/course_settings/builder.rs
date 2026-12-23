use crate::{
    MdbookCourseBranchError, MdbookCourseBranchResult,
    constants::{COURSE_SETTINGS_FILE, TITLE_KEY},
    course_settings::CourseSettings,
    utils::book_folder,
};

#[must_use]
#[derive(Debug, Default)]
pub(crate) struct Builder {
    book: Option<String>,
    course_title: Option<String>,
}

impl Builder {
    pub(crate) fn book(mut self, folder: Option<String>) -> Self {
        self.book = folder;
        self
    }

    pub(crate) fn course_title(mut self, title: Option<String>) -> Self {
        self.course_title = title;
        self
    }

    pub(crate) fn build(self) -> MdbookCourseBranchResult<CourseSettings> {
        let book = book_folder(self.book)?;
        let course_title = Self::get_valid_course_title(self.course_title)?;

        Ok(CourseSettings { book, course_title })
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
