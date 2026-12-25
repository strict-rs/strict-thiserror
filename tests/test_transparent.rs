use std::error::Error as StdError;
use std::io;

use thiserror::Error;

mod support;

use support::assert_io_source;

#[test]
fn test_transparent_struct() {
  #[derive(Error, Debug)]
  #[error(transparent)]
  struct Error(ErrorKind);

  #[derive(Error, Debug)]
  enum ErrorKind {
    #[error("E0")]
    E0,
    #[error("E1")]
    E1(#[from] io::Error),
  }

  let error = Error(ErrorKind::E0);
  assert_eq!(error.to_string(), "E0", "transparent struct delegates display");
  assert!(
    StdError::source(&error).is_none(),
    "source-absent transparent struct remains source-absent"
  );

  let io = io::Error::other("oh no!");
  let error = Error(ErrorKind::from(io));
  assert_io_source(&error, "E1", "oh no!");
}

#[test]
fn test_transparent_enum() {
  #[derive(Error, Debug)]
  enum Error {
    #[error("this failed")]
    This,
    #[error(transparent)]
    Other(anyhow::Error),
  }

  let error = Error::This;
  assert_eq!(error.to_string(), "this failed", "ordinary enum variant preserves display");
  assert!(StdError::source(&error).is_none(), "ordinary enum variant remains source-absent");

  let error = Error::Other(anyhow::Error::new(io::Error::other("inner")).context("outer"));
  assert_io_source(&error, "outer", "inner");
}

#[test]
fn test_transparent_enum_with_default_message() {
  #[derive(Error, Debug)]
  #[error("this failed: {0}_{1}")]
  enum Error {
    This(i32, i32),
    #[error(transparent)]
    Other(anyhow::Error),
  }

  let error = Error::This(-1, -1);
  assert_eq!(
    error.to_string(),
    "this failed: -1_-1",
    "enum default display applies to ordinary variants"
  );
  assert!(StdError::source(&error).is_none(), "default-message variant remains source-absent");

  let error = Error::Other(anyhow::Error::new(io::Error::other("inner")).context("outer"));
  assert_io_source(&error, "outer", "inner");
}

#[test]
fn test_transparent_enum_generic() {
  #[derive(Error, Debug)]
  enum Error<E> {
    #[error("this failed")]
    This,
    #[error(transparent)]
    Other(E),
  }

  #[derive(Error, Debug)]
  #[error("inner error")]
  struct Inner;

  #[derive(Error, Debug)]
  #[error("wrapped")]
  struct WithSource(#[source] io::Error);

  let error = Error::<Inner>::This;
  assert_eq!(error.to_string(), "this failed", "generic enum ordinary variant preserves display");
  assert!(
    StdError::source(&error).is_none(),
    "generic enum ordinary variant remains source-absent"
  );

  let error = Error::Other(Inner);
  assert_eq!(error.to_string(), "inner error", "generic transparent variant delegates display");
  assert!(
    StdError::source(&error).is_none(),
    "generic transparent variant preserves an absent source"
  );

  let io = io::Error::other("oh no!");
  let error = Error::Other(WithSource(io));
  assert_io_source(&error, "wrapped", "oh no!");
}

#[test]
fn shared_generic_source_preserves_each_variant_boundary() {
  #[derive(Error, Debug)]
  enum Failure<E> {
    #[error(transparent)]
    Forward(E),
    #[error("explicit")]
    Explicit(#[source] E),
    #[error("optional")]
    Optional(#[source] Option<E>),
  }

  let forwarded = Failure::Forward(io::Error::other("leaf"));
  assert_eq!(forwarded.to_string(), "leaf");
  assert!(forwarded.source().is_none());
  assert_io_source(&Failure::Explicit(io::Error::other("direct")), "explicit", "direct");
  assert_io_source(&Failure::Optional(Some(io::Error::other("present"))), "optional", "present");
  assert!(Failure::<io::Error>::Optional(None).source().is_none());
}

#[test]
fn test_anyhow() {
  #[derive(Error, Debug)]
  #[error(transparent)]
  struct Any(#[from] anyhow::Error);

  let error = Any::from(anyhow::Error::new(io::Error::other("inner")).context("outer"));
  assert_io_source(&error, "outer", "inner");
}

#[test]
fn test_non_static() {
  #[derive(Error, Debug)]
  #[error(transparent)]
  struct Error<'a> {
    inner: ErrorKind<'a>,
  }

  #[derive(Error, Debug)]
  enum ErrorKind<'a> {
    #[error("unexpected token: {:?}", token)]
    Unexpected { token: &'a str },
  }

  let error = Error {
    inner: ErrorKind::Unexpected {
      token: "error"
    },
  };
  assert_eq!(
    error.to_string(),
    "unexpected token: \"error\"",
    "transparent borrowed non-source field preserves display"
  );
  assert!(
    StdError::source(&error).is_none(),
    "transparent borrowed non-source field remains source-absent"
  );
}
