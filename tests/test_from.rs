use std::io;

use thiserror::Error;

mod support;

use support::assert_io_source;

#[derive(Error, Debug)]
#[error("...")]
pub struct ErrorStruct {
  #[from]
  source: io::Error,
}

#[derive(Error, Debug)]
#[error("...")]
pub struct ErrorStructOptional {
  #[from]
  source: Option<io::Error>,
}

#[derive(Error, Debug)]
#[error("...")]
pub struct ErrorTuple(#[from] io::Error);

#[derive(Error, Debug)]
#[error("...")]
pub struct ErrorTupleOptional(#[from] Option<io::Error>);

#[derive(Error, Debug)]
#[error("...")]
pub enum ErrorEnum {
  Test {
    #[from]
    source: io::Error,
  },
}

#[derive(Error, Debug)]
#[error("...")]
pub enum ErrorEnumOptional {
  Test {
    #[from]
    source: Option<io::Error>,
  },
}

#[derive(Error, Debug)]
#[error("...")]
pub enum Many {
  Any(#[from] anyhow::Error),
  Io(#[from] io::Error),
}

#[test]
fn test_from() {
  let error = ErrorStruct::from(io::Error::other("struct source"));
  assert_io_source(&error, "...", "struct source");

  let error = ErrorStructOptional::from(io::Error::other("optional struct source"));
  assert_io_source(&error, "...", "optional struct source");

  let error = ErrorTuple::from(io::Error::other("tuple source"));
  assert_io_source(&error, "...", "tuple source");

  let error = ErrorTupleOptional::from(io::Error::other("optional tuple source"));
  assert_io_source(&error, "...", "optional tuple source");

  let error = ErrorEnum::from(io::Error::other("enum source"));
  assert_io_source(&error, "...", "enum source");

  let error = ErrorEnumOptional::from(io::Error::other("optional enum source"));
  assert_io_source(&error, "...", "optional enum source");

  let error = Many::from(io::Error::other("many io source"));
  assert!(matches!(&error, Many::Io(_)), "io::Error conversion selects Many::Io");
  assert_io_source(&error, "...", "many io source");

  let error = Many::from(anyhow::Error::new(io::Error::other("many anyhow source")));
  assert!(matches!(&error, Many::Any(_)), "anyhow::Error conversion selects Many::Any");
  assert_io_source(&error, "...", "many anyhow source");
}
