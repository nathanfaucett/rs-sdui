use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{
    Attribute, Data, DeriveInput, Expr, ExprLit, Fields, Lit, Meta, Result, Token, Type,
    punctuated::Punctuated, spanned::Spanned,
};

#[allow(
    clippy::too_many_lines,
    reason = "the derive emits one cohesive command and typed-call implementation"
)]
pub fn derive(input: TokenStream) -> Result<TokenStream> {
    let input = syn::parse2::<DeriveInput>(input)?;
    reject_generics(&input, "Command")?;
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new(
            input.ident.span(),
            "Command requires a struct with named fields",
        ));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(syn::Error::new(
            input.ident.span(),
            "Command requires a struct with named fields",
        ));
    };
    let options = options(&input.attrs)?;
    let rename_all = container_rename_all(&input.attrs)?;
    let catalog = options.catalog.ok_or_else(|| {
        syn::Error::new(
            input.ident.span(),
            "Command requires #[command(catalog = CATALOG_DEFINITION)]",
        )
    })?;
    let ident = &input.ident;
    let vis = &input.vis;
    let handler = format_ident!("{ident}Handler");
    let call = format_ident!("{ident}Call");
    let name = options
        .name
        .unwrap_or_else(|| lower_camel(&ident.to_string()));
    let description = options
        .description
        .unwrap_or_else(|| documentation(&input.attrs));
    let fields = fields
        .named
        .iter()
        .map(|field| Field::parse(field, rename_all.as_deref()))
        .collect::<Result<Vec<_>>>()?;

    let properties = fields.iter().map(|field| {
        let name = &field.wire_name;
        let schema = field.schema();
        let docs = &field.docs;
        quote! {
            let mut schema = #schema;
            if !#docs.is_empty() {
                schema["description"] = ::serde_json::Value::String(#docs.to_owned());
            }
            properties.insert(#name.to_owned(), schema);
        }
    });
    let required = fields.iter().filter(|field| !field.optional).map(|field| {
        let name = &field.wire_name;
        quote!(::serde_json::Value::String(#name.to_owned()))
    });
    let parameters = fields.iter().filter(|field| !field.optional).map(|field| {
        let ident = &field.ident;
        let input = field.input_type();
        quote!(#ident: #input)
    });
    let arguments = fields.iter().filter(|field| !field.optional).map(|field| {
        let ident = &field.ident;
        let name = &field.wire_name;
        let value = field.value(ident);
        quote!(.arg(#name, #value))
    });
    let setters = fields.iter().filter(|field| field.optional).map(|field| {
        let ident = &field.ident;
        let input = field.input_type();
        let name = &field.wire_name;
        let value = field.value(ident);
        let docs = &field.docs;
        quote! {
            #[doc = #docs]
            pub fn #ident(self, #ident: #input) -> Self {
                Self(self.0.arg(#name, #value))
            }
        }
    });

    Ok(quote! {
        #[automatically_derived]
        impl ::sdui::Command for #ident {
            const CATALOG: ::sdui::CatalogDefinition = #catalog;
            const NAME: &'static str = #name;
            const DESCRIPTION: &'static str = #description;

            fn arguments_schema() -> ::serde_json::Value {
                let mut properties = ::serde_json::Map::new();
                #(#properties)*
                let required = vec![#(#required),*];
                let mut schema = ::serde_json::json!({
                    "type": "object",
                    "properties": properties,
                    "additionalProperties": false
                });
                if !required.is_empty() {
                    schema["required"] = ::serde_json::Value::Array(required);
                }
                schema
            }
        }

        impl #ident {
            /// Creates a reusable pure transition for this command.
            pub fn handler<S, F, R>(handler: F) -> #handler<S>
            where
                S: ::sdui::MaybeSend + ::sdui::MaybeSync + 'static,
                F: Fn(&S, Self) -> R + ::sdui::MaybeSend + ::sdui::MaybeSync + 'static,
                R: ::sdui::IntoActionResult<S> + ::sdui::MaybeSend,
            {
                #handler(::sdui::CommandHandler::pure(handler))
            }

            /// Creates a reusable asynchronous effect for this command.
            pub fn effect_handler<S, F>(handler: F) -> #handler<S>
            where
                S: ::sdui::MaybeSend + ::sdui::MaybeSync + 'static,
                F: Fn(&S, Self) -> ::sdui::Effect<S>
                    + ::sdui::MaybeSend
                    + ::sdui::MaybeSync
                    + 'static,
            {
                #handler(::sdui::CommandHandler::effect(handler))
            }
        }

        #vis struct #handler<S>(::sdui::CommandHandler<S, #ident>);

        impl<S> ::std::fmt::Debug for #handler<S> {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                f.debug_tuple(stringify!(#handler)).field(&self.0).finish()
            }
        }

        impl<S> Clone for #handler<S> {
            fn clone(&self) -> Self {
                Self(self.0.clone())
            }
        }

        impl<S> #handler<S> {
            pub fn call(&self, #(#parameters),*) -> #call<S> {
                #call(self.0.call_builder(
                    ::a2ui::FunctionCall::new(<#ident as ::sdui::Command>::NAME)
                        .catalog_id(<#ident as ::sdui::Command>::CATALOG.id())
                        #(#arguments)*
                ))
            }
        }

        impl<S> From<#handler<S>> for ::sdui::CommandRegistration {
            fn from(value: #handler<S>) -> Self {
                value.0.into()
            }
        }

        impl<S> From<&#handler<S>> for ::sdui::CommandRegistration {
            fn from(value: &#handler<S>) -> Self {
                (&value.0).into()
            }
        }

        #vis struct #call<S>(::sdui::CommandCall<S, #ident>);

        impl<S> Clone for #call<S> {
            fn clone(&self) -> Self {
                Self(self.0.clone())
            }
        }

        impl<S> ::std::fmt::Debug for #call<S> {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                f.debug_tuple(stringify!(#call)).field(&self.0).finish()
            }
        }

        impl<S> #call<S> {
            #(#setters)*
        }

        impl<S> From<#call<S>> for ::sdui::Action {
            fn from(value: #call<S>) -> Self {
                value.0.into()
            }
        }
    })
}

