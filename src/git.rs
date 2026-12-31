use crate::{
    MdbookCourseBranchError, MdbookCourseBranchResult,
    constants::{ALL_FILES, HEAD, LOCAL_BRANCHES, MEMORY_PRIORITY, REMOTE_PREFIX},
    raw_change::RawChange,
};

use git2::{
    BranchType, DiffFindOptions, DiffOptions, ErrorCode, IndexAddOption, ObjectType, Oid,
    Repository, TreeWalkMode, TreeWalkResult,
};
use std::{collections::BTreeSet, path::Path};

/// The repository a folder is in. Everything saved through this is kept in
/// memory, so the repository itself never changes.
pub(crate) struct Git {
    repository: Repository,
}

impl Git {
    pub(crate) fn open(folder: &Path) -> MdbookCourseBranchResult<Self> {
        let failed = |e| {
            MdbookCourseBranchError::git(format!(
                "failed to open the git repository of {}: {e}",
                folder.display()
            ))
        };
        let repository = Repository::discover(folder).map_err(failed)?;
        repository
            .odb()
            .and_then(|objects| objects.add_new_mempack_backend(MEMORY_PRIORITY).map(|_| ()))
            .map_err(failed)?;

        Ok(Self { repository })
    }

    /// The files in a branch's last commit. A branch that is only on the remote
    /// will do, as in a fresh clone.
    pub(crate) fn branch_files(&self, name: &str) -> MdbookCourseBranchResult<Oid> {
        let remote = format!("{REMOTE_PREFIX}{name}");
        for (name, kind) in [
            (name, BranchType::Local),
            (remote.as_str(), BranchType::Remote),
        ] {
            match self.repository.find_branch(name, kind) {
                Ok(branch) => {
                    return branch
                        .get()
                        .peel_to_tree()
                        .map(|tree| tree.id())
                        .map_err(|e| {
                            MdbookCourseBranchError::git(format!(
                                "failed to read the last commit of {name}: {e}"
                            ))
                        });
                }
                Err(e) if e.code() == ErrorCode::NotFound => {}
                Err(e) => {
                    return Err(MdbookCourseBranchError::git(format!(
                        "failed to look up the branch {name}: {e}"
                    )));
                }
            }
        }

        Err(MdbookCourseBranchError::git(format!(
            "there is no branch {name}"
        )))
    }

    /// The branch that is checked out, even if it has no commits yet.
    pub(crate) fn current_branch(&self) -> MdbookCourseBranchResult<String> {
        let failed = |e| {
            MdbookCourseBranchError::git(format!("failed to read which branch is checked out: {e}"))
        };
        let head = self.repository.find_reference(HEAD).map_err(failed)?;
        let target = head.symbolic_target().map_err(failed)?;

        target
            .and_then(|name| name.strip_prefix(LOCAL_BRANCHES))
            .map(str::to_owned)
            .ok_or_else(|| MdbookCourseBranchError::git("no branch is checked out".to_owned()))
    }

    pub(crate) fn is_checked_out(&self, name: &str) -> MdbookCourseBranchResult<bool> {
        let head = self.repository.find_reference(HEAD).map_err(|e| {
            MdbookCourseBranchError::git(format!("failed to read what is checked out: {e}"))
        })?;

        Ok(head.symbolic_target_bytes() == Some(format!("{LOCAL_BRANCHES}{name}").as_bytes()))
    }

    /// The project's files as they are now, committed or not. Files that
    /// `.gitignore` names are left out.
    pub(crate) fn files_now(&self) -> MdbookCourseBranchResult<Oid> {
        // Never written back, so what the author has staged stays as it is.
        self.repository
            .index()
            .and_then(|mut index| {
                index.add_all([ALL_FILES], IndexAddOption::DEFAULT, None)?;
                index.write_tree()
            })
            .map_err(|e| {
                MdbookCourseBranchError::git(format!(
                    "failed to read the project's files as they are now: {e}"
                ))
            })
    }

    /// The folder that holds the project's files.
    pub(crate) fn root(&self) -> MdbookCourseBranchResult<&Path> {
        self.repository.workdir().ok_or_else(|| {
            MdbookCourseBranchError::git("the git repository has no project files".to_owned())
        })
    }

