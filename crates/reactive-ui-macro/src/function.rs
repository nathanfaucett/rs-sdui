use crate::component::pascal_case;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::{Expr, ExprLit, FnArg, ItemFn, Lit, LitStr, MetaNameValue, Pat, ReturnType, Token, Type};

pub fn expand(args: TokenStream, input: TokenStream) -> syn::Result<TokenStream> {
    let catalog = parse_catalog(args)?;
    let function = syn::parse2::<ItemFn>(input)?;
    if function.sig.asyncness.is_none() {
        return Err(syn::Error::new_spanned(
            &function.sig,
            "#[function] requires an async function",
        ));
    }
    if !function.sig.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &function.sig.generics,
            "#[function] does not support generic functions",
        ));
    }
    if !is_result(&function.sig.output) {
        return Err(syn::Error::new_spanned(
            &function.sig.output,
            "#[function] functions must return Result",
        ));
    }

    let mut arguments = function.sig.inputs.iter().map(parse_argument);
    let context = arguments.next().ok_or_else(|| {
        syn::Error::new_spanned(
            &function.sig.inputs,
            "#[function] requires an application context argument",
        )
    })??;
    let payload = arguments.collect::<syn::Result<Vec<_>>>()?;

    let function_ident = &function.sig.ident;
    let pascal = pascal_case(&function_ident.to_string());
    let handler_ident = format_ident!("{pascal}Function");
    let input_ident = format_ident!("__{pascal}Input");
    let visibility = &function.vis;
    let context_type = context.ty;
    let input_fields = payload.iter().map(|argument| {
        let name = &argument.name;
        let ty = &argument.ty;
        quote! { #name: #ty }
    });
    let call_arguments = payload.iter().map(|argument| {
        let name = &argument.name;
        quote! { input.#name }
    });
    let wire_name = LitStr::new(
        &camel_case(&function_ident.to_string()),
        function_ident.span(),
    );

    Ok(quote! {
        // Handlers stay async by contract, even when a body never awaits.
        #[allow(clippy::unused_async)]
        #function

        #[derive(::serde::Deserialize)]
        struct #input_ident {
            #(#input_fields,)*
        }

        /// Generated typed function handler.
        #[derive(Clone, Copy, Debug, Default)]
        #visibility struct #handler_ident;

        impl #handler_ident {
            /// Create the generated function handler.
            #[must_use]
            pub const fn new() -> Self {
                Self
            }
        }

        impl ::reactive_ui::FunctionHandler<#context_type> for #handler_ident {
            fn catalog(&self) -> &'static str {
                #catalog
            }

            fn name(&self) -> &'static str {
                #wire_name
            }

            fn execute(
                &self,
                args: ::serde_json::Value,
                context: ::reactive_ui::FunctionContext<#context_type>,
            ) -> ::reactive_ui::function::FunctionFuture {
                Box::pin(async move {
                    let input: #input_ident = match ::serde_json::from_value(args) {
                        Ok(input) => input,
                        Err(error) => {
                            return ::reactive_ui::FunctionResult::error(error.to_string());
                        }
                    };
                    if context.cancel.is_cancelled() {
                        return ::reactive_ui::FunctionResult::error("function call cancelled");
                    }
                    let result = #function_ident(
                        context.app_ctx,
                        #(#call_arguments,)*
                    ).await;
                    match result {
                        Ok(value) => match ::serde_json::to_value(value) {
                            Ok(value) => ::reactive_ui::FunctionResult::success(value),
                            Err(error) => ::reactive_ui::FunctionResult::error(error.to_string()),
                        },
                        Err(error) => ::reactive_ui::FunctionResult::error(error.to_string()),
                    }
                })
            }
        }
    })
}

fn parse_catalog(args: TokenStream) -> syn::Result<LitStr> {
    let values = Punctuated::<MetaNameValue, Token![,]>::parse_terminated.parse2(args)?;
    if values.len() != 1 {
        return Err(syn::Error::new_spanned(
            values,
            "#[function] requires exactly one catalog argument",
        ));
    }
    let value = values.first().expect("one argument");
    if !value.path.is_ident("catalog") {
        return Err(syn::Error::new_spanned(
            value,
            "expected #[function(catalog = \"...\")]",
        ));
    }
    let Expr::Lit(ExprLit {
        lit: Lit::Str(catalog),
        ..
    }) = &value.value
    else {
        return Err(syn::Error::new_spanned(
            &value.value,
            "catalog must be a string literal",
        ));
    };
    Ok(catalog.clone())
}

fn is_result(output: &ReturnType) -> bool {
    match output {
        ReturnType::Type(_, ty) => match ty.as_ref() {
            Type::Path(path) => path
                .path
                .segments
                .last()
                .is_some_and(|segment| segment.ident == "Result"),
            _ => false,
        },
        ReturnType::Default => false,
    }
}

struct Argument {
    name: syn::Ident,
    ty: Type,
}

fn parse_argument(input: &FnArg) -> syn::Result<Argument> {
    let FnArg::Typed(argument) = input else {
        return Err(syn::Error::new_spanned(
            input,
            "functions cannot accept self",
        ));
    };
    let Pat::Ident(name) = argument.pat.as_ref() else {
        return Err(syn::Error::new_spanned(
            &argument.pat,
            "function arguments must be identifiers",
        ));
    };
    Ok(Argument {
        name: name.ident.clone(),
        ty: (*argument.ty).clone(),
    })
}

fn camel_case(value: &str) -> String {
    let mut parts = value.split('_').filter(|part| !part.is_empty());
    let first = parts.next().unwrap_or_default().to_string();
    first + &parts.map(pascal_case).collect::<String>()
}
