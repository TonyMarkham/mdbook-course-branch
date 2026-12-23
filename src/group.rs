/// The files of one crate, or those outside every crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Group<T> {
    /// The crate's folder, empty at the project's root.
    pub(crate) folder: String,
    pub(crate) crate_name: Option<String>,
    pub(crate) files: Vec<T>,
}

impl<T> Group<T> {
    /// Whether a path is inside the crate's folder.
    pub(crate) fn holds(&self, path: &str) -> bool {
        self.folder.is_empty() || self.inside(path).is_some()
    }

    /// A path as seen from the crate's folder, or the whole path if the file is
    /// outside it.
    pub(crate) fn short<'a>(&self, path: &'a str) -> &'a str {
        self.inside(path).unwrap_or(path)
    }

    fn inside<'a>(&self, path: &'a str) -> Option<&'a str> {
        path.strip_prefix(&self.folder)?.strip_prefix('/')
    }
}
