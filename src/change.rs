use crate::kind::Kind;

/// One file a lecture changes. The path is from the project's root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Change {
    pub(crate) path: String,
    pub(crate) kind: Kind,
}
