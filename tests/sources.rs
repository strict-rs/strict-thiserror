//! Source assertions retain the complete error owner whose native I/O cause was inspected.

use std::error::Error as StdError;
use std::io::Error as IoError;
use std::io::ErrorKind;

use strict_test_support::PredicateFailure;
use strict_test_support::ensure_that;

/// Recognize a concrete native I/O source by its original kind.
#[allow(
  clippy::single_call_fn,
  reason = "source recognition is shared by the whole-owner assertion and by suites that inspect several owners together"
)]
pub fn has_io_source(subject: &impl StdError, expected: ErrorKind) -> bool {
  subject
    .source()
    .and_then(|cause| cause.downcast_ref::<IoError>())
    .is_some_and(|cause| cause.kind() == expected)
}

/// Inspect the display and native I/O source while retaining the complete error owner.
///
/// # Errors
/// Returns the original owner when its display, concrete source, or native kind differs.
#[allow(
  clippy::single_call_fn,
  reason = "conversion, selection, lint, and transparent suites share this assertion even where one suite needs it once"
)]
pub fn ensure_io_source<Subject: StdError>(
  subject: Subject,
  message: &str,
  expected: ErrorKind,
) -> Result<Subject, PredicateFailure<Subject>> {
  ensure_that(
    subject,
    "the error preserves its display and complete native I/O source",
    |observed| observed.to_string() == message && has_io_source(observed, expected),
  )
}
