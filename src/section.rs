use crate::listed_lecture::ListedLecture;

use serde::Deserialize;

/// One section in the course's layout, with its lectures in order.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Section {
    pub(crate) title: String,
    #[serde(default, rename = "lecture")]
    pub(crate) lectures: Vec<ListedLecture>,
}
