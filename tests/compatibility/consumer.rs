//! A downstream user imports only the runtime's public derive.

use std::error::Error as _;
use std::process::ExitCode;

/// Formatting exercises a helper that an older runtime must provide.
#[derive(Debug, thiserror::Error)]
#[error("leaf {0:x}")]
struct Leaf(u16);

/// The same type occurs as a delegated source and as an optional explicit source.
#[derive(Debug, thiserror::Error)]
enum Outer<E> {
  /// Delegate through an existing error chain.
  #[error(transparent)]
  Delegate(#[from] E),
  /// Keep the original typed source.
  #[error("outer")]
  Explicit(#[source] Option<E>),
  /// Display the path through the standard-library formatting adapter.
  #[cfg(feature = "std")]
  #[error("{0}")]
  Path(std::path::PathBuf),
}

fn main() -> ExitCode {
  let error = Outer::Explicit(Some(Leaf(42)));
  let delegated = Outer::<Outer<Leaf>>::from(error);
  let valid = delegated.to_string() == "outer"
    && delegated.source().and_then(|source| source.downcast_ref::<Leaf>()).is_some_and(|leaf| {
      leaf.0 == 42 && leaf.to_string() == "leaf 2a"
    })
    && Outer::<Leaf>::Explicit(None).source().is_none();
  #[cfg(feature = "std")]
  if Outer::<Leaf>::Path("input".into()).to_string() != "input" {
    return ExitCode::FAILURE;
  }
  if valid { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
