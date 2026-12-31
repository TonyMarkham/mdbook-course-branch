/// What the page of finished code says about a file, with its text if the page
/// shows it.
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
    /// On a page of the whole source, which doesn't say what the lecture did.
    Full {
        text: String,
    },
}

impl FinishedState {
    /// The label for what the lecture did.
    pub(crate) const fn name(&self) -> Option<&'static str> {
        match self {
            Self::New { .. } => Some("New"),
            Self::Changed { .. } => Some("Changed"),
            Self::Renamed { .. } => Some("Renamed"),
            Self::Generated => Some("GENERATED"),
            Self::Unchanged => Some("UNCHANGED"),
            Self::Full { .. } => None,
        }
    }

    pub(crate) fn text(&self) -> Option<&str> {
        match self {
            Self::New { text }
            | Self::Changed { text }
            | Self::Renamed { text }
            | Self::Full { text } => Some(text),
            Self::Generated | Self::Unchanged => None,
        }
    }
}
