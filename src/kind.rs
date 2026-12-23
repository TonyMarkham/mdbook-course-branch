use crate::edit::Edit;

/// What happened to a file, with what the student does about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Kind {
    /// `new_folder` is set when the lecture before had no such folder.
    New {
        lines: Vec<String>,
        new_folder: Option<String>,
    },
    Changed {
        edits: Vec<Edit>,
    },
    Renamed {
        from: String,
        new_folder: Option<String>,
        edits: Vec<Edit>,
    },
    Deleted,
}

impl Kind {
    pub(crate) const fn name(&self) -> &'static str {
        match self {
            Self::New { .. } => "New",
            Self::Changed { .. } => "Changed",
            Self::Renamed { .. } => "Renamed",
            Self::Deleted => "Deleted",
        }
    }

    pub(crate) fn edits(&self) -> &[Edit] {
        match self {
            Self::Changed { edits } | Self::Renamed { edits, .. } => edits,
            Self::New { .. } | Self::Deleted => &[],
        }
    }
}
