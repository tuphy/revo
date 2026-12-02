use proc_macro2::TokenStream;
use quote::quote;
use syn::{DeriveInput, Expr};

pub fn expand(input: &DeriveInput) -> syn::Result<TokenStream> {
    let fields = crate::named_fields(input, "Validate")?;
    let ident = &input.ident;
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();

    let mut checks = Vec::new();
    for field in &fields {
        let field_ident = field.ident.as_ref().expect("named field");
        let field_name = field_ident.to_string();

        for attr in field.attrs.iter().filter(|a| a.path().is_ident("validate")) {
            attr.parse_nested_meta(|meta| {
                let check = if meta.path.is_ident("min") {
                    quote!(check_min)
                } else if meta.path.is_ident("max") {
                    quote!(check_max)
                } else {
                    return Err(meta.error("expected `min` or `max`"));
                };
                let bound: Expr = meta.value()?.parse()?;
                checks.push(quote! {
                    ::revo::__private::#check(&self.#field_ident, (#bound) as f64, #field_name, &mut errors);
                });
                Ok(())
            })?;
        }
    }

    Ok(quote! {
        impl #impl_generics ::revo::Validate for #ident #type_generics #where_clause {
            fn validate(&self) -> ::core::result::Result<(), ::revo::ValidationErrors> {
                let mut errors = ::revo::ValidationErrors::new();
                #(#checks)*
                errors.into_result()
            }
        }
    })
}
