//! Adds a lecture to an mdBook, for courses whose lectures are git branches. It
//! turns the difference between two branches into edits a student can follow by
//! hand.

mod change;
mod constants;
mod course_settings;
mod edit;
mod error;
mod finished_file;
mod finished_state;
mod git;
mod group;
mod hunk;
mod init;
mod kind;
mod lecture;
mod listed_lecture;
mod raw_change;
mod render;
mod run;
mod section;
mod settings;
mod stub;
mod summary;
mod tree;
mod utils;

#[cfg(test)]
mod tests;

// -------------------------------------------------------------------------- //

pub use crate::{
    error::{Error as MdbookCourseBranchError, result::Result as MdbookCourseBranchResult},
    init::init,
    run::add,
    stub::stub,
};
