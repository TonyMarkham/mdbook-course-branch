use crate::command::Command;

use clap::Parser;
use std::path::PathBuf;

/// Writes one lecture's pages in an mdBook, from its branch.
///
/// The course's sections, lectures and branches are in course-branch.toml, in
/// the book's folder.
#[derive(Debug, Parser)]
#[command(
    version,
    args_conflicts_with_subcommands = true,
    subcommand_negates_reqs = true
)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Option<Command>,

    /// The folder that holds book.toml.
    #[arg(required = true)]
    pub(crate) book: Option<PathBuf>,

    /// The lecture's branch. With none, it is the one that is checked out, from
    /// its files as they are now. Nothing has to be committed.
    pub(crate) branch: Option<String>,
}
