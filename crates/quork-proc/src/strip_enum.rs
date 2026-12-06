use manyhow::{bail, emit, Emitter, Result};
use proc_macro2::{Ident, Span, TokenStream};
use quote::{quote, ToTokens};
use syn::{spanned::Spanned, DeriveInput, Meta, MetaList, MetaNameValue, Variant, Visibility};

fn ignore_variant(variant: &Variant) -> Result<bool> {
    let mut emitter = Emitter::new();

    let ignored = variant.attrs.iter().any(|attr| match attr.meta {
        syn::Meta::List(ref list) if list.path.is_ident("stripped") => {
            let mut ignored = false;

            let list_parser = syn::meta::parser(|meta| {
                if meta.path.is_ident("ignore") {
                    ignored = true;
                    Ok(())
                } else {
                    Err(meta.error("unsupported property"))
                }
            });

            if let Err(err) = list.parse_args_with(list_parser) {
                emit! {
                    emitter,
                    err.span(),
                    "Failed to parse attribute: {}", err;
                    help = "Only supported properties on enum variants are `ignore`"
                }
            }

            ignored
        }
        Meta::Path(ref path)
        | Meta::List(MetaList { ref path, .. })
        | Meta::NameValue(MetaNameValue { ref path, .. })
            if path.is_ident("stripped") =>
        {
            emit!(
                emitter,
                attr.span(),
                "Expected list-style (i.e #[stripped(...)]), found other style attribute macro"
            );
            false
        }
        _ => false,
    });

    emitter.into_result()?;

    Ok(ignored)
}

struct StrippedData {
    ident: Ident,
    variants: Vec<TokenStream>,
    meta: Vec<Meta>,
    vis: Visibility,
}

// struct MetaArgs {
//     meta: Vec<Expr>,
// }

// impl Parse for MetaArgs {
//     fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
//          input.peek3(token)
//     }
// }

pub fn strip_enum(ast: &DeriveInput) -> Result<TokenStream> {
    let data = &ast.data;
    let mut attrs = ast.attrs.clone();

    let mut emitter = Emitter::new();

    let info: StrippedData = match data {
        syn::Data::Enum(ref e) => {
            let variants = e
                .variants
                .iter()
                .filter_map(|variant| match ignore_variant(variant) {
                    Ok(true) => None,
                    Ok(false) => Some(variant.ident.to_token_stream()),
                    Err(err) => {
                        emitter += err;
                        None
                    }
                })
                .collect::<Vec<_>>();

            let default_ident = {
                let ident = ast.ident.clone();
                let span = ident.span();
                move || Ident::new(&format!("{ident}Stripped"), span)
            };

            let new_ident = if let Some(info_attr_pos) = attrs
                .iter()
                .position(|attr| attr.path().is_ident("stripped"))
            {
                let info_attr = attrs.remove(info_attr_pos);

                let mut new_ident: Option<Ident> = None;

                let ident_parser = syn::meta::parser(|meta| {
                    if meta.path.is_ident("ident") {
                        new_ident = Some(meta.value()?.parse()?);
                        Ok(())
                    } else {
                        Err(meta.error("unsupported property"))
                    }
                });

                if let Err(err) = info_attr.parse_args_with(ident_parser) {
                    bail! {
                        err.span(),
                        "Failed to parse attribute: {}", err;
                        help = "Only supported properties on enum definitions are `ident`"
                    }
                }

                new_ident.unwrap_or_else(default_ident)
            } else {
                default_ident()
            };

            let meta_list: Vec<syn::Meta> = attrs
                .iter()
                .filter(|attr| attr.path().is_ident("stripped_meta"))
                .flat_map(|meta_attr| if let Meta::List(meta_data) = &meta_attr.meta { match meta_data.parse_args::<syn::Meta>() {
                    Ok(meta) => vec![meta],
                    Err(err) => {
                        emit! {
                            emitter,
                            err.span(),
                            "Failed to parse specified metadata: {}", err;
                            help = "Make sure the provided arguments are in the form of Rust metadata. (i.e the tokens contained within `#[...]`)"
                        }
                        vec![]
                    }
                } } else {emit!(
                        emitter,
                        meta_attr.span(),
                        "Expected #[stripped_meta(...)]. Found other style attribute."
                    );
                vec![]})
                .collect();

            StrippedData {
                ident: new_ident,
                variants,
                meta: meta_list,
                vis: ast.vis.clone(),
            }
        }
        _ => bail!(Span::call_site(), "`Strip` can only be derived for enums"),
    };

    let StrippedData {
        ident,
        variants,
        meta,
        vis,
    } = info;

    emitter.into_result()?;

    Ok(quote! {
        #(#[#meta])*
        #vis enum #ident {
            #(#variants),*
        }
    })
}
