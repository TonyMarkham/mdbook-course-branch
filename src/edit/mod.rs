mod plan;

// -------------------------------------------------------------------------- //

pub(crate) use crate::edit::plan::plan;

// -------------------------------------------------------------------------- //

use crate::{
    MdbookCourseBranchError, MdbookCourseBranchResult,
    utils::{is_blank, occurs_once, position},
};

/// One thing a student does to the text of a file. `line` counts from 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Edit {
    /// `above` is empty at the top of a file, and `below` at its end.
    Insert {
        line: usize,
        above: Vec<String>,
        new: Vec<String>,
        below: Vec<String>,
    },
    Replace {
        line: usize,
        find: Vec<String>,
        new: Vec<String>,
    },
    Delete {
        line: usize,
        find: Vec<String>,
    },
    /// For a file of blank lines, which has no code to find.
    ReplaceAll {
        new: Vec<String>,
    },
}

impl Edit {
    /// The edit that puts `new` in place of `lines[start..end]`.
    fn new(lines: &[String], start: usize, end: usize, new: &[String]) -> Self {
        if start == end
            && let Some(insert) = Self::insert(lines, start, new)
        {
            return insert;
        }

        // Take in the lines around the change until a search finds one place.
        let (mut first, mut last) = (start, end);
        while !can_search(lines, &lines[first..last]) && (first > 0 || last < lines.len()) {
            first = first.saturating_sub(1);
            if last < lines.len() && !can_search(lines, &lines[first..last]) {
                last += 1;
            }
        }

        let line = first + 1;
        let find = lines[first..last].to_vec();
        let new = [&lines[first..start], new, &lines[end..last]].concat();
        if new.is_empty() {
            Self::Delete { line, find }
        } else {
            Self::Replace { line, find, new }
        }
    }

    /// `None` when no search finds only the lines beside `at`.
    fn insert(lines: &[String], at: usize, new: &[String]) -> Option<Self> {
        let mut first = at.saturating_sub(1);
        while first > 0 && !can_search(lines, &lines[first..at]) {
            first -= 1;
        }
        let above = lines[first..at].to_vec();

        let mut last = lines.len().min(at + 1);
        while last < lines.len()
            && (is_blank(&lines[last - 1])
                || (above.is_empty() && !can_search(lines, &lines[at..last])))
        {
            last += 1;
        }
        let below = lines[at..last].to_vec();

        let landmark = if above.is_empty() { &below } else { &above };
        if !lines.is_empty() && !can_search(lines, landmark) {
            return None;
        }

        Some(Self::Insert {
            line: first + 1,
            above,
            new: new.to_vec(),
            below,
        })
    }

    /// Does what the student does: finds the code, then changes it.
    pub(crate) fn apply(&self, lines: &[String]) -> MdbookCourseBranchResult<Vec<String>> {
        let (find, new) = match self {
            Self::Insert {
                above, new, below, ..
            } => (
                [above.as_slice(), below].concat(),
                [above.as_slice(), new, below].concat(),
            ),
            Self::Replace { find, new, .. } => (find.clone(), new.clone()),
            Self::Delete { find, .. } => (find.clone(), Vec::new()),
            Self::ReplaceAll { new } => (lines.to_vec(), new.clone()),
        };
        let at = position(lines, &find).ok_or_else(|| {
            MdbookCourseBranchError::edit(format!("can't find this code:\n{}", find.join("\n")))
        })?;
        if at + 1 != self.line() {
            return Err(MdbookCourseBranchError::edit(format!(
                "the code for line {} is at line {}",
                self.line(),
                at + 1
            )));
        }

        Ok([&lines[..at], &new, &lines[at + find.len()..]].concat())
    }

    pub(crate) const fn line(&self) -> usize {
        match self {
            Self::Insert { line, .. } | Self::Replace { line, .. } | Self::Delete { line, .. } => {
                *line
            }
            Self::ReplaceAll { .. } => 1,
        }
    }
}

/// Whether searching the file for this code finds one place, from code a
/// reader can see.
fn can_search(lines: &[String], find: &[String]) -> bool {
    find.first().is_some_and(|line| !is_blank(line)) && occurs_once(lines, find)
}
