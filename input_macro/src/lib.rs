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
            '0' => "C0",
            '1' => "C1",
            '2' => "C2",
            '3' => "C3",
            '4' => "C4",
            '5' => "C5",
            '6' => "C6",
            '7' => "C7",
            '8' => "C8",
            '9' => "C9",
            '\n' => "CEndLine",
            'r' => "Cr",
            'o' => "Co",
            'y' => "Cy",
            'g' => "Cg",
            'b' => "Cb",
            'v' => "Cv",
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
