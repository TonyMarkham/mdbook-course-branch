use crate::{
    MdbookCourseBranchError, MdbookCourseBranchResult,
    change::Change,
    constants::MANIFEST,
    edit::{Edit, plan},
    finished_file::FinishedFile,
    finished_state::FinishedState,
    git::Git,
    group::Group,
    hunk::Hunk,
    kind::Kind,
    raw_change::RawChange,
    settings::Settings,
    utils::split_lines,
};

use git2::Oid;
use std::collections::{BTreeMap, BTreeSet};
use toml::Table;

/// A crate's folder and name. There is no name outside every crate.
type CrateKey = (String, Option<String>);

/// What a lecture changes, and the project at its end, both grouped by crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Lecture {
    pub(crate) changes: Vec<Group<Change>>,
    pub(crate) finished: Vec<Group<FinishedFile>>,
}

impl Lecture {
    /// With `full`, `finished` is the text of every file, whatever the lecture
    /// did to it.
    pub(crate) fn read(
        git: &Git,
        from: Oid,
        to: Oid,
        settings: &Settings,
        full: bool,
    ) -> MdbookCourseBranchResult<Self> {
        // The files the student has so far, which grows as the page goes on.
        let mut files = git.paths(from)?;
        let old_crates = crates(git, from, &files)?;
        let new_files = git.paths(to)?;
        let new_crates = crates(git, to, &new_files)?;

        let raws = git.changes(from, to)?;
        let finished = if full {
            whole_source(git, to, &new_files, settings)?
        } else {
            finished(git, to, &new_files, &raws, settings)?
        };
        let finished = by_crate(finished, &new_crates);

        let mut raw_groups: BTreeMap<CrateKey, Vec<RawChange>> = BTreeMap::new();
        for raw in raws {
            if settings.is_excluded(raw.path()) || settings.is_generated(raw.path()) {
                continue;
            }
            let crates = match raw {
                RawChange::Deleted { .. } => &old_crates,
                _ => &new_crates,
            };
            let key = crate_of(raw.path(), crates);
            raw_groups.entry(key).or_default().push(raw);
        }

        let mut changes = Vec::with_capacity(raw_groups.len());
        for ((folder, crate_name), raws) in raw_groups {
            let mut group = Vec::with_capacity(raws.len());
            for raw in raws {
                let change = read_change(git, from, to, &files, raw)?;
                files.insert(change.path.clone());
                group.push(change);
            }
            changes.push(Group {
                folder,
                crate_name,
                files: group,
            });
        }

        Ok(Self { changes, finished })
    }
}

/// Every file in the project, with the text of those the lecture changed.
fn finished(
    git: &Git,
    to: Oid,
    files: &BTreeSet<String>,
    raws: &[RawChange],
    settings: &Settings,
) -> MdbookCourseBranchResult<Vec<FinishedFile>> {
    let raws: BTreeMap<&str, &RawChange> = raws.iter().map(|raw| (raw.path(), raw)).collect();

    let mut finished = Vec::with_capacity(files.len());
    for path in files.iter().filter(|path| !settings.is_excluded(path)) {
        let state = match raws.get(path.as_str()) {
            None | Some(RawChange::Deleted { .. }) => FinishedState::Unchanged,
            Some(_) if settings.is_generated(path) => FinishedState::Generated,
            Some(RawChange::Added { .. }) => FinishedState::New {
                text: read_text(git, to, path)?,
            },
            Some(RawChange::Modified { .. }) => FinishedState::Changed {
                text: read_text(git, to, path)?,
            },
            Some(RawChange::Renamed { .. }) => FinishedState::Renamed {
                text: read_text(git, to, path)?,
            },
        };
        finished.push(FinishedFile {
            path: path.clone(),
            state,
        });
    }

    Ok(finished)
}

/// Every file in the project that is text.
fn whole_source(
    git: &Git,
    to: Oid,
    files: &BTreeSet<String>,
    settings: &Settings,
) -> MdbookCourseBranchResult<Vec<FinishedFile>> {
    let mut source = Vec::with_capacity(files.len());
    for path in files.iter().filter(|path| !settings.is_excluded(path)) {
        if let Some(text) = git.text(to, path)? {
            source.push(FinishedFile {
                path: path.clone(),
                state: FinishedState::Full {
                    text: unix_line_ends(&text),
                },
            });
        }
    }

    Ok(source)
}

