use std::error::Error;
use std::io;

pub fn assert_io_source(error: &impl Error, display: &str, message: &str) {
  assert_eq!(error.to_string(), display);
  let source = error.source().and_then(|source| source.downcast_ref::<io::Error>());
  assert_eq!(source.map(ToString::to_string).as_deref(), Some(message));
}
