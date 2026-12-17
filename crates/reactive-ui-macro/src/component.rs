use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::visit::Visit;
use syn::{FnArg, GenericParam, Generics, Ident, ItemFn, Pat, ReturnType, Type, parse_quote};

#[allow(
    clippy::too_many_lines,
    reason = "component assembly stays in one function"
)]
pub fn expand(input: TokenStream) -> syn::Result<TokenStream> {
    let function = syn::parse2::<ItemFn>(input)?;
    if function.sig.asyncness.is_none() {
        return Err(syn::Error::new_spanned(
            &function.sig,
            "#[component] requires an async function",
        ));
    }
    if !matches!(&function.sig.output, ReturnType::Type(_, ty) if is_template(ty)) {
        return Err(syn::Error::new_spanned(
            &function.sig.output,
            "#[component] functions must return Template",
        ));
    }

    let props = Props::parse(&function)?;
    let component_ident = &function.sig.ident;
    let builder_ident = format_ident!("{}Builder", pascal_case(&component_ident.to_string()));
    let hidden_ident = format_ident!("__reactive_component_{component_ident}");
    let visibility = &function.vis;
    let attrs = &function.attrs;
    let body = &function.block;
    let generics = &function.sig.generics;
    let hidden_where_clause = &generics.where_clause;
    let mut impl_generics = generics.clone();
    let props_type = &props.ty;
    impl_generics
        .make_where_clause()
        .predicates
        .push(parse_quote!(#props_type: 'static));
    let (impl_params, type_params, where_clause) = impl_generics.split_for_impl();
    let marker = marker_type(generics);
    let hidden_call = props.call(&hidden_ident);
    let hidden_params = props.hidden_params();
    let sync_ident = format_ident!("__reactive_component_sync_{component_ident}");
    let is_async = has_await(body);
    // Component authors write a builder as the tail expression. It becomes a node here.
    let wrapped_body = quote! {
        {
            let __reactive_node: ::reactive_ui::ComponentNode = { #body }.into();
            __reactive_node
        }
    };
    let sync_function = (!is_async).then(|| {
        quote! {
            #[doc(hidden)]
            fn #sync_ident #generics (#hidden_params) -> ::reactive_ui::ComponentNode #hidden_where_clause #wrapped_body
        }
    });
    let build_call = if is_async {
        quote! {
            panic!("async components must be mounted with ComponentInstance::mount or ReactiveInstance::mount")
        }
    } else {
        props.call(&sync_ident)
    };
    let sync_builder = quote!(!#is_async);
    let factory = props.factory(visibility, component_ident, &builder_ident, generics);

    Ok(quote! {
        #[doc(hidden)]
        async fn #hidden_ident #generics (#hidden_params) -> ::reactive_ui::ComponentNode #hidden_where_clause #wrapped_body
        #sync_function

        #(#attrs)*
        #[derive(Clone, Copy, Debug)]
        #visibility struct #builder_ident #generics {
            __marker: ::std::marker::PhantomData<fn() -> #marker>,
        }

        impl #impl_params #builder_ident #type_params #where_clause {
            /// Create the generated component builder.
            #[must_use]
            pub const fn new() -> Self {
                Self {
                    __marker: ::std::marker::PhantomData,
                }
            }
        }

        impl #impl_params ::std::default::Default for #builder_ident #type_params #where_clause {
            fn default() -> Self {
                Self::new()
            }
        }

        #factory

        impl #impl_params ::reactive_ui::ComponentBuilder for #builder_ident #type_params #where_clause {
            type Props = #props_type;
            type State = ::reactive_ui::ComponentState;

            fn create_state(&self, _props: &Self::Props) -> Self::State {
                ::reactive_ui::ComponentState::default()
            }

            fn build(
                &self,
                props: &Self::Props,
                _state: &Self::State,
            ) -> ::reactive_ui::ComponentNode {
                #build_call
            }

            fn mount(&self, props: &Self::Props) -> ::reactive_ui::ComponentMount<Self::State> {
                let future = #hidden_call;
                Box::pin(async move {
                    let node = future.await;
                    let node = ::reactive_ui::resolve_templates(node).await;
                    let state = ::reactive_ui::ComponentState::new(node);
                    let root = ::std::clone::Clone::clone(state.root());
                    (state, root)
                })
            }

            fn update(
                &self,
                _props: &Self::Props,
                state: &mut Self::State,
                assignment: &::reactive_ui::IdAssignment,
            ) -> Vec<::reactive_ui::ComponentMessage> {
                state.update(assignment)
            }

            fn root(&self, state: &Self::State) -> Option<::reactive_ui::ComponentNode> {
                Some(::std::clone::Clone::clone(state.root()))
            }

            fn builds_without_await(&self) -> bool {
                #sync_builder
            }
        }
    })
}