pub fn derive_value(input: TokenStream) -> Result<TokenStream> {
    let input = syn::parse2::<DeriveInput>(input)?;
    reject_generics(&input, "CommandValue")?;
    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new(
            input.ident.span(),
            "CommandValue requires a scalar string enum",
        ));
    };
    let rename_all = container_rename_all(&input.attrs)?;
    let variants = data
        .variants
        .iter()
        .map(|variant| {
            if !matches!(variant.fields, Fields::Unit) {
                return Err(syn::Error::new(
                    variant.fields.span(),
                    "CommandValue supports only unit enum variants",
                ));
            }
            let ident = &variant.ident;
            let name = variant_rename(&variant.attrs)?
                .unwrap_or_else(|| apply(rename_all.as_deref(), &ident.to_string()));
            Ok((ident, name))
        })
        .collect::<Result<Vec<_>>>()?;
    let ident = &input.ident;
    let values = variants.iter().map(|(_, name)| name);
    let arms = variants.iter().map(
        |(variant, name)| quote!(Self::#variant => ::serde_json::Value::String(#name.to_owned())),
    );
    Ok(quote! {
        #[automatically_derived]
        impl ::sdui::CommandValue for #ident {
            fn schema() -> ::serde_json::Value {
                ::serde_json::json!({"type": "string", "enum": [#(#values),*]})
            }

            fn into_value(self) -> ::serde_json::Value {
                match self {
                    #(#arms),*
                }
            }
        }
    })
}

#[derive(Default)]
struct Options {
    catalog: Option<Expr>,
    name: Option<String>,
    description: Option<String>,
}

fn options(attrs: &[Attribute]) -> Result<Options> {
    let mut options = Options::default();
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("command")) {
        for meta in attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)? {
            match meta {
                Meta::NameValue(value) if value.path.is_ident("catalog") => {
                    options.catalog = Some(value.value);
                }
                Meta::NameValue(value) if value.path.is_ident("name") => {
                    options.name = Some(string_value(value.value)?);
                }
                Meta::NameValue(value) if value.path.is_ident("description") => {
                    options.description = Some(string_value(value.value)?);
                }
                other => {
                    return Err(syn::Error::new(
                        other.span(),
                        "supported command options are catalog, name, and description",
                    ));
                }
            }
        }
    }
    Ok(options)
}

struct Field {
    ident: syn::Ident,
    ty: Type,
    wire_name: String,
    docs: String,
    optional: bool,
}

impl Field {
    fn parse(field: &syn::Field, rename_all: Option<&str>) -> Result<Self> {
        let ident = field.ident.clone().expect("named field");
        let (optional, ty) = option_type(&field.ty);
        reject_unsupported_type(ty)?;
        Ok(Self {
            wire_name: field_rename(&field.attrs)?
                .unwrap_or_else(|| apply(rename_all, ident.to_string().trim_start_matches("r#"))),
            docs: documentation(&field.attrs),
            ident,
            ty: ty.clone(),
            optional,
        })
    }

