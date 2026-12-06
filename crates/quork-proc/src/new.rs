use manyhow::{bail, Result};
use proc_macro2::{Span, TokenStream};
use syn::{Data, DeriveInput};

pub fn derive(ast: &DeriveInput) -> Result<TokenStream> {
    let name = &ast.ident;
    let fields = match &ast.data {
        Data::Struct(v) => &v.fields,
        _ => bail!(Span::call_site(), "Can only be derived on a struct"),
    };

    let (con, args): (Vec<_>, Vec<_>) = fields
        .iter()
        .enumerate()
        .map(|(i, field)| {
            let ident: TokenStream = field
                .ident
                .as_ref()
                .map_or_else(|| format!("con{i}"), std::string::ToString::to_string)
                .parse()
                .unwrap();

            let ty = &field.ty;

            (quote!(#ident), quote!(#ident: #ty))
        })
        .unzip();

    Ok(quote! {
        impl #name {
            pub const fn new(#(#args,)*) -> Self {
                Self {
                    #(#con,)*
                }
            }
        }
    })
}
