use crate::{
    MdbookCourseBranchError, MdbookCourseBranchResult,
    constants::{
        BRANCH_KEY, CHANGES_DOC_KEY, FINISHED_DOC_KEY, FINISHED_TITLE_KEY, LECTURE_TITLE_KEY,
        SECTION_TITLE_KEY,
    },
    course_lecture::CourseLecture,
    utils::{file_name, required},
};

#[must_use]
#[derive(Debug, Default)]
pub(crate) struct Builder {
    section_title: Option<String>,
    title: Option<String>,
    branch: Option<String>,
    changes_doc: Option<String>,
    full: Option<bool>,
    finished_doc: Option<String>,
    finished_title: Option<String>,
}

impl Builder {
    pub(crate) fn section_title(mut self, title: Option<String>) -> Self {
        self.section_title = title;
        self
    }

    pub(crate) fn title(mut self, title: Option<String>) -> Self {
        self.title = title;
        self
    }

    pub(crate) fn branch(mut self, branch: Option<String>) -> Self {
        self.branch = branch;
        self
    }

    pub(crate) fn changes_doc(mut self, name: Option<String>) -> Self {
        self.changes_doc = name;
        self
    }

    /// Without this, or with `None`, it is `false`.
    pub(crate) const fn full(mut self, full: Option<bool>) -> Self {
        self.full = full;
        self
    }

    pub(crate) fn finished_doc(mut self, name: Option<String>) -> Self {
        self.finished_doc = name;
        self
    }

    pub(crate) fn finished_title(mut self, title: Option<String>) -> Self {
        self.finished_title = title;
        self
    }

    pub(crate) fn build(self) -> MdbookCourseBranchResult<CourseLecture> {
        let section_title = file_name(SECTION_TITLE_KEY, self.section_title)?;
        let title = file_name(LECTURE_TITLE_KEY, self.title)?;
        let branch = required(BRANCH_KEY, self.branch)?;
        let changes_doc = file_name(CHANGES_DOC_KEY, self.changes_doc)?;
        let finished_doc = Self::get_valid_finished_doc(self.finished_doc, &changes_doc)?;
        let finished_title = required(FINISHED_TITLE_KEY, self.finished_title)?;

        Ok(CourseLecture {
            section_title,
            title,
            branch,
            changes_doc,
            full: self.full.unwrap_or_default(),
            finished_doc,
            finished_title,
        })
    }

    /// The two pages are in one folder, so they can't share a name.
    fn get_valid_finished_doc(
        name: Option<String>,
        changes_doc: &str,
    ) -> MdbookCourseBranchResult<String> {
        let name = file_name(FINISHED_DOC_KEY, name)?;
        if name.to_lowercase() == changes_doc.to_lowercase() {
            return Err(MdbookCourseBranchError::book(format!(
                "{CHANGES_DOC_KEY} and {FINISHED_DOC_KEY} are both \"{name}\""
            )));
        }

        Ok(name)
    }
}
