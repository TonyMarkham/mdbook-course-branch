mod cli;
mod command;

// -------------------------------------------------------------------------- //

use crate::{cli::Cli, command::Command};

use mdbook_course_branch::{MdbookCourseBranchResult, add, add_current, init, stub};

use clap::Parser;
use std::{path::Path, process::ExitCode};

fn main() -> ExitCode {
    match run(&Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: &Cli) -> MdbookCourseBranchResult<()> {
    let here = Path::new(".");
    match (&cli.command, &cli.book) {
        (Some(Command::Stub), _) => println!("wrote: {}", stub(here)?.display()),
        (Some(Command::Init { settings }), _) => {
            println!(
                "made the book: {}",
                init(here, settings.as_deref())?.display()
            );
        }
        (None, Some(book)) => println!("{}", add(book, cli.branch.as_deref())?),
        (None, None) => println!("{}", add_current(here, cli.settings.as_deref())?),
    }

    Ok(())
}
