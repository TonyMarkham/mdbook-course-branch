use clap::Subcommand;
use std::path::PathBuf;

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Add a settings.toml to start from, in .mdbook-course-branch at the root of
    /// the repository. One that is already there is left alone.
    Stub,
    /// Make the mdBook that settings.toml names, with one page to start
    /// from and no lectures. If any of its files is already there, nothing is written.
    Init {
        /// Settings to use in place of .mdbook-course-branch/settings.toml.
        #[arg(long, value_name = "PATH")]
        settings: Option<PathBuf>,
    },
}
