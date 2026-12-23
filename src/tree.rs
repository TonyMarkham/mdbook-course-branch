use std::collections::BTreeMap;

/// What is in one folder, in the order git lists it.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Tree {
    entries: BTreeMap<String, Entry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Entry {
    Folder(Tree),
    /// The file's index on the page, counted from 0 through every group.
    File(usize),
}

impl Tree {
    pub(crate) fn add(&mut self, path: &str, index: usize) {
        let Some((folder, rest)) = path.split_once('/') else {
            self.entries.insert(path.to_owned(), Entry::File(index));
            return;
        };

        // The slash sorts a folder as git does.
        let entry = self
            .entries
            .entry(format!("{folder}/"))
            .or_insert_with(|| Entry::Folder(Self::default()));
        if let Entry::Folder(tree) = entry {
            tree.add(rest, index);
        }
    }

    pub(crate) fn entries(&self) -> impl Iterator<Item = (&str, &Entry)> {
        self.entries
            .iter()
            .map(|(name, entry)| (name.trim_end_matches('/'), entry))
    }
}
