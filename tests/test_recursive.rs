use std::error::Error as StdError;
use std::fmt::Debug;

use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
enum Operation<E, T> {
  #[error("leaf {0:?}")]
  Complete(T),
  #[error("load failed")]
  Load {
    #[source]
    source:    E,
    workspace: T,
  },
}

#[derive(Debug, Error, PartialEq, Eq)]
enum Recursive<T: Debug + 'static> {
  #[error("leaf {0:?}")]
  Leaf(T),
  #[error(transparent)]
  Transparent(#[from] Box<Operation<Self, T>>),
  #[error("forward: {0}")]
  Forward(#[source] Box<Operation<Self, T>>),
  #[error("recursive operation failed")]
  Recursive(#[source] Box<Self>),
}

#[derive(Debug, Error, PartialEq, Eq)]
#[error(transparent)]
struct Transparent<T: Debug + 'static>(Box<Operation<Self, T>>);

#[derive(Debug, Error, PartialEq, Eq)]
#[error("struct: {source}")]
struct Formatted<T: Debug + 'static> {
  source: Box<Operation<Self, T>>,
}

fn source_of<S: StdError + 'static>(error: &impl StdError) -> Option<&S> {
  error.source()?.downcast_ref()
}

#[test]
fn transparent_conversion_delegates_the_concrete_source() {
  let error = Recursive::from(Box::new(Operation::Load {
    source:    Recursive::Leaf("inner"),
    workspace: "outer",
  }));
  assert_eq!(error.to_string(), "load failed");
  assert_eq!(source_of(&error), Some(&Recursive::Leaf("inner")));
  let terminal = Recursive::from(Box::new(Operation::Complete("complete")));
  assert_eq!(terminal.to_string(), "leaf \"complete\"");
  assert!(terminal.source().is_none());
}

#[test]
fn explicit_source_preserves_intermediate_errors() -> Result<(), &'static str> {
  type Failure = Recursive<&'static str>;
  let error = Recursive::Recursive(Box::new(Recursive::Forward(Box::new(Operation::Load {
    source:    Recursive::Leaf("inner"),
    workspace: "outer",
  }))));
  assert_eq!(error.to_string(), "recursive operation failed");
  let forwarded = source_of::<Box<Failure>>(&error).ok_or("missing recursive error")?;
  assert_eq!(forwarded.to_string(), "forward: load failed");
  let operation = source_of::<Box<Operation<Failure, &'static str>>>(forwarded.as_ref()).ok_or("missing operation")?;
  assert_eq!(operation.as_ref(), &Operation::Load {
    source:    Recursive::Leaf("inner"),
    workspace: "outer",
  });
  let leaf = source_of::<Failure>(operation.as_ref()).ok_or("missing leaf")?;
  assert_eq!(leaf, &Recursive::Leaf("inner"));
  assert!(leaf.source().is_none());
  Ok(())
}

#[test]
fn transparent_and_formatted_structs_keep_distinct_source_behavior() {
  let inner = Transparent(Box::new(Operation::Complete("inner")));
  assert_eq!(inner.to_string(), "leaf \"inner\"");
  assert!(inner.source().is_none());
  let nested = Transparent(Box::new(Operation::Load {
    source:    inner,
    workspace: "outer",
  }));
  assert_eq!(nested.to_string(), "load failed");
  assert_eq!(source_of(&nested), Some(&Transparent(Box::new(Operation::Complete("inner")))));

  let formatted = Formatted {
    source: Box::new(Operation::Complete("complete")),
  };
  assert_eq!(formatted.to_string(), "struct: leaf \"complete\"");
  assert_eq!(source_of(&formatted), Some(&formatted.source));
}