fn by_crate(
    files: Vec<FinishedFile>,
    crates: &BTreeMap<String, String>,
) -> Vec<Group<FinishedFile>> {
    let mut groups: BTreeMap<CrateKey, Vec<FinishedFile>> = BTreeMap::new();
    for file in files {
        groups
            .entry(crate_of(&file.path, crates))
            .or_default()
            .push(file);
    }

    groups
        .into_iter()
        .map(|((folder, crate_name), files)| Group {
            folder,
            crate_name,
            files,
        })
        .collect()
}

/// A file's text with `\n` line ends, whatever git holds.
fn read_text(git: &Git, files: Oid, path: &str) -> MdbookCourseBranchResult<String> {
    Ok(unix_line_ends(&read(git, files, path)?))
}

fn unix_line_ends(text: &str) -> String {
    text.replace("\r\n", "\n")
}

fn read_change(
    git: &Git,
    from: Oid,
    to: Oid,
    files: &BTreeSet<String>,
    raw: RawChange,
) -> MdbookCourseBranchResult<Change> {
    let path = raw.path().to_owned();
    let kind = match raw {
        RawChange::Added { path } => Kind::New {
            lines: split_lines(&read(git, to, &path)?),
            new_folder: new_folder(&path, files),
        },
        RawChange::Deleted { .. } => Kind::Deleted,
        RawChange::Modified { path } => {
            let edits = read_edits(git, (from, &path), (to, &path))?;
            if edits.is_empty() {
                return Err(MdbookCourseBranchError::edit(format!(
                    "{path} changed only in its line ends or permissions, which a page can't show: \
                     add it to exclude"
                )));
            }
            Kind::Changed { edits }
        }
        RawChange::Renamed { from: old, to: new } => Kind::Renamed {
            new_folder: new_folder(&new, files),
            edits: read_edits(git, (from, &old), (to, &new))?,
            from: old,
        },
    };

    Ok(Change { path, kind })
}

fn read_edits(
    git: &Git,
    (from, old): (Oid, &str),
    (to, new): (Oid, &str),
) -> MdbookCourseBranchResult<Vec<Edit>> {
    let before = read(git, from, old)?;
    let after = read(git, to, new)?;
    let hunks = Hunk::between(&before, &after)?;

    plan(&before, &after, hunks).map_err(|e| MdbookCourseBranchError::edit(format!("{new}: {e}")))
}

fn read(git: &Git, files: Oid, path: &str) -> MdbookCourseBranchResult<String> {
    let text = git.read(files, path);
    match text {
        Ok(text) if !text.contains('\0') => Ok(text),
        Ok(_) => Err(MdbookCourseBranchError::git(format!(
            "{path} isn't text, so a page can't show it: add it to exclude"
        ))),
        Err(e) => Err(MdbookCourseBranchError::git(format!(
            "failed to read {path}, which may need adding to exclude: {e}"
        ))),
    }
}

/// The highest folder of this file that doesn't exist yet.
fn new_folder(path: &str, files: &BTreeSet<String>) -> Option<String> {
    path.match_indices('/')
        .map(|(end, _)| &path[..end])
        .find(|folder| {
            let inside = format!("{folder}/");
            !files.iter().any(|file| file.starts_with(&inside))
        })
        .and_then(|_| path.rsplit_once('/'))
        .map(|(folder, _)| folder.to_owned())
}

/// Each crate's folder and name. A `Cargo.toml` with no package is a
/// workspace's, not a crate's.
fn crates(
    git: &Git,
    commit: Oid,
    files: &BTreeSet<String>,
) -> MdbookCourseBranchResult<BTreeMap<String, String>> {
    let mut crates = BTreeMap::new();
    for path in files {
        let folder = match path.rsplit_once('/') {
            Some((folder, MANIFEST)) => folder,
            None if path == MANIFEST => "",
            _ => continue,
        };
        let manifest: Table = git.read(commit, path)?.parse().map_err(|e| {
            MdbookCourseBranchError::git(format!("failed to read {path} in {commit}: {e}"))
        })?;
        let name = manifest
            .get("package")
            .and_then(|package| package.get("name"))
            .and_then(toml::Value::as_str);
        if let Some(name) = name {
            crates.insert(folder.to_owned(), name.to_owned());
        }
    }

    Ok(crates)
}

/// The folder and name of the nearest crate above a file.
fn crate_of(path: &str, crates: &BTreeMap<String, String>) -> CrateKey {
    let mut folder = path;
    while !folder.is_empty() {
        folder = folder.rsplit_once('/').map_or("", |(above, _)| above);
        if let Some(name) = crates.get(folder) {
            return (folder.to_owned(), Some(name.clone()));
        }
    }

    (String::new(), None)
}
