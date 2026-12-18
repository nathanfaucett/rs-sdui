//! The `Paths` derive: typed data-model path builders from state structs.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::meta::ParseNestedMeta;
use syn::{
    Attribute, Data, DeriveInput, Fields, GenericArgument, Ident, LitStr, PathArguments, Type,
};

pub fn expand(input: TokenStream) -> syn::Result<TokenStream> {
    let input = syn::parse2::<DeriveInput>(input)?;
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input,
            "Paths works on structs with named fields",
        ));
    };
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &input.generics,
            "Paths does not support generic structs",
        ));
    }
    let Fields::Named(fields) = &data.fields else {
        return Err(syn::Error::new_spanned(
            &input,
            "Paths works on structs with named fields",
        ));
    };

    let rename_all = container_rename_all(&input.attrs)?;
    let ident = &input.ident;
    let visibility = &input.vis;
    let docs = doc_comments(&input.attrs);
    let paths_ident = format_ident!("{ident}Paths");

    let mut methods = Vec::new();
    for field in &fields.named {
        let Some(field_ident) = &field.ident else {
            continue;
        };
        if is_skipped(field)? {
            continue;
        }
        let name = field_name(field, field_ident, rename_all)?;
        let docs = doc_comments(&field.attrs);
        methods.push(field_method(&docs, field_ident, &name, field.kind()));
    }

    Ok(quote! {
        #(#docs)*
        #[derive(Clone, Debug, Default)]
        #visibility struct #paths_ident {
            base: ::reactive_ui::DataPath,
        }

        impl #paths_ident {
            /// Create one path builder rooted at a base path.
            ///
            /// Only generated path builder code calls this constructor, so a
            /// hand-built root cannot name a field that the state does not
            /// declare.
            #[doc(hidden)]
            pub const fn new(base: ::reactive_ui::DataPath) -> Self {
                Self { base }
            }

            #(#methods)*
        }

        impl #ident {
            /// Typed paths into the data model of this state.
            #[must_use]
            #visibility const fn paths() -> #paths_ident {
                #paths_ident::new(::reactive_ui::DataPath::root())
            }
        }
    })
}

