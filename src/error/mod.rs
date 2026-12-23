pub(crate) mod result;

// -------------------------------------------------------------------------- //

use error_location::ErrorLocation;

use std::panic::Location;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    #[error("[Book Error]: {message} {location}")]
    Book {
        message: String,
        location: ErrorLocation,
    },
    #[error("[Edit Error]: {message} {location}")]
    Edit {
        message: String,
        location: ErrorLocation,
    },
    #[error("[Git Error]: {message} {location}")]
    Git {
        message: String,
        location: ErrorLocation,
    },
}

impl Error {
    #[track_caller]
    pub(crate) fn book(message: String) -> Self {
        Self::Book {
            message,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn edit(message: String) -> Self {
        Self::Edit {
            message,
            location: ErrorLocation::from(Location::caller()),
        }
    }

    #[track_caller]
    pub(crate) fn git(message: String) -> Self {
        Self::Git {
            message,
            location: ErrorLocation::from(Location::caller()),
        }
    }
}
