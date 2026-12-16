//! Procedural macros for `reactive-ui`.

mod component;
mod function;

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
