//! `#[derive(Choice)]` — generates a `verdict::Choice` impl from `#[verdict(...)]`
//! attributes on a fieldless enum.
//!
//! ```ignore
//! #[derive(Choice)]
//! #[verdict(instructions = "Which team should handle this ticket?")]
//! enum Department {
//!     #[verdict("Payment, invoice, refund, or subscription issues")]
//!     Billing,
//!     #[verdict("Bugs, errors, or integration problems")]
//!     Technical,
//! }
//! ```
//!
//! Only fieldless enum variants are supported — same constraint `s1-rs`, the
//! pattern this mirrors (a typed N-way choice), imposes, and the constraint
//! `autofold`'s class-index model already assumes (a variant IS a
//! class index, nothing else to carry).

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields, Lit, Meta};

#[proc_macro_derive(Choice, attributes(verdict))]
pub fn derive_choice(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    let instructions = struct_instructions(&input).unwrap_or_else(|| {
        panic!("#[derive(Choice)] on `{name}` needs #[verdict(instructions = \"...\")] on the enum itself")
    });

    let Data::Enum(data) = &input.data else {
        panic!("#[derive(Choice)] only supports enums, not `{name}`");
    };

    let mut variant_idents = Vec::new();
    let mut variant_labels = Vec::new();
    let mut variant_descriptions = Vec::new();

    for variant in &data.variants {
        if !matches!(variant.fields, Fields::Unit) {
            panic!(
                "#[derive(Choice)] variant `{}::{}` must be fieldless — a Choice variant is a class label, it does not carry data",
                name, variant.ident
            );
        }
        let description = variant_description(variant).unwrap_or_else(|| {
            panic!(
                "#[derive(Choice)] variant `{}::{}` needs #[verdict(\"description\")]",
                name, variant.ident
            )
        });
        variant_idents.push(variant.ident.clone());
        variant_labels.push(variant.ident.to_string());
        variant_descriptions.push(description);
    }

    let n = variant_idents.len();
    if n < 2 {
        panic!(
            "#[derive(Choice)] on `{name}` needs at least 2 variants — one variant is not a choice"
        );
    }

    let indices = 0usize..n;
    let indices2 = 0usize..n;

    let expanded = quote! {
        impl ::verdict::Choice for #name {
            const INSTRUCTIONS: &'static str = #instructions;

            fn variants() -> &'static [(&'static str, &'static str)] {
                &[ #( (#variant_labels, #variant_descriptions) ),* ]
            }

            fn class_index(&self) -> usize {
                match self {
                    #( #name::#variant_idents => #indices, )*
                }
            }

            fn from_class_index(idx: usize) -> ::core::option::Option<Self> {
                match idx {
                    #( #indices2 => ::core::option::Option::Some(#name::#variant_idents), )*
                    _ => ::core::option::Option::None,
                }
            }
        }
    };

    TokenStream::from(expanded)
}

fn struct_instructions(input: &DeriveInput) -> Option<String> {
    for attr in &input.attrs {
        if !attr.path().is_ident("verdict") {
            continue;
        }
        if let Meta::List(list) = &attr.meta {
            let parsed: syn::Result<syn::MetaNameValue> = syn::parse2(list.tokens.clone());
            if let Ok(nv) = parsed {
                if nv.path.is_ident("instructions") {
                    if let syn::Expr::Lit(syn::ExprLit {
                        lit: Lit::Str(s), ..
                    }) = nv.value
                    {
                        return Some(s.value());
                    }
                }
            }
        }
    }
    None
}

fn variant_description(variant: &syn::Variant) -> Option<String> {
    for attr in &variant.attrs {
        if !attr.path().is_ident("verdict") {
            continue;
        }
        if let Meta::List(list) = &attr.meta {
            let parsed: syn::Result<Lit> = syn::parse2(list.tokens.clone());
            if let Ok(Lit::Str(s)) = parsed {
                return Some(s.value());
            }
        }
    }
    None
}
