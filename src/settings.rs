use crate::{
    MdbookCourseBranchError, MdbookCourseBranchResult,
    constants::{ROOT_PREFIX, SETTINGS_FILE},
    listed_lecture::ListedLecture,
    section::Section,
};

use serde::Deserialize;
use std::collections::BTreeSet;

/// The course's layout, and the files a student doesn't type, from
/// `course-branch.toml`. A file is named by its path, by a folder ending in `/`,
/// or by a name with no `/`, which means that file in any folder. After `./`, it
/// is only the one at the project's root.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub(crate) struct Settings {
    exclude: Vec<String>,
    generated: Vec<String>,
    #[serde(rename = "section")]
    sections: Vec<Section>,
}

impl Settings {
    pub(crate) fn parse(text: &str) -> MdbookCourseBranchResult<Self> {
        let settings: Self = toml::from_str(text).map_err(|e| {
            MdbookCourseBranchError::book(format!("failed to read {SETTINGS_FILE}: {e}"))
        })?;

        let mut branches = BTreeSet::new();
        for lecture in settings.lectures() {
            if !branches.insert(&lecture.branch) {
                return Err(MdbookCourseBranchError::book(format!(
                    "{SETTINGS_FILE} has {} twice",
                    lecture.branch
                )));
            }
        }

        Ok(settings)
    }

    /// Settings with no layout, which only leave files out.
    pub(crate) const fn leaving_out(exclude: Vec<String>, generated: Vec<String>) -> Self {
        Self {
            exclude,
            generated,
            sections: Vec::new(),
        }
    }

    pub(crate) fn sections(&self) -> &[Section] {
        &self.sections
    }

    /// The lecture made on this branch, and the one before it. The course's
    /// first lecture has none before it.
    pub(crate) fn find(
        &self,
        branch: &str,
    ) -> MdbookCourseBranchResult<(Option<&ListedLecture>, &ListedLecture)> {
        let mut previous = None;
        for lecture in self.lectures() {
            if lecture.branch == branch {
                return Ok((previous, lecture));
            }
            previous = Some(lecture);
        }

        Err(MdbookCourseBranchError::book(format!(
            "{branch} isn't in the layout in {SETTINGS_FILE}"
        )))
    }

    /// Leaves out one more folder, whose name ends in `/`.
    pub(crate) fn exclude_folder(&mut self, folder: String) {
        self.exclude.push(folder);
    }

    /// Whether the student never sees this file.
    pub(crate) fn is_excluded(&self, path: &str) -> bool {
        names(&self.exclude, path)
    }

    /// Whether a tool writes this file, so that the student never types it.
    pub(crate) fn is_generated(&self, path: &str) -> bool {
        names(&self.generated, path)
    }

    fn lectures(&self) -> impl Iterator<Item = &ListedLecture> {
        self.sections.iter().flat_map(|section| &section.lectures)
    }
}

fn names(entries: &[String], path: &str) -> bool {
    let name = path.rsplit('/').next();
    entries.iter().any(|entry| {
        let (entry, in_any_folder) = entry
            .strip_prefix(ROOT_PREFIX)
            .map_or((entry.as_str(), true), |rest| (rest, false));
        entry == path
            || (in_any_folder && Some(entry) == name)
            || (entry.ends_with('/') && path.starts_with(entry))
    })
}
