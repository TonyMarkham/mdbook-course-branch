use crate::{MdbookCourseBranchError, MdbookCourseBranchResult};

use toml::{Table, Value};

/// The settings that text such as `{root}` can name, from the innermost table
/// out: a lecture's own, then its section's, then those at the top.
#[derive(Debug, Clone)]
pub(crate) struct Names<'a> {
    tables: Vec<&'a Table>,
}

impl<'a> Names<'a> {
    pub(crate) fn new(top: &'a Table) -> Self {
        Self { tables: vec![top] }
    }

    pub(crate) fn inside(&self, table: &'a Table) -> Self {
        let mut tables = vec![table];
        tables.extend(&self.tables);

        Self { tables }
    }

    /// The text of one of the innermost table's own settings, with every name
    /// filled in.
    pub(crate) fn text(&self, key: &str) -> MdbookCourseBranchResult<Option<String>> {
        let Some(value) = self.tables.first().and_then(|table| table.get(key)) else {
            return Ok(None);
        };

        self.fill(as_text(key, value)?, &mut vec![key.to_owned()])
            .map(Some)
    }

    /// One of the innermost table's own settings that is `true` or `false`.
    pub(crate) fn flag(&self, key: &str) -> MdbookCourseBranchResult<Option<bool>> {
        self.tables
            .first()
            .and_then(|table| table.get(key))
            .map(|value| {
                value.as_bool().ok_or_else(|| {
                    MdbookCourseBranchError::book(format!(
                        "{key} isn't true or false, without quotes"
                    ))
                })
            })
            .transpose()
    }

    /// A list of texts at the innermost table. One that isn't there is empty.
    pub(crate) fn list(&self, key: &str) -> MdbookCourseBranchResult<Vec<String>> {
        let Some(value) = self.tables.first().and_then(|table| table.get(key)) else {
            return Ok(Vec::new());
        };

        value
            .as_array()
            .ok_or_else(|| MdbookCourseBranchError::book(format!("{key} isn't a list")))?
            .iter()
            .map(|entry| self.fill(as_text(key, entry)?, &mut vec![key.to_owned()]))
            .collect()
    }

    /// `open` holds the settings being filled in, to catch one that names itself.
    fn fill(&self, text: &str, open: &mut Vec<String>) -> MdbookCourseBranchResult<String> {
        let mut filled = String::with_capacity(text.len());
        let mut rest = text;
        while let Some((before, after)) = rest.split_once('{') {
            let (name, after) = after.split_once('}').ok_or_else(|| {
                MdbookCourseBranchError::book(format!("\"{text}\" has a {{ with no }}"))
            })?;
            if open.iter().any(|opened| opened == name) {
                return Err(MdbookCourseBranchError::book(format!(
                    "{{{name}}} in \"{text}\" leads back to itself"
                )));
            }
            let value = self
                .tables
                .iter()
                .find_map(|table| table.get(name))
                .ok_or_else(|| {
                    MdbookCourseBranchError::book(format!(
                        "nothing is called {{{name}}}, which is in \"{text}\""
                    ))
                })?;

            filled.push_str(before);
            open.push(name.to_owned());
            filled.push_str(&self.fill(as_text(name, value)?, open)?);
            open.pop();
            rest = after;
        }
        filled.push_str(rest);

        Ok(filled)
    }
}

fn as_text<'a>(key: &str, value: &'a Value) -> MdbookCourseBranchResult<&'a str> {
    value
        .as_str()
        .ok_or_else(|| MdbookCourseBranchError::book(format!("{key} isn't text in quotes")))
}
