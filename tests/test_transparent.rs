//! Transparent wrappers preserve native messages, source chains, and borrowed data.

/// Shared native source assertion vocabulary.
pub mod sources;

/// Both source presence and absence are observable through the original owner.
#[cfg(test)]
mod tests {
  use std::error::Error as StdError;
  use std::io::Error as IoError;
  use std::io::ErrorKind;

  use strict_test_support::PredicateFailure;
  use strict_test_support::ensure_that;
  use thiserror::Error;

  use super::sources::ensure_io_source;
  use super::sources::has_io_source;

  /// A single generic source can be delegated, exposed directly, or absent.
  #[derive(Debug, Error)]
  enum SharedSource<E> {
    /// Delegate to the wrapped error's own source.
    #[error(transparent)]
    Forward(E),
    /// Expose the wrapped error.
    #[error("explicit")]
    Explicit(#[source] E),
    /// Expose the wrapped error when present.
    #[error("optional")]
    Optional(#[source] Option<E>),
  }

  /// Delegated, explicit, present, and absent sources with the same native error type.
  type SharedSources = [SharedSource<IoError>; 4];

  #[test]
  fn generic_variants_share_bounds_but_keep_distinct_sources() -> Result<(), PredicateFailure<SharedSources>> {
    let errors = [
      SharedSource::Forward(IoError::from(ErrorKind::Interrupted)),
      SharedSource::Explicit(IoError::from(ErrorKind::NotFound)),
      SharedSource::Optional(Some(IoError::from(ErrorKind::InvalidInput))),
      SharedSource::Optional(None),
    ];
    ensure_that(errors, "source delegation differs from direct exposure", |observed| {
      let [ref delegated, ref direct, ref present, ref absent] = *observed;
      delegated.source().is_none()
        && delegated.to_string() == IoError::from(ErrorKind::Interrupted).to_string()
        && direct.to_string() == "explicit"
        && has_io_source(direct, ErrorKind::NotFound)
        && present.to_string() == "optional"
        && has_io_source(present, ErrorKind::InvalidInput)
        && absent.source().is_none()
    })
    .map(drop)
  }

  /// Native leaf and source-bearing variants share one transparent representation.
  #[derive(Debug, Error)]
  enum ErrorKindFixture {
    /// Terminal variant has no source.
    #[error("E0")]
    Leaf,
    /// Concrete source-bearing variant.
    #[error("E1")]
    Source(#[from] IoError),
  }

  /// Transparent struct forwards the representation's display and source.
  #[derive(Debug, Error)]
  #[error(transparent)]
  struct StructWrapper(ErrorKindFixture);

  /// Transparent enum forwards an anyhow context without replacing its typed root cause.
  #[derive(Debug, Error)]
  enum EnumWrapper {
    /// Ordinary source-free variant retains its own message.
    #[error("this failed")]
    This,
    /// Transparent context-bearing variant.
    #[error(transparent)]
    Other(anyhow::Error),
  }

  /// Transparent delegation overrides an enum-level default message.
  #[derive(Debug, Error)]
  #[error("this failed: {0}_{1}")]
  enum DefaultMessage {
    /// Ordinary variant inherits the default format.
    This(i32, i32),
    /// Context-bearing variant delegates its message and source.
    #[error(transparent)]
    Other(anyhow::Error),
  }

  /// Generic delegation does not require every instantiation to expose a source.
  #[derive(Debug, Error)]
  enum GenericWrapper<Source> {
    /// Source-free variant has an independent literal message.
    #[error("this failed")]
    This,
    /// Native generic source owner.
    #[error(transparent)]
    Other(Source),
  }

  /// A typed terminal error has no source to delegate.
  #[derive(Debug, Error)]
  #[error("inner error")]
  struct Inner;

  /// A source-bearing native error retains its concrete I/O error.
  #[derive(Debug, Error)]
  #[error("wrapped")]
  struct WithSource(#[source] IoError);

  /// Complete owners of ordinary, source-free, and source-bearing generic instantiations.
  type GenericOwners = (GenericWrapper<Inner>, GenericWrapper<Inner>, GenericWrapper<WithSource>);

  /// Source-free owner followed by the owner that forwards a native source.
  type SourcePolarities<Owner> = (Owner, Owner);

  /// Compare a source-free owner with one that forwards its native I/O source.
  ///
  /// # Errors
  /// Returns both original owners when either display or either source polarity differs.
  fn ensure_source_polarities<Owner: StdError>(
    owners: SourcePolarities<Owner>,
    context: &'static str,
    messages: &(&str, &str),
    expected: ErrorKind,
  ) -> Result<SourcePolarities<Owner>, PredicateFailure<SourcePolarities<Owner>>> {
    ensure_that(owners, context, |observed| {
      observed.0.to_string() == messages.0
        && observed.0.source().is_none()
        && observed.1.to_string() == messages.1
        && has_io_source(&observed.1, expected)
    })
  }

  /// Transparent structs retain source absence and forward concrete present sources.
  #[test]
  fn test_transparent_struct() -> Result<(), PredicateFailure<(StructWrapper, StructWrapper)>> {
    let owners = (
      StructWrapper(ErrorKindFixture::Leaf),
      StructWrapper(ErrorKindFixture::Source(IoError::from(ErrorKind::NotFound))),
    );
    ensure_source_polarities(
      owners,
      "transparent structs preserve both polarities of source delegation",
      &("E0", "E1"),
      ErrorKind::NotFound,
    )
    .map(drop)
  }

  /// Transparent enums keep the context message and the typed native root cause.
  #[test]
  fn test_transparent_enum() -> Result<(), PredicateFailure<(EnumWrapper, EnumWrapper)>> {
    let owners = (
      EnumWrapper::This,
      EnumWrapper::Other(anyhow::Error::new(IoError::from(ErrorKind::PermissionDenied)).context("outer")),
    );
    ensure_source_polarities(
      owners,
      "transparent enums preserve ordinary messages and context-bearing sources",
      &("this failed", "outer"),
      ErrorKind::PermissionDenied,
    )
    .map(drop)
  }

  /// The transparent variant's message does not acquire the enum's default format.
  #[test]
  fn test_transparent_enum_with_default_message() -> Result<(), PredicateFailure<(DefaultMessage, DefaultMessage)>> {
    let owners = (
      DefaultMessage::This(-1, -1),
      DefaultMessage::Other(anyhow::Error::new(IoError::from(ErrorKind::Interrupted)).context("outer")),
    );
    ensure_source_polarities(
      owners,
      "transparent delegation overrides the default while ordinary variants retain it",
      &("this failed: -1_-1", "outer"),
      ErrorKind::Interrupted,
    )
    .map(drop)
  }

  /// Distinct generic instantiations preserve source presence and absence independently.
  #[test]
  fn test_transparent_enum_generic() -> Result<(), PredicateFailure<GenericOwners>> {
    let owners = (
      GenericWrapper::<Inner>::This,
      GenericWrapper::Other(Inner),
      GenericWrapper::Other(WithSource(IoError::from(ErrorKind::NotFound))),
    );
    ensure_that(
      owners,
      "generic transparent wrappers retain their complete concrete sources",
      |observed| {
        observed.0.to_string() == "this failed"
          && observed.0.source().is_none()
          && observed.1.to_string() == "inner error"
          && observed.1.source().is_none()
          && observed.2.to_string() == "wrapped"
          && has_io_source(&observed.2, ErrorKind::NotFound)
      },
    )
    .map(drop)
  }

  /// Anyhow conversion retains its concrete root cause through a transparent struct.
  #[test]
  fn test_anyhow() -> Result<(), PredicateFailure<AnyhowWrapper>> {
    let owner = AnyhowWrapper::from(anyhow::Error::new(IoError::from(ErrorKind::PermissionDenied)).context("outer"));
    ensure_io_source(owner, "outer", ErrorKind::PermissionDenied).map(drop)
  }

  /// Native test-only anyhow conversion owner.
  #[derive(Debug, Error)]
  #[error(transparent)]
  struct AnyhowWrapper(#[from] anyhow::Error);

  /// Borrowed non-source data does not acquire an unnecessary static lifetime bound.
  #[derive(Debug, Error)]
  #[error("unexpected token: {token:?}")]
  struct BorrowedKind<'a> {
    /// Original borrowed token.
    token: &'a str,
  }

  /// Transparent wrapper retains the representation's original borrow.
  #[derive(Debug, Error)]
  #[error(transparent)]
  struct BorrowedWrapper<'a> {
    /// Native borrowed representation.
    inner: BorrowedKind<'a>,
  }

  /// Transparent borrowed data retains its original lifetime and has no source.
  #[test]
  fn test_non_static() -> Result<(), PredicateFailure<String>> {
    let text = String::from("error");
    ensure_that(
      text,
      "borrowed transparent data does not require a static source lifetime",
      |observed| {
        let owner = BorrowedWrapper {
          inner: BorrowedKind {
            token: observed.as_str()
          },
        };
        owner.to_string() == "unexpected token: \"error\"" && owner.source().is_none()
      },
    )
    .map(drop)
  }
}
