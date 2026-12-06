pub mod xylok;

mod benchmark;

pub use benchmark::{Benchmark, CKLStatus, Rule};

use thiserror::Error;

/// Errors that can happen when using a benchmark.
#[derive(Debug, Error)]
pub enum Error {
    #[error("file is corrupted or the wrong internal format")]
    BadFile,
    #[error("file structure correct, but missing required information")]
    MissingRequiredData,
}
