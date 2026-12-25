//! Internal owner of parsed error declarations and their generated standard contracts.

/// Borrowed error declarations and field structure.
mod ast;
/// Error attributes and formatting contracts.
mod attr;
/// Emit source, display, conversion, and provider implementations.
mod expand;
/// Preserve primary diagnostics after an invalid declaration.
mod fallback;
/// Interpret format shorthand and retain opaque expressions.
mod fmt;
/// Infer complete non-recursive field predicates.
mod generics;
/// Select concrete sources, conversions, and backtraces.
mod prop;
/// Preserve identifier hygiene and raw field spelling.
mod unraw;
/// Validate complete declarations before trait emission.
mod valid;

impl crate::ErrorExpansion for syn::DeriveInput {
  fn expand_error(&self) -> proc_macro2::TokenStream {
    match expand::try_expand(self) {
      Ok(expanded) => expanded,
      Err(error) => fallback::expand(self, &error),
    }
  }
}

/// Native declaration and expansion evidence for validation, diagnostics, and fallback bounds.
#[cfg(test)]
mod tests {
  use std::fmt;

  use proc_macro2::Delimiter;
  use proc_macro2::Group;
  use proc_macro2::TokenStream;
  use quote::quote;
  use strict_test_support::PredicateFailure;
  use strict_test_support::ensure_that;
  use syn::DeriveInput;
  use syn::File;
  use syn::Item;
  use syn::ItemImpl;
  use syn::LitStr;
  use syn::WhereClause;

  /// One complete original input and every native operation outcome used by its assertion.
  struct ExpansionObservation {
    /// Original declaration tokens remain available when their parser rejects them.
    fixture:     TokenStream,
    /// Exact primary diagnostic, or absence for a supported declaration.
    expected:    Option<&'static str>,
    /// Original parsed declaration and its native parsing failure.
    declaration: syn::Result<DeriveInput>,
    /// Complete emitted tokens remain intact when generated syntax cannot be parsed.
    emitted:     syn::Result<TokenStream>,
    /// Complete parsed implementations or native generated-syntax failure.
    parsed:      syn::Result<File>,
    /// Original compiler-diagnostic literals and their native parsing outcomes.
    diagnostics: Vec<syn::Result<LitStr>>,
  }

