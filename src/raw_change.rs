use crate::{MdbookCourseBranchError, MdbookCourseBranchResult};

use git2::{Delta, DiffDelta, DiffFile};

/// One file in git's list of what changed. Paths are from the project's root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RawChange {
    Added { path: String },
    Deleted { path: String },
    Modified { path: String },
    Renamed { from: String, to: String },
}

impl RawChange {
    pub(crate) fn from_delta(delta: &DiffDelta<'_>) -> MdbookCourseBranchResult<Self> {
        let old = || path_of(&delta.old_file());
        let new = || path_of(&delta.new_file());

        Ok(match delta.status() {
            Delta::Added => Self::Added { path: new()? },
            Delta::Deleted => Self::Deleted { path: old()? },
            Delta::Modified => Self::Modified { path: new()? },
            Delta::Renamed => Self::Renamed {
                from: old()?,
                to: new()?,
            },
            status => {
                return Err(MdbookCourseBranchError::git(format!(
                    "{} changed in a way a page can't show (git calls it {status:?})",
                    new()?
                )));
            }
        })
    }

    /// Where the file is now, or where it was if it is gone.
    pub(crate) fn path(&self) -> &str {
        match self {
            Self::Added { path } | Self::Deleted { path } | Self::Modified { path } => path,
            Self::Renamed { to, .. } => to,
        }
    }
}

fn path_of(file: &DiffFile<'_>) -> MdbookCourseBranchResult<String> {
    let path = file.path_bytes().ok_or_else(|| {
        MdbookCourseBranchError::git("git gave a changed file no path".to_owned())
    })?;

    str::from_utf8(path).map(str::to_owned).map_err(|e| {
        MdbookCourseBranchError::git(format!(
            "failed to read the path {}: {e}",
            String::from_utf8_lossy(path)
        ))
    })
}
