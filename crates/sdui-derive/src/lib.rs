mod command;
mod state;

use proc_macro::TokenStream;

#[proc_macro_derive(Command, attributes(command, serde))]
pub fn derive_command(input: TokenStream) -> TokenStream {
    command::derive(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[proc_macro_derive(CommandValue, attributes(serde))]
pub fn derive_command_value(input: TokenStream) -> TokenStream {
    command::derive_value(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

#[proc_macro_derive(A2uiData, attributes(serde))]
pub fn derive_a2ui_data(input: TokenStream) -> TokenStream {
    state::derive(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