    /// A folder as seen from the project's root, ending in `/`. It is empty at
    /// the root.
    pub(crate) fn folder_in_project(&self, folder: &Path) -> MdbookCourseBranchResult<String> {
        let failed = |e| {
            MdbookCourseBranchError::git(format!(
                "failed to find {} in the project: {e}",
                folder.display()
            ))
        };
        let root = self.root()?.canonicalize().map_err(failed)?;
        let full = folder.canonicalize().map_err(failed)?;
        let inside = full.strip_prefix(&root).map_err(|_| {
            MdbookCourseBranchError::git(format!(
                "{} isn't in the project at {}",
                full.display(),
                root.display()
            ))
        })?;

        inside
            .iter()
            .map(|name| {
                name.to_str().map(|name| format!("{name}/")).ok_or_else(|| {
                    MdbookCourseBranchError::git(format!(
                        "the name of {} isn't text",
                        folder.display()
                    ))
                })
            })
            .collect()
    }

    /// A project with no files.
    pub(crate) fn no_files(&self) -> MdbookCourseBranchResult<Oid> {
        self.repository
            .treebuilder(None)
            .and_then(|tree| tree.write())
            .map_err(|e| {
                MdbookCourseBranchError::git(format!("failed to make an empty project: {e}"))
            })
    }

    pub(crate) fn paths(&self, files: Oid) -> MdbookCourseBranchResult<BTreeSet<String>> {
        let failed =
            |e| MdbookCourseBranchError::git(format!("failed to list the files in {files}: {e}"));
        let tree = self.repository.find_tree(files).map_err(failed)?;

        let mut paths = BTreeSet::new();
        let mut unreadable = None;
        tree.walk(TreeWalkMode::PreOrder, |folder, entry| {
            if entry.kind() == Some(ObjectType::Tree) {
                return TreeWalkResult::Ok;
            }
            match entry.name() {
                Ok(name) => {
                    paths.insert(format!("{folder}{name}"));
                    TreeWalkResult::Ok
                }
                Err(e) => {
                    unreadable = Some(e);
                    TreeWalkResult::Abort
                }
            }
        })
        .map_err(|e| failed(unreadable.take().unwrap_or(e)))?;

        Ok(paths)
    }

    pub(crate) fn read(&self, files: Oid, path: &str) -> MdbookCourseBranchResult<String> {
        let failed =
            |e| MdbookCourseBranchError::git(format!("failed to read {path} in {files}: {e}"));
        let object = self
            .repository
            .find_tree(files)
            .and_then(|tree| tree.get_path(Path::new(path)))
            .and_then(|entry| entry.to_object(&self.repository))
            .map_err(failed)?;
        let blob = object
            .as_blob()
            .ok_or_else(|| MdbookCourseBranchError::git(format!("{path} isn't a file")))?;

        str::from_utf8(blob.content())
            .map(str::to_owned)
            .map_err(|e| MdbookCourseBranchError::git(format!("{path} isn't text: {e}")))
    }

    /// A file's text, or `None` if it isn't text: an image, say, or a submodule.
    pub(crate) fn text(&self, files: Oid, path: &str) -> MdbookCourseBranchResult<Option<String>> {
        let failed =
            |e| MdbookCourseBranchError::git(format!("failed to read {path} in {files}: {e}"));
        let entry = self
            .repository
            .find_tree(files)
            .and_then(|tree| tree.get_path(Path::new(path)))
            .map_err(failed)?;
        if entry.kind() != Some(ObjectType::Blob) {
            return Ok(None);
        }
        let blob = self.repository.find_blob(entry.id()).map_err(failed)?;

        Ok(str::from_utf8(blob.content())
            .ok()
            .filter(|text| !text.contains('\0'))
            .map(str::to_owned))
    }

    pub(crate) fn changes(&self, from: Oid, to: Oid) -> MdbookCourseBranchResult<Vec<RawChange>> {
        let failed = |e| {
            MdbookCourseBranchError::git(format!(
                "failed to compare the files of two lectures: {e}"
            ))
        };
        let from = self.repository.find_tree(from).map_err(failed)?;
        let to = self.repository.find_tree(to).map_err(failed)?;

        let mut options = DiffOptions::new();
        options.include_typechange(true);
        let mut diff = self
            .repository
            .diff_tree_to_tree(Some(&from), Some(&to), Some(&mut options))
            .map_err(failed)?;
        diff.find_similar(Some(DiffFindOptions::new().renames(true)))
            .map_err(failed)?;

        diff.deltas()
            .map(|delta| RawChange::from_delta(&delta))
            .collect()
    }
}
