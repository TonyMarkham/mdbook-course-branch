use crate::{MdbookCourseBranchError, MdbookCourseBranchResult};

/// A setting that has to be there, and not be blank.
pub(crate) fn required(key: &str, text: Option<String>) -> MdbookCourseBranchResult<String> {
    text.filter(|text| !text.trim().is_empty())
        .ok_or_else(|| MdbookCourseBranchError::book(format!("the settings need a {key}")))
}
