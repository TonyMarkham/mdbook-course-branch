/// What the lecture did to a file. Only a file it changed has its text here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum FinishedState {
    New {
        text: String,
    },
    Changed {
        text: String,
    },
    Renamed {
        text: String,
    },
    /// Changed by a tool, not by the student.
    Generated,
    Unchanged,
}

impl FinishedState {
    pub(crate) const fn name(&self) -> &'static str {
        match self {
            Self::New { .. } => "New",
            Self::Changed { .. } => "Changed",
            Self::Renamed { .. } => "Renamed",
            Self::Generated => "GENERATED",
            Self::Unchanged => "UNCHANGED",
        }
    }

    pub(crate) fn text(&self) -> Option<&str> {
        match self {
            Self::New { text } | Self::Changed { text } | Self::Renamed { text } => Some(text),
            Self::Generated | Self::Unchanged => None,
        }
    }
}
