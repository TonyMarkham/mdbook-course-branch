use crate::{
    MdbookCourseBranchError, MdbookCourseBranchResult,
    constants::BASE_KEY,
    course::Course,
    course_lecture::CourseLecture,
    utils::{book_folder, required},
};

use std::collections::BTreeSet;

#[must_use]
#[derive(Debug, Default)]
pub(crate) struct Builder {
    book: Option<String>,
    base: Option<String>,
    exclude: Vec<String>,
    generated: Vec<String>,
    lectures: Vec<CourseLecture>,
}

impl Builder {
    pub(crate) fn book(mut self, folder: Option<String>) -> Self {
        self.book = folder;
        self
    }

    pub(crate) fn base(mut self, branch: Option<String>) -> Self {
        self.base = branch;
        self
    }

    pub(crate) fn exclude(mut self, names: Vec<String>) -> Self {
        self.exclude = names;
        self
    }

    pub(crate) fn generated(mut self, names: Vec<String>) -> Self {
        self.generated = names;
        self
    }

    pub(crate) fn lectures(mut self, lectures: Vec<CourseLecture>) -> Self {
        self.lectures = lectures;
        self
    }

    pub(crate) fn build(self) -> MdbookCourseBranchResult<Course> {
        let book = book_folder(self.book)?;
        let base = required(BASE_KEY, self.base)?;
        let lectures = Self::get_valid_lectures(self.lectures)?;

        Ok(Course {
            book,
            base,
            exclude: self.exclude,
            generated: self.generated,
            lectures,
        })
    }

    /// Two lectures can't share a branch, or write to the same folder.
    fn get_valid_lectures(
        lectures: Vec<CourseLecture>,
    ) -> MdbookCourseBranchResult<Vec<CourseLecture>> {
        let mut branches = BTreeSet::new();
        let mut folders = BTreeSet::new();
        for lecture in &lectures {
            if !branches.insert(lecture.branch()) {
                return Err(MdbookCourseBranchError::book(format!(
                    "the settings have the branch {} twice",
                    lecture.branch()
                )));
            }
            // Windows and macOS take names that differ only in case as the same.
            let folder = format!("{}/{}", lecture.section_title(), lecture.title());
            if !folders.insert(folder.to_lowercase()) {
                return Err(MdbookCourseBranchError::book(format!(
                    "the settings have two lectures called {folder}"
                )));
            }
        }

        Ok(lectures)
    }
}