struct AwaitVisitor {
    found: bool,
}

impl Visit<'_> for AwaitVisitor {
    fn visit_expr_await(&mut self, _node: &syn::ExprAwait) {
        self.found = true;
    }
}

/// A component body without `await` can also build synchronously, so the
/// component can nest inside another component's child list.
fn has_await(body: &syn::Block) -> bool {
    let mut visitor = AwaitVisitor { found: false };
    visitor.visit_block(body);
    visitor.found
}

fn is_template(ty: &Type) -> bool {
    match ty {
        Type::Path(path) => path
            .path
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "Template"),
        _ => false,
    }
}

pub fn pascal_case(value: &str) -> String {
    value
        .split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().collect::<String>() + chars.as_str()
            })
        })
        .collect()
}

fn marker_type(generics: &Generics) -> TokenStream {
    let types = generics.params.iter().filter_map(|param| match param {
        GenericParam::Type(param) => Some(param.ident.clone()),
        GenericParam::Lifetime(_) | GenericParam::Const(_) => None,
    });
    quote! { (#(#types),*) }
}

struct Props {
    ty: Type,
    name: Option<Ident>,
}

impl Props {
    fn parse(function: &ItemFn) -> syn::Result<Self> {
        let mut inputs = function.sig.inputs.iter();
        let Some(input) = inputs.next() else {
            return Ok(Self {
                ty: parse_quote!(()),
                name: None,
            });
        };
        if inputs.next().is_some() {
            return Err(syn::Error::new_spanned(
                &function.sig.inputs,
                "#[component] accepts zero arguments or one props argument",
            ));
        }
        let FnArg::Typed(argument) = input else {
            return Err(syn::Error::new_spanned(
                input,
                "components cannot accept self",
            ));
        };
        let Pat::Ident(name) = argument.pat.as_ref() else {
            return Err(syn::Error::new_spanned(
                &argument.pat,
                "the props argument must be an identifier",
            ));
        };
        Ok(Self {
            ty: (*argument.ty).clone(),
            name: Some(name.ident.clone()),
        })
    }

    fn hidden_params(&self) -> TokenStream {
        self.name.as_ref().map_or_else(
            || quote! {},
            |name| {
                let ty = &self.ty;
                quote! { #name: #ty }
            },
        )
    }

    fn call(&self, hidden_ident: &Ident) -> TokenStream {
        if self.name.is_some() {
            quote! { #hidden_ident(::std::clone::Clone::clone(props)) }
        } else {
            quote! { #hidden_ident() }
        }
    }

    fn factory(
        &self,
        visibility: &syn::Visibility,
        component_ident: &Ident,
        builder_ident: &Ident,
        generics: &Generics,
    ) -> TokenStream {
        if self.name.is_some() || !generics.params.is_empty() {
            return quote! {};
        }
        quote! {
            #[allow(non_snake_case, reason = "component factories preserve component names")]
            #visibility fn #component_ident() -> #builder_ident {
                #builder_ident::new()
            }
        }
    }
}
