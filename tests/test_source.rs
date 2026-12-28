use std::error::Error as StdError;
use std::io;

use thiserror::Error;

mod support;

use support::assert_io_source;

#[derive(Error, Debug)]
#[error("implicit source")]
pub struct ImplicitSource {
  source: io::Error,
}

#[derive(Error, Debug)]
#[error("explicit source")]
pub struct ExplicitSource {
  source: String,
  #[source]
  io:     io::Error,
}

#[derive(Error, Debug)]
#[error("boxed source")]
pub struct BoxedSource {
  #[source]
  source: Box<dyn StdError + Send + 'static>,
}

#[test]
fn test_implicit_source() {
  let io = io::Error::other("oh no!");
  let error = ImplicitSource {
    source: io
  };
  assert_io_source(&error, "implicit source", "oh no!");
}

#[test]
fn test_explicit_source() {
  let io = io::Error::other("oh no!");
  let error = ExplicitSource {
    source: String::new(),
    io,
  };
  assert_io_source(&error, "explicit source", "oh no!");
}

#[test]
fn test_boxed_source() {
  let source = Box::new(io::Error::other("oh no!"));
  let error = BoxedSource {
    source,
  };
  assert_io_source(&error, "boxed source", "oh no!");
}

macro_rules! error_from_macro {
    ($($variants:tt)*) => {
        #[derive(Error)]
        #[derive(Debug)]
        pub enum MacroSource {
            $($variants)*
        }
    }
}

// Test that we generate impls with the proper hygiene
#[rustfmt::skip]
error_from_macro! {
    #[error("Something")]
    Variant(#[from] io::Error)
}

#[test]
fn test_macro_source() {
  let error = MacroSource::from(io::Error::other("macro source"));
  assert_io_source(&error, "Something", "macro source");
}

#[test]
fn test_not_source() {
  #[derive(Error, Debug)]
  #[error("{source} ==> {destination}")]
  pub struct NotSource {
    r#source:    char,
    destination: char,
  }

  let error = NotSource {
    source:      'S',
    destination: 'D',
  };
  assert_eq!(error.to_string(), "S ==> D", "a field named source remains display data");
  assert!(
    error.source().is_none(),
    "a non-error field named source does not become an error source"
  );
}
