use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{DeriveInput, Ident, Lit, LitStr, Type};

enum Source {
    Query,
    Header,
}

struct FieldOptions {
    source: Source,
    name: Option<String>,
    default: Option<String>,
}

pub fn expand(input: &DeriveInput) -> syn::Result<TokenStream> {
    let fields = crate::named_fields(input, "Request")?;
    let ident = &input.ident;
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();

    let mut reads = Vec::new();
    let mut names = Vec::new();
    for field in &fields {
        let field_ident = field.ident.as_ref().expect("named field");
        let options = parse_options(field, field_ident)?;
        let field_name = field_ident.to_string();

        let key = options.name.unwrap_or_else(|| match options.source {
            Source::Query => field_name.clone(),
            Source::Header => field_name.replace('_', "-"),
        });
        let lookup = match options.source {
            Source::Query => quote!(::revo::__private::query(ctx, #key)),
            Source::Header => quote!(::revo::__private::header(ctx, #key)),
        };
        let raw = match options.default {
            Some(default) => quote!(#lookup.or_else(|| ::core::option::Option::Some(#default.to_owned()))),
            None => lookup,
        };
        let parse = match option_inner(&field.ty) {
            Some(inner) => quote!(::revo::__private::optional::<#inner>(#raw, #field_name, &mut errors)),
            None => {
                let ty = &field.ty;
                quote!(::revo::__private::required::<#ty>(#raw, #field_name, &mut errors))
            }
        };

        let var = format_ident!("__{}", field_ident);
        reads.push(quote!(let #var = #parse;));
        names.push((field_ident.clone(), var));
    }

    let vars = names.iter().map(|(_, var)| var);
    let somes = names.iter().map(|(_, var)| quote!(::core::option::Option::Some(#var)));
    let assigns = names.iter().map(|(field, var)| quote!(#field: #var));

    Ok(quote! {
        impl #impl_generics ::revo::Request for #ident #type_generics #where_clause {
            fn from_context(
                ctx: &::revo::Context,
            ) -> ::core::result::Result<Self, ::revo::ValidationErrors> {
                let mut errors = ::revo::ValidationErrors::new();
                #(#reads)*
                match (#(#vars,)*) {
                    (#(#somes,)*) => ::core::result::Result::Ok(Self { #(#assigns,)* }),
                    _ => ::core::result::Result::Err(errors),
                }
            }
        }
    })
}

fn parse_options(field: &syn::Field, field_ident: &Ident) -> syn::Result<FieldOptions> {
    let mut source = None;
    let mut name = None;
    let mut default = None;

    for attr in field.attrs.iter().filter(|a| a.path().is_ident("request")) {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("from") {
                let ident: Ident = meta.value()?.parse()?;
                source = Some(match ident.to_string().as_str() {
                    "Query" => Source::Query,
                    "Header" => Source::Header,
                    _ => return Err(syn::Error::new_spanned(ident, "expected `Query` or `Header`")),
                });
            } else if meta.path.is_ident("name") {
                let lit: LitStr = meta.value()?.parse()?;
                name = Some(lit.value());
            } else if meta.path.is_ident("default") {
                default = Some(literal_text(meta.value()?.parse()?)?);
            } else {
                return Err(meta.error("expected `from`, `name` or `default`"));
            }
            Ok(())
        })?;
    }

    let source = source.ok_or_else(|| {
        syn::Error::new_spanned(
            field_ident,
            "missing `#[request(from = ...)]`: where should this field come from? (`Query` or `Header`)",
        )
    })?;
    Ok(FieldOptions { source, name, default })
}

/// The text a default literal stands for, parsed at runtime like a request value.
fn literal_text(lit: Lit) -> syn::Result<String> {
    match &lit {
        Lit::Str(s) => Ok(s.value()),
        Lit::Int(i) => Ok(i.base10_digits().to_owned()),
        Lit::Float(f) => Ok(f.base10_digits().to_owned()),
        Lit::Bool(b) => Ok(b.value.to_string()),
        _ => Err(syn::Error::new_spanned(lit, "expected a string, number or bool")),
    }
}

/// `T` if the type is written as `Option<T>`.
fn option_inner(ty: &Type) -> Option<&Type> {
    let Type::Path(path) = ty else { return None };
    let segment = path.path.segments.last()?;
    if segment.ident != "Option" {
        return None;
    }
    let syn::PathArguments::AngleBracketed(args) = &segment.arguments else { return None };
    match args.args.first()? {
        syn::GenericArgument::Type(inner) => Some(inner),
        _ => None,
    }
}
