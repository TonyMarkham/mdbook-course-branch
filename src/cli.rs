use crate::command::Command;

use clap::Parser;
use std::path::PathBuf;

/// Writes one lecture's pages in an mdBook, from its branch.
///
/// With no arguments, it is the lecture of the branch that is checked out, from
/// its files as they are now. The book, and the course's sections, lectures and
/// branches, are in .mdbook-course-branch/settings.toml.
#[derive(Debug, Parser)]
#[command(version, args_conflicts_with_subcommands = true)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Option<Command>,

    /// Settings to use in place of .mdbook-course-branch/settings.toml.
    #[arg(long, value_name = "PATH", conflicts_with = "book")]
    pub(crate) settings: Option<PathBuf>,

    /// The folder that holds book.toml, to use the course-branch.toml in it in
    /// place of the settings.
    pub(crate) book: Option<PathBuf>,

    /// With a book, the lecture's branch. With none, it is the one that is
    /// checked out, from its files as they are now.
    pub(crate) branch: Option<String>,
}