    fn input_type(&self) -> TokenStream {
        match scalar(&self.ty) {
            Some(Scalar::String) => quote!(impl Into<::a2ui::DynamicString>),
            Some(Scalar::Number) => quote!(impl Into<::a2ui::DynamicNumber>),
            Some(Scalar::Boolean) => quote!(impl Into<::a2ui::DynamicBoolean>),
            None => {
                let ty = &self.ty;
                quote!(#ty)
            }
        }
    }

    fn schema(&self) -> TokenStream {
        match scalar(&self.ty) {
            Some(Scalar::String) => quote!(::serde_json::json!({
                "$ref": "common_types.json#/$defs/DynamicString"
            })),
            Some(Scalar::Number) => quote!(::serde_json::json!({
                "$ref": "common_types.json#/$defs/DynamicNumber"
            })),
            Some(Scalar::Boolean) => quote!(::serde_json::json!({
                "$ref": "common_types.json#/$defs/DynamicBoolean"
            })),
            None => {
                let ty = &self.ty;
                quote!(<#ty as ::sdui::CommandValue>::schema())
            }
        }
    }

    fn value(&self, ident: &syn::Ident) -> TokenStream {
        match scalar(&self.ty) {
            Some(Scalar::String) => quote!(::serde_json::Value::from(
                Into::<::a2ui::DynamicString>::into(#ident)
            )),
            Some(Scalar::Number) => quote!(::serde_json::Value::from(
                Into::<::a2ui::DynamicNumber>::into(#ident)
            )),
            Some(Scalar::Boolean) => quote!(::serde_json::Value::from(
                Into::<::a2ui::DynamicBoolean>::into(#ident)
            )),
            None => {
                let ty = &self.ty;
                quote!(<#ty as ::sdui::CommandValue>::into_value(#ident))
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Scalar {
    String,
    Number,
    Boolean,
}

fn scalar(ty: &Type) -> Option<Scalar> {
    let Type::Path(path) = ty else { return None };
    let ident = path.path.segments.last()?.ident.to_string();
    match ident.as_str() {
        "String" => Some(Scalar::String),
        "bool" => Some(Scalar::Boolean),
        "i8" | "i16" | "i32" | "i64" | "u8" | "u16" | "u32" | "u64" | "f32" | "f64" => {
            Some(Scalar::Number)
        }
        _ => None,
    }
}

fn option_type(ty: &Type) -> (bool, &Type) {
    let Type::Path(path) = ty else {
        return (false, ty);
    };
    let Some(segment) = path.path.segments.last() else {
        return (false, ty);
    };
    if segment.ident != "Option" {
        return (false, ty);
    }
    let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments else {
        return (false, ty);
    };
    let Some(syn::GenericArgument::Type(inner)) = arguments.args.first() else {
        return (false, ty);
    };
    (true, inner)
}

fn reject_unsupported_type(ty: &Type) -> Result<()> {
    match ty {
        Type::Path(path)
            if path.qself.is_none()
                && (path.path.get_ident().is_some()
                    || path.path.segments.last().is_some_and(|segment| {
                        matches!(segment.arguments, syn::PathArguments::None)
                    })) =>
        {
            Ok(())
        }
        _ => Err(syn::Error::new(
            ty.span(),
            "Command fields must be String, a number, bool, Option<T>, or a CommandValue enum",
        )),
    }
}

fn reject_generics(input: &DeriveInput, name: &str) -> Result<()> {
    if input.generics.params.is_empty() && input.generics.where_clause.is_none() {
        Ok(())
    } else {
        Err(syn::Error::new(
            input.generics.span(),
            format!("{name} does not support generic definitions"),
        ))
    }
}

fn documentation(attrs: &[Attribute]) -> String {
    attrs
        .iter()
        .filter(|attr| attr.path().is_ident("doc"))
        .filter_map(|attr| match &attr.meta {
            Meta::NameValue(value) => match &value.value {
                Expr::Lit(ExprLit {
                    lit: Lit::Str(value),
                    ..
                }) => Some(value.value().trim().to_owned()),
                _ => None,
            },
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn field_rename(attrs: &[Attribute]) -> Result<Option<String>> {
    serde_string(attrs, "rename")
}

fn variant_rename(attrs: &[Attribute]) -> Result<Option<String>> {
    serde_string(attrs, "rename")
}

fn container_rename_all(attrs: &[Attribute]) -> Result<Option<String>> {
    serde_string(attrs, "rename_all")
}

fn serde_string(attrs: &[Attribute], key: &str) -> Result<Option<String>> {
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("serde")) {
        for meta in attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)? {
            if let Meta::NameValue(value) = meta
                && value.path.is_ident(key)
            {
                return Ok(Some(string_value(value.value)?));
            }
        }
    }
    Ok(None)
}

fn string_value(value: Expr) -> Result<String> {
    if let Expr::Lit(ExprLit {
        lit: Lit::Str(value),
        ..
    }) = value
    {
        Ok(value.value())
    } else {
        Err(syn::Error::new(value.span(), "expected a string literal"))
    }
}

fn lower_camel(value: &str) -> String {
    let mut characters = value.chars();
    characters
        .next()
        .map_or_default(|first| first.to_lowercase().collect::<String>() + characters.as_str())
}

fn apply(rule: Option<&str>, field: &str) -> String {
    match rule.unwrap_or("snake_case") {
        "lowercase" => field.to_lowercase(),
        "UPPERCASE" => field.to_uppercase(),
        "PascalCase" => pascal(field),
        "camelCase" => lower_camel(&pascal(field)),

        "SCREAMING_SNAKE_CASE" => field.to_ascii_uppercase(),
        "kebab-case" => field.replace('_', "-"),
        "SCREAMING-KEBAB-CASE" => field.to_ascii_uppercase().replace('_', "-"),
        _ => field.to_owned(),
    }
}

fn pascal(field: &str) -> String {
    let mut output = String::new();
    let mut capitalize = true;
    for character in field.chars() {
        if character == '_' {
            capitalize = true;
        } else if capitalize {
            output.extend(character.to_uppercase());
            capitalize = false;
        } else {
            output.push(character);
        }
    }
    output
}
