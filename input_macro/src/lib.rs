use proc_macro::TokenStream;
use quote::quote;
use std::path::PathBuf;
use syn::{parse_macro_input, Ident, LitStr};

#[proc_macro]
pub fn input(ts: TokenStream) -> TokenStream {
    let lit = parse_macro_input!(ts as LitStr);

    // CARGO_MANIFEST_DIR is the crate being compiled (the caller), not the macro crate.
    let manifest = match std::env::var("CARGO_MANIFEST_DIR") {
        Ok(m) => m,
        Err(e) => {
            return syn::Error::new(lit.span(), format!("CARGO_MANIFEST_DIR not set: {e}"))
                .to_compile_error()
                .into();
        }
    };
    let path = PathBuf::from(manifest).join(lit.value());

    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => {
            return syn::Error::new(
                lit.span(),
                format!("could not read {}: {e}", path.display()),
            )
            .to_compile_error()
            .into();
        }
    };

    let mut idents = Vec::new();
    for ch in text.chars() {
        let name = match ch {
            '0' => "CZero",
            '1' => "COne",
            '2' => "CTwo",
            '3' => "CThree",
            '4' => "CFour",
            '5' => "CFive",
            '6' => "CSix",
            '7' => "CSeven",
            '8' => "CEight",
            '9' => "CNine",
            '\n' => "CEndLine",
            'r' => "CR",
            'o' => "CO",
            'y' => "CY",
            'g' => "CG",
            'b' => "CB",
            'v' => "CV",
            _ => {
                return syn::Error::new(
                    lit.span(),
                    format!("unexpected character {ch:?} in {}", path.display()),
                )
                .to_compile_error()
                .into();
            }
        };
        idents.push(Ident::new(name, lit.span()));
    }

    let ends = idents.iter().map(|_| quote!(>));
    let ty = quote!(#(Cons<#idents,)* E #(#ends)*);
    // Makes rustc track the file, so editing it triggers a rebuild.
    let path_str = path.to_string_lossy().into_owned();

    quote! {
        const _: &[u8] = include_bytes!(#path_str);
        pub type Input = #ty;
    }
    .into()
}
