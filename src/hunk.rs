use crate::{MdbookCourseBranchError, MdbookCourseBranchResult, constants::MERGE_GAP};

use git2::{DiffOptions, Patch};
use std::ops::Range;

/// Lines of the old file, and the lines of the new file that take their place.
/// Both count from 0. An empty range sits just before the line it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Hunk {
    pub(crate) old: Range<usize>,
    pub(crate) new: Range<usize>,
}

impl Hunk {
    /// The lines that differ between two texts. `\r\n` and `\n` count as the same
    /// line end.
    pub(crate) fn between(before: &str, after: &str) -> MdbookCourseBranchResult<Vec<Self>> {
        let failed = |e| MdbookCourseBranchError::git(format!("failed to compare two files: {e}"));
        let before = before.replace("\r\n", "\n");
        let after = after.replace("\r\n", "\n");
        let mut options = DiffOptions::new();
        options
            .context_lines(0)
            .interhunk_lines(0)
            .patience(true)
            .indent_heuristic(true)
            .force_text(true);
        let patch = Patch::from_buffers(
            before.as_bytes(),
            None,
            after.as_bytes(),
            None,
            Some(&mut options),
        )
        .map_err(failed)?;

        (0..patch.num_hunks())
            .map(|index| {
                let (hunk, _) = patch.hunk(index).map_err(failed)?;

                Ok(Self {
                    old: lines(hunk.old_start(), hunk.old_lines())?,
                    new: lines(hunk.new_start(), hunk.new_lines())?,
                })
            })
            .collect()
    }

    /// Two insertions stay apart: as one edit, the student would replace code
    /// that doesn't change.
    pub(crate) fn merge_close(hunks: Vec<Self>) -> Vec<Self> {
        let mut merged: Vec<Self> = Vec::with_capacity(hunks.len());
        for hunk in hunks {
            match merged.last_mut() {
                Some(last)
                    if hunk.old.start.saturating_sub(last.old.end) <= MERGE_GAP
                        && !(last.old.is_empty() && hunk.old.is_empty()) =>
                {
                    last.old.end = hunk.old.end;
                    last.new.end = hunk.new.end;
                }
                _ => merged.push(hunk),
            }
        }

        merged
    }
}

/// Git counts lines from 1, and gives an empty range the number of the line
/// before it.
fn lines(start: u32, length: u32) -> MdbookCourseBranchResult<Range<usize>> {
    let first = if length == 0 {
        Some(start)
    } else {
        start.checked_sub(1)
    };

    first
        .and_then(|first| Some((first, first.checked_add(length)?)))
        .and_then(|(first, end)| Some(usize::try_from(first).ok()?..usize::try_from(end).ok()?))
        .ok_or_else(|| {
            MdbookCourseBranchError::git(format!(
                "git gave {length} lines from line {start}, which can't be"
            ))
        })
}