/// The accessor one field contributes to its path builder.
fn field_method(
    docs: &[Attribute],
    field_ident: &Ident,
    name: &LitStr,
    kind: FieldKind,
) -> TokenStream {
    let (body, return_type, keyed) = match kind {
        FieldKind::Leaf => (
            quote! { self.base.clone().segment(#name) },
            quote!(::reactive_ui::DataPath),
            false,
        ),
        FieldKind::Keyed(KeyedReturn::Path) => (
            quote! { self.base.clone().segment(#name).index(key) },
            quote!(::reactive_ui::DataPath),
            true,
        ),
        FieldKind::Keyed(KeyedReturn::Builder(nested)) => {
            let nested_paths = format_ident!("{}Paths", nested);
            let return_type = quote!(#nested_paths);
            (
                quote! { #nested_paths::new(self.base.clone().segment(#name).index(key)) },
                return_type,
                true,
            )
        }
        FieldKind::Nested(nested) => {
            let nested_paths = format_ident!("{}Paths", nested);
            let return_type = quote!(#nested_paths);
            (
                quote! { #nested_paths::new(self.base.clone().segment(#name)) },
                return_type,
                false,
            )
        }
    };
    let key = keyed.then(|| quote!(key: impl ::std::fmt::Display,));

    quote! {
        #(#docs)*
        #[must_use]
        pub fn #field_ident(&self, #key) -> #return_type {
            #body
        }
    }
}

/// What one field contributes to its path builder.
enum FieldKind {
    /// A named leaf value.
    Leaf,
    /// A keyed collection of values.
    Keyed(KeyedReturn),
    /// One nested state struct.
    Nested(Ident),
}

/// What one keyed accessor returns for a collection element.
enum KeyedReturn {
    /// A data-model path for a builtin collection element.
    Path,
    /// A nested path builder for a struct collection element.
    Builder(Ident),
}

/// One derived field.
trait FieldSpec {
    /// What this field contributes to its path builder.
    fn kind(&self) -> FieldKind;
}

impl FieldSpec for syn::Field {
    fn kind(&self) -> FieldKind {
        if self.is_leaf() {
            return FieldKind::Leaf;
        }
        match self.collection_element() {
            Some(CollectionElement::Builtin) => FieldKind::Keyed(KeyedReturn::Path),
            Some(CollectionElement::Struct(ident)) => FieldKind::Keyed(KeyedReturn::Builder(ident)),
            None => self
                .nested_ident()
                .map_or(FieldKind::Leaf, FieldKind::Nested),
        }
    }
}

/// One derived field attribute.
trait FieldAttrs {
    /// Whether this field is a leaf value.
    fn is_leaf(&self) -> bool;
    /// The element type of a `Vec` field.
    fn collection_element(&self) -> Option<CollectionElement>;
    /// The single struct name a field type refers to.
    fn nested_ident(&self) -> Option<Ident>;
}

impl FieldAttrs for syn::Field {
    fn is_leaf(&self) -> bool {
        has_paths_flag(&self.attrs, "leaf")
    }

    fn collection_element(&self) -> Option<CollectionElement> {
        let Type::Path(path) = &self.ty else {
            return None;
        };
        let last = path.path.segments.last()?;
        if last.ident != "Vec" {
            return None;
        }
        let PathArguments::AngleBracketed(arguments) = &last.arguments else {
            return None;
        };
        let mut element = None;
        for argument in &arguments.args {
            if let GenericArgument::Type(ty) = argument {
                element = Some(ty);
            }
        }
        let element = element?;
        match type_ident(element) {
            Some(ident) if !is_builtin(element) => Some(CollectionElement::Struct(ident)),
            _ => Some(CollectionElement::Builtin),
        }
    }

    fn nested_ident(&self) -> Option<Ident> {
        if is_builtin(&self.ty) {
            return None;
        }
        type_ident(&self.ty)
    }
}

/// The element of one keyed collection field.
enum CollectionElement {
    /// A builtin value, such as a string list.
    Builtin,
    /// One nested state struct.
    Struct(Ident),
}

/// Whether one field carries a `paths` flag.
fn has_paths_flag(attrs: &[Attribute], flag: &str) -> bool {
    let mut found = false;
    for attr in attrs {
        if !attr.path().is_ident("paths") {
            continue;
        }
        let _ = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident(flag) {
                found = true;
            }
            skip_value(&meta)
        });
    }
    found
}

/// Consume the value of one attribute meta, when it carries one.
fn skip_value(meta: &ParseNestedMeta<'_>) -> syn::Result<()> {
    if let Ok(value) = meta.value() {
        let _ = value.parse::<TokenStream>()?;
    }
    Ok(())
}

/// The single struct name a type path refers to.
fn type_ident(ty: &Type) -> Option<Ident> {
    let Type::Path(path) = ty else {
        return None;
    };
    if path.qself.is_some() {
        return None;
    }
    for segment in &path.path.segments {
        if !matches!(segment.arguments, PathArguments::None) {
            return None;
        }
    }
    path.path
        .segments
        .last()
        .map(|segment| segment.ident.clone())
}

/// Whether one type serializes as a scalar data-model value.
fn is_builtin(ty: &Type) -> bool {
    match ty {
        Type::Reference(reference) => is_builtin(&reference.elem),
        Type::Path(_) => matches!(
            type_ident(ty).map(|ident| ident.to_string()).as_deref(),
            Some(
                "String"
                    | "bool"
                    | "char"
                    | "u8"
                    | "u16"
                    | "u32"
                    | "u64"
                    | "u128"
                    | "usize"
                    | "i8"
                    | "i16"
                    | "i32"
                    | "i64"
                    | "i128"
                    | "isize"
                    | "f32"
                    | "f64"
                    | "Value"
                    | "DataPath"
            )
        ),
        _ => false,
    }
}

/// The doc-comment attributes of one item.
fn doc_comments(attrs: &[Attribute]) -> Vec<Attribute> {
    attrs
        .iter()
        .filter(|attr| attr.path().is_ident("doc"))
        .cloned()
        .collect()
}

/// Serde rename rules the derive reads.
#[derive(Clone, Copy)]
enum RenameRule {
    Lowercase,
    Uppercase,
    PascalCase,
    CamelCase,
    SnakeCase,
    ScreamingSnakeCase,
    KebabCase,
    ScreamingKebabCase,
}

impl RenameRule {
    /// Parse one serde `rename_all` value.
    fn parse(value: &LitStr) -> syn::Result<Self> {
        match value.value().as_str() {
            "lowercase" => Ok(Self::Lowercase),
            "UPPERCASE" => Ok(Self::Uppercase),
            "PascalCase" => Ok(Self::PascalCase),
            "camelCase" => Ok(Self::CamelCase),
            "snake_case" => Ok(Self::SnakeCase),
            "SCREAMING_SNAKE_CASE" => Ok(Self::ScreamingSnakeCase),
            "kebab-case" => Ok(Self::KebabCase),
            "SCREAMING-KEBAB-CASE" => Ok(Self::ScreamingKebabCase),
            _ => Err(syn::Error::new_spanned(
                value,
                "Paths reads serde rename_all rules: lowercase, UPPERCASE, PascalCase, camelCase, snake_case, SCREAMING_SNAKE_CASE, kebab-case, and SCREAMING-KEBAB-CASE",
            )),
        }
    }

    /// Apply this rule to one field name.
    fn apply(self, field: &str) -> String {
        let words: Vec<String> = field
            .split('_')
            .filter(|word| !word.is_empty())
            .map(str::to_lowercase)
            .collect();
        match self {
            Self::Lowercase => words.concat(),
            Self::Uppercase => words.concat().to_uppercase(),
            Self::PascalCase => words.iter().map(|word| capitalize(word)).collect(),
            Self::CamelCase => {
                let pascal: String = words.iter().map(|word| capitalize(word)).collect();
                decapitalize(&pascal)
            }
            Self::SnakeCase => words.join("_"),
            Self::ScreamingSnakeCase => words.join("_").to_uppercase(),
            Self::KebabCase => words.join("-"),
            Self::ScreamingKebabCase => words.join("-").to_uppercase(),
        }
    }
}

/// Read the container `#[serde(rename_all = "...")]` value.
fn container_rename_all(attrs: &[Attribute]) -> syn::Result<Option<RenameRule>> {
    let mut rule = None;
    for attr in attrs {
        if !attr.path().is_ident("serde") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("rename_all") {
                let value: LitStr = meta.value()?.parse()?;
                rule = Some(RenameRule::parse(&value)?);
            } else if meta.path.is_ident("flatten") {
                return Err(syn::Error::new_spanned(
                    &meta.path,
                    "Paths does not support flattened fields",
                ));
            } else {
                skip_value(&meta)?;
            }
            Ok(())
        })?;
    }
    Ok(rule)
}

/// The data-model name of one field.
fn field_name(field: &syn::Field, ident: &Ident, rule: Option<RenameRule>) -> syn::Result<LitStr> {
    let renamed = serde_rename(&field.attrs)?;
    let raw = renamed.map_or_else(
        || rule.map_or_else(|| ident.to_string(), |rule| rule.apply(&ident.to_string())),
        |name| name.value(),
    );
    Ok(LitStr::new(&raw, ident.span()))
}

/// One `#[serde(rename = "...")]` value.
fn serde_rename(attrs: &[Attribute]) -> syn::Result<Option<LitStr>> {
    let mut name = None;
    for attr in attrs {
        if !attr.path().is_ident("serde") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("rename") {
                name = Some(meta.value()?.parse()?);
            } else {
                skip_value(&meta)?;
            }
            Ok(())
        })?;
    }
    Ok(name)
}

/// Whether one field is absent from the data model.
fn is_skipped(field: &syn::Field) -> syn::Result<bool> {
    let mut skipped = false;
    for attr in &field.attrs {
        if !attr.path().is_ident("serde") && !attr.path().is_ident("paths") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("skip") {
                skipped = true;
            }
            skip_value(&meta)
        })?;
    }
    Ok(skipped)
}

/// Capitalize one word.
fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + chars.as_str()
    })
}

/// Lowercase the first character of one word.
fn decapitalize(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_lowercase().collect::<String>() + chars.as_str()
    })
}
