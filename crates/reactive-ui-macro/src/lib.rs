//! Procedural macros for `reactive-ui`.

mod component;
mod function;
mod paths;

use proc_macro::TokenStream;

/// Define an async reactive component.
#[proc_macro_attribute]
pub fn component(_args: TokenStream, input: TokenStream) -> TokenStream {
    component::expand(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Define a typed function handler collected per mount.
#[proc_macro_attribute]
pub fn function(args: TokenStream, input: TokenStream) -> TokenStream {
    function::expand(args.into(), input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Derive typed data-model path builders from a state struct.
#[proc_macro_derive(Paths, attributes(paths))]
pub fn derive_paths(input: TokenStream) -> TokenStream {
    paths::expand(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