  impl fmt::Debug for ExpansionObservation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
      formatter
        .debug_struct("ExpansionObservation")
        .field("fixture", &self.fixture)
        .field("expected", &self.expected)
        .field("declaration", &self.declaration)
        .field("emitted", &self.emitted)
        .field("parsed", &self.parsed)
        .field("diagnostics", &self.diagnostics)
        .finish()
    }
  }

  /// Decode only native compile-error arguments without rendering or matching generated source.
  #[allow(
    clippy::single_call_fn,
    reason = "compiler-diagnostic literal decoding is separate from retaining the entire expansion and its parser failures"
  )]
  fn diagnostic_literals(file: &File) -> Vec<syn::Result<LitStr>> {
    file
      .items
      .iter()
      .filter_map(|item| {
        let Item::Macro(ref invocation) = *item else {
          return None;
        };
        invocation
          .mac
          .path
          .segments
          .last()
          .filter(|segment| segment.ident == "compile_error")
          .map(|_| syn::parse2::<LitStr>(invocation.mac.tokens.clone()))
      })
      .collect()
  }

  /// Preserve every original predicate in both standard implementations, including fallback.
  #[allow(
    clippy::single_call_fn,
    reason = "user-authored where predicates are a distinct contract shared by valid and rejected generic declarations"
  )]
  fn original_bounds_remain(declaration: &DeriveInput, implementations: &[&ItemImpl]) -> bool {
    let Some(original) = declaration.generics.where_clause.as_ref() else {
      return true;
    };
    implementations.iter().all(|implementation| {
      let Some(generated) = implementation.generics.where_clause.as_ref() else {
        return false;
      };
      original
        .predicates
        .iter()
        .all(|predicate| generated.predicates.iter().any(|actual| actual == predicate))
    })
  }

  /// Preserve declaration order while separating generated implementations from diagnostics.
  fn generated_impls(file: &File) -> impl Iterator<Item = &ItemImpl> {
    file.items.iter().filter_map(|item| {
      if let Item::Impl(ref implementation) = *item {
        Some(implementation)
      } else {
        None
      }
    })
  }

  /// Inspect primary diagnostics and original bounds while retaining every complete subject.
  #[allow(
    clippy::single_call_fn,
    reason = "declaration acceptance and diagnostic-preserving fallback share one native expansion assertion boundary"
  )]
  fn expansion_follows_contract(observed: &ExpansionObservation) -> bool {
    let (Ok(declaration), Ok(file)) = (observed.declaration.as_ref(), observed.parsed.as_ref()) else {
      return false;
    };
    let diagnostic_matches = match (observed.expected, observed.diagnostics.as_slice()) {
      (None, &[]) => true,
      (Some(expected), &[Ok(ref message)]) => message.value() == expected,
      (None | Some(_), _) => false,
    };
    let implementations = generated_impls(file).collect::<Vec<_>>();
    diagnostic_matches && implementations.len() == 2 && original_bounds_remain(declaration, &implementations)
  }

  /// Run the real derive boundary and retain all native inputs, expansions, and parser results.
  ///
  /// # Errors
  /// Returns the complete batch when acceptance, diagnostics, generated syntax, or bounds differ.
  fn ensure_expansions(
    cases: &[(TokenStream, Option<&'static str>)],
  ) -> Result<Vec<ExpansionObservation>, PredicateFailure<Vec<ExpansionObservation>>> {
    let observations = cases
      .iter()
      .map(|&(ref fixture, expected)| {
        let declaration = syn::parse2::<DeriveInput>(fixture.clone());
        let emitted = declaration
          .as_ref()
          .map_err(Clone::clone)
          .map(crate::ErrorExpansion::expand_error);
        let parsed = emitted
          .as_ref()
          .map_err(Clone::clone)
          .and_then(|tokens| syn::parse2::<File>(tokens.clone()));
        let diagnostics = parsed.as_ref().map_or_default(diagnostic_literals);
        ExpansionObservation {
          fixture: fixture.clone(),
          expected,
          declaration,
          emitted,
          parsed,
          diagnostics,
        }
      })
      .collect::<Vec<_>>();
    ensure_that(
      observations,
      "derivation preserves native diagnostics, valid implementations, and original bounds",
      |batch| batch.iter().all(expansion_follows_contract),
    )
  }

  /// Source inference merges the trait and lifetime independently in both variant orders.
  #[test]
  fn shared_sources_infer_each_bound_once() -> Result<(), PredicateFailure<Vec<ExpansionObservation>>> {
    let observed = ensure_expansions(&[(
      quote! {
        enum Failure<E, F, G> {
          #[error(transparent)]
          Forward(E),
          #[error("optional")]
          Optional(#[source] Option<E>),
          #[error("explicit")]
          Explicit(#[source] F),
          #[error(transparent)]
          Delegate(F),
          #[error(transparent)]
          Borrowed(G),
        }
      },
      None,
    )])?;
    let expected = syn::parse2::<WhereClause>(quote! {
      where E: ::thiserror::__private::Error + 'static,
            F: ::thiserror::__private::Error + 'static,
            G: ::thiserror::__private::Error,
            Self: ::core::fmt::Debug + ::core::fmt::Display
    });
    ensure_that(
      observed,
      "each source type has one predicate and only exposed sources require a static lifetime",
      |batch| {
        let Some(file) = batch.first().and_then(|observation| observation.parsed.as_ref().ok()) else {
          return false;
        };
        let clause = generated_impls(file).find_map(|implementation| {
          let path = &implementation.trait_.as_ref()?.0;
          (path.segments.last()?.ident == "Error").then_some(implementation.generics.where_clause.as_ref()?)
        });
        expected.as_ref().is_ok_and(|predicate| clause == Some(predicate))
      },
    )
    .map(drop)
  }

  /// Invalid container attributes preserve diagnostics and original generic predicates.
  #[test]
  fn rejected_containers_preserve_diagnostics_and_bounds() -> Result<(), PredicateFailure<Vec<ExpansionObservation>>> {
    ensure_expansions(&[
      (quote!(union Example { field: u8 }), Some("union as errors are not supported")),
      (
        quote!(
          #[error(transparent)]
          struct Example;
        ),
        Some("#[error(transparent)] requires exactly one field"),
      ),
      (
        quote!(
          #[error(transparent)]
          struct Example<T>
          where
            T: ::core::fmt::Debug,
          {
            first:  T,
            second: T,
          }
        ),
        Some("#[error(transparent)] requires exactly one field"),
      ),
      (
        quote!(
          #[error(transparent)]
          struct Example(#[source] Cause);
        ),
        Some("transparent error struct can't contain #[source]"),
      ),
      (
        quote!(
          #[error(fmt = formatter)]
          struct Example;
        ),
        Some("#[error(fmt = ...)] is only supported in enums; for a struct, handwrite your own Display impl"),
      ),
    ])
    .map(drop)
  }

  /// Field-owned attributes are rejected on containers and when repeated on one or several fields.
  #[test]
  fn field_attributes_preserve_placement_and_uniqueness() -> Result<(), PredicateFailure<Vec<ExpansionObservation>>> {
    let cases = [
      (
        quote!(from),
        "not expected here; the #[from] attribute belongs on a specific field",
        "duplicate #[from] attribute",
      ),
      (
        quote!(source),
        "not expected here; the #[source] attribute belongs on a specific field",
        "duplicate #[source] attribute",
      ),
      (
        quote!(backtrace),
        "not expected here; the #[backtrace] attribute belongs on a specific field",
        "duplicate #[backtrace] attribute",
      ),
    ]
    .into_iter()
    .flat_map(|(attribute, misplaced, repeated)| {
      [
        (quote!(#[#attribute] struct Example;), Some(misplaced)),
        (quote!(struct Example { #[#attribute] #[#attribute] field: Cause }), Some(repeated)),
        (
          quote!(struct Example { #[#attribute] first: Cause, #[#attribute] second: OtherCause }),
          Some(repeated),
        ),
      ]
    })
    .collect::<Vec<_>>();
    ensure_expansions(&cases).map(drop)
  }

  /// Conflicting display forms and incomplete variants retain their specific diagnostics.
  #[test]
  fn rejected_display_contracts_preserve_diagnostics() -> Result<(), PredicateFailure<Vec<ExpansionObservation>>> {
    ensure_expansions(&[
      (
        quote!(
          #[error(transparent)]
          #[error("message")]
          struct Example(Cause);
        ),
        Some("cannot have both #[error(transparent)] and a display attribute"),
      ),
      (
        quote!(
          #[error(transparent)]
          #[error(fmt = formatter)]
          enum Example {
            Failure(Cause),
          }
        ),
        Some("cannot have both #[error(transparent)] and #[error(fmt = ...)]"),
      ),
      (
        quote!(
          #[error("message")]
          #[error(fmt = formatter)]
          enum Example {
            Failure,
          }
        ),
        Some("cannot have both #[error(fmt = ...)] and a format arguments attribute"),
      ),
      (
        quote!(
          enum Example {
            #[error("message")]
            First,
            Second,
          }
        ),
        Some("missing #[error(\"...\")] display attribute"),
      ),
      (
        quote!(
          enum Example {
            #[error(transparent)]
            Failure,
          }
        ),
        Some("#[error(transparent)] requires exactly one field"),
      ),
      (
        quote!(
          enum Example {
            #[error(transparent)]
            Failure(#[source] Cause),
          }
        ),
        Some("transparent variant can't contain #[source]"),
      ),
      (
        quote!(
          #[error("{self}")]
          struct Example;
        ),
        Some("displaying self recursively is not supported; use a field or a Debug format"),
      ),
    ])
    .map(drop)
  }

  /// Display attributes remain scoped to declarations and variants rather than fields.
  #[test]
  fn misplaced_field_formatting_preserves_diagnostics() -> Result<(), PredicateFailure<Vec<ExpansionObservation>>> {
    ensure_expansions(&[
      (
        quote!(
          struct Example {
            #[error("message")]
            field: u8,
          }
        ),
        Some("not expected here; the #[error(...)] attribute belongs on top of a struct or an enum variant"),
      ),
      (
        quote!(
          struct Example {
            #[error(fmt = formatter)]
            field: u8,
          }
        ),
        Some("not expected here; the #[error(...)] attribute belongs on top of a struct or an enum variant"),
      ),
      (
        quote!(
          struct Example {
            #[error(transparent)]
            field: Cause,
          }
        ),
        Some("#[error(transparent)] needs to go outside the enum or struct, not on an individual field"),
      ),
    ])
    .map(drop)
  }

  /// Positional arguments cannot compete with numbered fields in tuple declarations.
  #[test]
  fn ambiguous_tuple_arguments_preserve_diagnostics() -> Result<(), PredicateFailure<Vec<ExpansionObservation>>> {
    ensure_expansions(&[
      (
        quote!(
          #[error("{0}", 42)]
          struct Example(Cause);
        ),
        Some("ambiguous reference to positional arguments by number in a tuple struct; change this to a named argument"),
      ),
      (
        quote!(
          enum Example {
            #[error("{0}", 42)]
            Failure(Cause),
          }
        ),
        Some("ambiguous reference to positional arguments by number in a tuple variant; change this to a named argument"),
      ),
    ])
    .map(drop)
  }

  /// Invalid source, conversion, and lifetime relationships remain rejected.
  #[test]
  fn rejected_field_relationships_preserve_diagnostics() -> Result<(), PredicateFailure<Vec<ExpansionObservation>>> {
    ensure_expansions(&[
      (
        quote!(
          struct Example {
            #[from]
            first:  Cause,
            #[source]
            second: OtherCause,
          }
        ),
        Some("#[from] is only supported on the source field, not any other field"),
      ),
      (
        quote!(
          struct Example {
            #[from]
            source:  Cause,
            context: u8,
          }
        ),
        Some("deriving From requires no fields other than source and backtrace"),
      ),
      (
        quote!(
          struct Example<'a> {
            #[source]
            source: &'a Cause,
          }
        ),
        Some(
          "non-static lifetimes are not allowed in the source of an error, because std::error::Error requires the source is dyn Error + \
           'static",
        ),
      ),
      (
        quote!(
          struct Example<'a> {
            #[source]
            source: Cause<'a>,
          }
        ),
        Some(
          "non-static lifetimes are not allowed in the source of an error, because std::error::Error requires the source is dyn Error + \
           'static",
        ),
      ),
    ])
    .map(drop)
  }

  /// Repeated display, transparent, and formatter attributes remain rejected by their parser.
  #[test]
  fn duplicate_error_attributes_preserve_diagnostics() -> Result<(), PredicateFailure<Vec<ExpansionObservation>>> {
    ensure_expansions(&[
      (
        quote!(
          #[error(transparent)]
          #[error(transparent)]
          struct Example(Cause);
        ),
        Some("duplicate #[error(transparent)] attribute"),
      ),
      (
        quote!(
          #[error(fmt = formatter)]
          #[error(fmt = other)]
          enum Example {
            Failure,
          }
        ),
        Some("duplicate #[error(fmt = ...)] attribute"),
      ),
      (
        quote!(
          #[error("first")]
          #[error("second")]
          struct Example;
        ),
        Some("only one #[error(...)] attribute is allowed"),
      ),
    ])
    .map(drop)
  }

  /// Supported display and borrowed-generic declarations retain valid standard implementations.
  #[test]
  fn supported_declarations_preserve_native_formatting_and_bounds() -> Result<(), PredicateFailure<Vec<ExpansionObservation>>> {
    let trailing_comma = <syn::Token![,]>::default();
    let message_with_comma = quote!("literal" #trailing_comma);
    ensure_expansions(&[
      (
        quote!(
          #[error(#message_with_comma)]
          struct Example;
        ),
        None,
      ),
      (
        quote!(
          #[error("literal")]
          struct Example;
        ),
        None,
      ),
      (
        quote!(
          #[error("{field:?}")]
          struct Example<T>
          where
            T: ::core::fmt::Debug,
          {
            field: T,
          }
        ),
        None,
      ),
      (
        quote!(
          #[error("{field:o} {field:x} {field:X} {field:b} {field:e} {field:E}")]
          struct Example<T> {
            field: T,
          }
        ),
        None,
      ),
      (
        quote!(
          #[error("{field:p} {field:p}")]
          struct Example<T> {
            field: T,
          }
        ),
        None,
      ),
      (
        quote!(
          #[error("{field} {field}")]
          struct Example {
            field: Cause,
          }
        ),
        None,
      ),
      (
        quote!(
          #[error(fmt = formatter)]
          enum Example {
            Failure,
          }
        ),
        None,
      ),
    ])
    .map(drop)
  }

  /// Static source borrows and attributes belonging to other derives keep their valid contracts.
  #[test]
  fn static_borrows_and_foreign_attributes_remain_supported() -> Result<(), PredicateFailure<Vec<ExpansionObservation>>> {
    ensure_expansions(&[
      (
        quote!(
          #[error(transparent)]
          struct Example(&'static Cause);
        ),
        None,
      ),
      (
        quote!(
          #[error("message")]
          struct Example {
            #[from(other)]
            field: Cause,
          }
        ),
        None,
      ),
      (
        quote!(
          #[error("message")]
          struct Example {
            #[from = "other"]
            field: Cause,
          }
        ),
        None,
      ),
    ])
    .map(drop)
  }

  /// Field shorthand is recognized after operators, inside delimiters, and beside range syntax.
  #[test]
  fn nested_expression_positions_accept_field_shorthand() -> Result<(), PredicateFailure<Vec<ExpansionObservation>>> {
    let captured = Group::new(Delimiter::None, quote!(1 + 1));
    ensure_expansions(&[
      (
        quote!(
          #[error("{}", if *.short { .first } else { .second })]
          struct Example {
            short:  bool,
            first:  u8,
            second: u8,
          }
        ),
        None,
      ),
      (
        quote!(
          #[error("{:?}", &.values[..2])]
          struct Example {
            values: [u8; 3],
          }
        ),
        None,
      ),
      (
        quote!(
          #[error("{:?}", [.0, .1])]
          struct Example(u8, u8);
        ),
        None,
      ),
      (
        quote!(
          #[error("{}", #captured)]
          struct Example;
        ),
        None,
      ),
    ])
    .map(drop)
  }

  /// Messages the derive cannot interpret still emit both implementations for the compiler to
  /// diagnose.
  #[test]
  fn malformed_messages_remain_for_the_compiler() -> Result<(), PredicateFailure<Vec<ExpansionObservation>>> {
    let cases = ["{", "{field", "{99999999999}", "{r#field}", "{_}"].map(|message| {
      (
        quote!(
          #[error(#message)]
          struct Example {
            field: u8,
          }
        ),
        None,
      )
    });
    ensure_expansions(&cases).map(drop)
  }

  /// Padding, colliding argument names, and opaque argument syntax retain valid implementations.
  #[test]
  fn explicit_arguments_keep_precedence_over_generated_names() -> Result<(), PredicateFailure<Vec<ExpansionObservation>>> {
    ensure_expansions(&[
      (
        quote!(
          #[error("{field:>5}")]
          struct Example {
            field: u8,
          }
        ),
        None,
      ),
      (
        quote!(
          #[error("{field} {display_argument_field}", display_argument_field = 1)]
          struct Example {
            field: u8,
          }
        ),
        None,
      ),
      (
        quote!(
          #[error("{field}" .opaque, field = 1)]
          struct Example {
            field: u8,
          }
        ),
        None,
      ),
    ])
    .map(drop)
  }

  /// An automatically recognized enum backtrace remains independent of its variant's source.
  #[test]
  fn enum_backtraces_remain_independent_of_sources() -> Result<(), PredicateFailure<Vec<ExpansionObservation>>> {
    ensure_expansions(&[(
      quote!(
        enum Example {
          #[error("message")]
          Failure { source: Cause, backtrace: Backtrace },
        }
      ),
      None,
    )])
    .map(drop)
  }

  /// Explicit named expressions and chained tuple shorthand retain valid native argument syntax.
  #[test]
  fn explicit_arguments_and_tuple_members_remain_supported() -> Result<(), PredicateFailure<Vec<ExpansionObservation>>> {
    ensure_expansions(&[
      (
        quote!(
          #[error("{external}", external = .field.len())]
          struct Example {
            field: String,
          }
        ),
        None,
      ),
      (
        quote!(
          #[error("{value}", value = .0.0)]
          struct Example((u8, u8));
        ),
        None,
      ),
    ])
    .map(drop)
  }
}
