use crate::finished_state::FinishedState;

/// One file as it is at the end of a lecture. The path is from the project's
/// root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FinishedFile {
    pub(crate) path: String,
    pub(crate) state: FinishedState,
}
