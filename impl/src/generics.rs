use std::collections::BTreeMap as Map;
use std::collections::BTreeSet as Set;
use std::collections::btree_map::Entry;

use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::Generics;
use syn::Ident;
use syn::Token;
use syn::Type;
use syn::TypePath;
use syn::WhereClause;
use syn::parse_quote;
use syn::punctuated::Punctuated;
use syn::visit::Visit;
use syn::visit::{
  self,
};

pub struct ParamsInScope<'a> {
  names: Set<&'a Ident>,
}

impl<'a> ParamsInScope<'a> {
  pub fn new(generics: &'a Generics) -> Self {
    ParamsInScope {
      names: generics.type_params().map(|param| &param.ident).collect(),
    }
  }

  pub fn needs_inferred_bounds(&self, ty: &Type) -> bool {
    let mut parameters = TypeParameters {
      scope:     self,
      generic:   false,
      recursive: false,
    };
    parameters.visit_type(ty);
    parameters.generic && !parameters.recursive
  }
}

// A whole-field predicate containing Self can depend on the very Error
// or Display impl being derived. Scan past the first generic argument.
struct TypeParameters<'scope, 'generics> {
  scope:     &'scope ParamsInScope<'generics>,
  generic:   bool,
  recursive: bool,
}

impl<'ast> Visit<'ast> for TypeParameters<'_, '_> {
  fn visit_type_path(&mut self, ty: &'ast TypePath) {
    if ty.qself.is_none()
      && let Some(front) = ty.path.segments.first()
    {
      self.generic |= front.arguments.is_none() && self.scope.names.contains(&front.ident);
      self.recursive |= front.ident == "Self";
    }
    visit::visit_type_path(self, ty);
  }
}

pub struct InferredBounds {
  bounds: Map<String, (Set<String>, Punctuated<TokenStream, Token![+]>)>,
  order:  Vec<TokenStream>,
}

impl InferredBounds {
  pub fn new() -> Self {
    InferredBounds {
      bounds: Map::new(),
      order:  Vec::new(),
    }
  }

  pub fn insert(&mut self, ty: impl ToTokens, bound: impl ToTokens) {
    let ty = ty.to_token_stream();
    let bound = bound.to_token_stream();
    let entry = self.bounds.entry(ty.to_string());
    if let Entry::Vacant(_) = entry {
      self.order.push(ty);
    }
    let (set, tokens) = entry.or_default();
    if set.insert(bound.to_string()) {
      tokens.push(bound);
    }
  }

  pub fn augment_where_clause(&self, generics: &Generics) -> WhereClause {
    let mut generics = generics.clone();
    let where_clause = generics.make_where_clause();
    for ty in &self.order {
      let (_set, bounds) = &self.bounds[&ty.to_string()];
      where_clause.predicates.push(parse_quote!(#ty: #bounds));
    }
    generics.where_clause.unwrap()
  }
}

#[cfg(test)]
mod tests {
  use syn::Generics;
  use syn::Type;
  use syn::parse_quote;

  use super::ParamsInScope;

  #[test]
  fn inferred_bounds_follow_the_entire_field_type() -> syn::Result<()> {
    let generics: Generics = parse_quote!(<T>);
    let scope = ParamsInScope::new(&generics);
    for (field, expected) in [
      ("T", true),
      ("Box<T>", true),
      ("(T, u8)", true),
      ("&'static T", true),
      ("<T as Associated>::Output", true),
      ("Box<u8>", false),
      ("Pair<Self, T>", false),
      ("Pair<T, (Self,)>", false),
      ("Pair<T, &'static Self>", false),
      ("Pair<T, <Self as Associated>::Output>", false),
      ("Pair<T, fn() -> Self>", false),
    ] {
      let ty = syn::parse_str::<Type>(field)?;
      assert_eq!(scope.needs_inferred_bounds(&ty), expected, "{field}");
    }
    Ok(())
  }
}
