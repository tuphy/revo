//! Derive macros for revo. Use them through the `revo` crate, not directly.

mod request;
mod validate;

use proc_macro::TokenStream;
use syn::{DeriveInput, parse_macro_input};

/// Implements `revo::Request`. See its documentation for the field options.
#[proc_macro_derive(Request, attributes(request))]
pub fn derive_request(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    request::expand(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `revo::Validate`. See its documentation for the rules.
#[proc_macro_derive(Validate, attributes(validate))]
pub fn derive_validate(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    validate::expand(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// The named fields of a struct, or an error pointing at what was given instead.
fn named_fields(input: &DeriveInput, derive: &str) -> syn::Result<Vec<syn::Field>> {
    match &input.data {
        syn::Data::Struct(syn::DataStruct {
            fields: syn::Fields::Named(fields),
            ..
        }) => Ok(fields.named.iter().cloned().collect()),
        _ => Err(syn::Error::new_spanned(
            &input.ident,
            format!("#[derive({derive})] only supports structs with named fields"),
        )),
    }
}
