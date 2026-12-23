use serde::Deserialize;

/// One lecture in the course's layout.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ListedLecture {
    pub(crate) title: String,
    pub(crate) branch: String,
}
