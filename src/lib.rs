use darling::{FromDeriveInput, FromVariant};
use quote::quote;
use syn::{DeriveInput, Generics, Ident, Visibility, parse_macro_input, spanned::Spanned};

#[derive(Debug, FromVariant)]
struct AsVariant {
    ident: Ident,
}

#[derive(Debug)]
struct AsVariants {
    variants: Vec<AsVariant>,
}

#[derive(Debug, FromDeriveInput)]
struct AsEnum {
    ident: Ident,
    generics: Generics,
    vis: Visibility,
    data: AsVariants,
}

impl TryFrom<&syn::Data> for AsVariants {
    type Error = darling::Error;

    fn try_from(data: &syn::Data) -> Result<Self, Self::Error> {
        let mut errors = darling::Error::accumulator();
        let syn::Data::Enum(variants) = data else {
            Err(syn::Error::new(
                match data {
                    syn::Data::Struct(data) => data.struct_token.span(),
                    syn::Data::Union(data) => data.union_token.span(),
                    _ => unreachable!(),
                },
                "expected `enum`",
            ))?
        };
        let variants = variants
            .variants
            .iter()
            .filter(|v| matches!(v.fields, syn::Fields::Unit))
            .filter_map(|variant| errors.handle(AsVariant::from_variant(variant)))
            .collect();
        errors.finish()?;
        Ok(Self { variants })
    }
}

#[proc_macro_derive(AsStatic)]
pub fn derive_as_static(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let output = try_derive(input).unwrap_or_else(syn::Error::into_compile_error);
    output.into()
}

fn try_derive(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let AsEnum {
        ident,
        generics,
        vis,
        data,
    } = AsEnum::from_derive_input(&input)?;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    let arms = data.variants.into_iter().map(|AsVariant { ident }| {
        quote! {
            Self::#ident => Some(&Self::#ident),
        }
    });
    let output = quote! {
        impl #impl_generics #ident #ty_generics #where_clause {
            #vis fn as_static(&self) -> ::core::option::Option<&'static Self> {
                match self {
                    #(#arms)*
                    _ => ::core::option::Option::None,
                }
            }
        }
    };
    Ok(output)
}
