mod builder;

// -------------------------------------------------------------------------- //

use crate::{
    MdbookCourseBranchResult,
    constants::{
        BRANCH_KEY, CHANGES_DOC_KEY, FINISHED_DOC_KEY, FINISHED_TITLE_KEY, FULL_KEY,
        LECTURE_TITLE_KEY, SECTION_TITLE_KEY,
    },
    course_lecture::builder::Builder,
    names::Names,
};

/// One lecture in `settings.toml`, with every name filled in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CourseLecture {
    section_title: String,
    title: String,
    branch: String,
    changes_doc: String,
    full: bool,
    finished_doc: String,
    finished_title: String,
}

impl CourseLecture {
    pub(crate) fn builder() -> Builder {
        Builder::default()
    }

    pub(crate) fn read(section: &Names<'_>, lecture: &Names<'_>) -> MdbookCourseBranchResult<Self> {
        Self::builder()
            .section_title(section.text(SECTION_TITLE_KEY)?)
            .title(lecture.text(LECTURE_TITLE_KEY)?)
            .branch(lecture.text(BRANCH_KEY)?)
            .changes_doc(lecture.text(CHANGES_DOC_KEY)?)
            .full(lecture.flag(FULL_KEY)?)
            .finished_doc(lecture.text(FINISHED_DOC_KEY)?)
            .finished_title(lecture.text(FINISHED_TITLE_KEY)?)
            .build()
    }

    pub(crate) fn section_title(&self) -> &str {
        &self.section_title
    }

    pub(crate) fn title(&self) -> &str {
        &self.title
    }

    pub(crate) fn branch(&self) -> &str {
        &self.branch
    }

    /// Whether the page of finished code has the whole source, not only the code
    /// of the files the lecture changed.
    pub(crate) const fn is_full(&self) -> bool {
        self.full
    }

    pub(crate) fn finished_title(&self) -> &str {
        &self.finished_title
    }

    /// The page of changes, from the book's source folder.
    pub(crate) fn changes_path(&self) -> String {
        format!("{}/{}/{}", self.section_title, self.title, self.changes_doc)
    }

    /// The page of finished code, from the book's source folder.
    pub(crate) fn finished_path(&self) -> String {
        format!(
            "{}/{}/{}",
            self.section_title, self.title, self.finished_doc
        )
    }
}
