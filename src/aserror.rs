use core::error::Error;
use core::panic::UnwindSafe;

#[doc(hidden)]
/// Borrow a concrete source through the standard error trait used by generated implementations.
pub trait AsDynError<'a>: Sealed {
  /// Retain the original source while exposing its standard error contract.
  fn as_dyn_error(&self) -> &(dyn Error + 'a);
}

impl<'a, T: Error + 'a> AsDynError<'a> for T {
  #[inline]
  fn as_dyn_error(&self) -> &(dyn Error + 'a) {
    self
  }
}

impl<'a> AsDynError<'a> for dyn Error + 'a {
  #[inline]
  fn as_dyn_error(&self) -> &(dyn Error + 'a) {
    self
  }
}

impl<'a> AsDynError<'a> for dyn Error + Send + 'a {
  #[inline]
  fn as_dyn_error(&self) -> &(dyn Error + 'a) {
    self
  }
}

impl<'a> AsDynError<'a> for dyn Error + Send + Sync + 'a {
  #[inline]
  fn as_dyn_error(&self) -> &(dyn Error + 'a) {
    self
  }
}

impl<'a> AsDynError<'a> for dyn Error + Send + Sync + UnwindSafe + 'a {
  #[inline]
  fn as_dyn_error(&self) -> &(dyn Error + 'a) {
    self
  }
}

#[doc(hidden)]
/// Restrict dynamic-source conversion to supported standard error subjects.
pub trait Sealed {}
impl<T: Error> Sealed for T {}
impl Sealed for dyn Error + '_ {}
impl Sealed for dyn Error + Send + '_ {}
impl Sealed for dyn Error + Send + Sync + '_ {}
impl Sealed for dyn Error + Send + Sync + UnwindSafe + '_ {}

/// Dynamic error views preserve native error identity and source absence.
#[cfg(test)]
mod tests {
  use core::error::Error;
  use core::num::ParseIntError;
  use core::panic::UnwindSafe;
  use core::ptr;

  use strict_test_support::PredicateFailure;
  use strict_test_support::ensure_that;

  use super::AsDynError as _;

  /// Complete native parser outcome used to obtain a concrete error.
  type ParsedNumber = Result<u64, ParseIntError>;

  /// Convert a native parser error and compare the result with the original allocation.
  ///
  /// # Errors
  /// Returns the complete parser outcome when conversion replaces the error or invents a source.
  fn ensure_identity(
    context: &'static str,
    convert: impl FnOnce(&ParseIntError) -> &(dyn Error + 'static),
  ) -> Result<ParsedNumber, PredicateFailure<ParsedNumber>> {
    ensure_that("invalid".parse(), context, |observed| {
      let Err(ref source) = *observed else { return false };
      let converted = convert(source);
      (
        converted
          .downcast_ref::<ParseIntError>()
          .is_some_and(|original| ptr::eq(original, source)),
        converted.source().is_none(),
      ) == (true, true)
    })
  }

  /// Plain dynamic sources retain the same concrete error and do not invent a source.
  #[test]
  fn plain_dynamic_errors_preserve_identity() -> Result<(), PredicateFailure<ParsedNumber>> {
    ensure_identity("plain dynamic conversion retains the original parser error", |source| {
      let dynamic: &dyn Error = source;
      dynamic.as_dyn_error()
    })
    .map(drop)
  }

  /// Additional auto traits do not replace the underlying error or fabricate a source.
  #[test]
  fn unwind_safe_dynamic_errors_preserve_identity() -> Result<(), PredicateFailure<ParsedNumber>> {
    ensure_identity("auto-trait conversion retains the original parser error", |source| {
      let dynamic: &(dyn Error + Send + Sync + UnwindSafe) = source;
      dynamic.as_dyn_error()
    })
    .map(drop)
  }
}
