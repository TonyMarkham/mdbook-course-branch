//! Adds a lecture to an mdBook, for courses whose lectures are git branches. It
//! turns the difference between two branches into edits a student can follow by
//! hand.

mod add_current;
mod change;
mod constants;
mod course;
mod course_lecture;
mod course_settings;
mod course_summary;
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
mod names;
mod raw_change;
mod render;
mod run;
mod section;
mod settings;
mod settings_table;
mod stub;
mod summary;
mod tree;
mod utils;

#[cfg(test)]
mod tests;

// -------------------------------------------------------------------------- //

pub use crate::{
    add_current::add_current,
    error::{Error as MdbookCourseBranchError, result::Result as MdbookCourseBranchResult},
    init::init,
    run::add,
    stub::stub,
};
