use crate::{
    MdbookCourseBranchError, MdbookCourseBranchResult,
    edit::Edit,
    hunk::Hunk,
    utils::{is_blank, split_lines},
};

/// The edits that turn one text into the other, from the bottom up. An edit
/// moves only the lines below it, so every line number is right in the file as
/// the student opened it.
///
/// Each edit is applied as it is made, and the result checked against `after`.
pub(crate) fn plan(
    before: &str,
    after: &str,
    hunks: Vec<Hunk>,
) -> MdbookCourseBranchResult<Vec<Edit>> {
    let after = split_lines(after);
    let mut lines = split_lines(before);
    let mut edits = Vec::new();

    // A search can't find a blank line, so the whole file is one edit.
    let is_all_blank = |lines: &[String]| lines.iter().all(|line| is_blank(line));
    if !lines.is_empty() && is_all_blank(&lines) && !is_all_blank(&after) {
        return Ok(vec![Edit::ReplaceAll { new: after }]);
    }

    for hunk in Hunk::merge_close(hunks).into_iter().rev() {
        let (Some(old), Some(new)) = (lines.get(hunk.old.clone()), after.get(hunk.new.clone()))
        else {
            return Err(MdbookCourseBranchError::edit(format!(
                "the diff names lines the file doesn't have: {hunk:?}"
            )));
        };
        // The lines are the same when only the end of the file's last line
        // changed.
        if old == new {
            continue;
        }

        let edit = Edit::new(&lines, hunk.old.start, hunk.old.end, new);
        lines = edit.apply(&lines)?;
        edits.push(edit);
    }

    if lines != after {
        return Err(MdbookCourseBranchError::edit(
            "following the edits doesn't give the lecture's file".to_owned(),
        ));
    }

    Ok(edits)
}
