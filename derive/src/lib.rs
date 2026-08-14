use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Error, Fields, LitStr, Path, Result, Type};

#[proc_macro_derive(FromRow, attributes(from_row))]
pub fn derive_from_row(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match expand(&input) { Ok(tokens) => tokens.into(), Err(err) => err.into_compile_error().into() }
}

#[derive(Default)]
struct Attrs {
    rename: Option<LitStr>,
    skip: bool,
    default: bool,

    /// 自定义转换函数，例如 `bool_from_int`
    with: Option<Path>,

    /// `Row::get::<T>()` 使用的数据库值类型。
    row_type: Option<Type>,
}

fn expand(input: &DeriveInput) -> Result<proc_macro2::TokenStream> {
    let name = &input.ident;

    let fields = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => &fields.named,
            Fields::Unnamed(fields) => return Err(Error::new_spanned(fields, "FromRow does not support tuple structs")),
            Fields::Unit => return Err(Error::new_spanned(&input.ident, "FromRow does not support unit structs")),
        },
        _ => return Err(Error::new_spanned(&input.ident, "FromRow can only be derived for structs")),
    };

    let mut initializers = Vec::new();
    for field in fields {
        let field_name = field.ident.as_ref().unwrap();
        let attrs = parse_attrs(field)?;

        if attrs.skip {
            if attrs.rename.is_some() || attrs.with.is_some() || attrs.row_type.is_some() || attrs.default {
                return Err(Error::new_spanned(field, "`skip` cannot be combined with `rename`, `with`, `type`, or `default`"));
            }
            initializers.push(quote! { #field_name: ::core::default::Default::default() });
            continue;
        }

        if attrs.with.is_some() && attrs.row_type.is_none() {
            return Err(Error::new_spanned(
                field,
                "`#[from_row(with = \"...\")]` requires `type = \"...\"`; for example `#[from_row(with = \"bool_from_int\", type = \"i64\")]`",
            ));
        }

        if attrs.with.is_none() && attrs.row_type.is_some() {
            return Err(Error::new_spanned(
                field,
                "`#[from_row(type = \"...\")]` requires `with = \"...\"`; `type` specifies the value type read from the Turso row",
            ));
        }

        let column_name = attrs.rename.as_ref().map(|x| x.value()).unwrap_or_else(|| field_name.to_string());
        let column_lit = LitStr::new(&column_name, field_name.span());

        let expr = if let (Some(with), Some(row_type)) = (&attrs.with, &attrs.row_type) {
            quote! { #with(row.get::<#row_type>(index)?)? }
        } else {
            let ty = &field.ty;
            quote! { row.get::<#ty>(index)? }
        };

        if attrs.default {
            initializers.push(quote! {
                #field_name: match columns.index(#column_lit) {
                    Some(index) => #expr,
                    None => ::core::default::Default::default(),
                }
            });
        } else {
            initializers.push(quote! {
                #field_name: {
                    let index = columns.index(#column_lit).ok_or_else(|| {
                        ::turso::Error::Misuse(format!("FromRow: missing column `{}`", #column_lit))
                    })?;
                    #expr
                }
            });
        }
    }

    Ok(quote! {
        impl ::turso_orm::FromRow for #name {
            fn from_row(row: &::turso::Row, columns: &::turso_orm::ColumnMap) -> Result<Self, ::turso::Error> {
                Ok(Self { #(#initializers,)* })
            }
        }
    })
}

fn parse_attrs(field: &syn::Field) -> Result<Attrs> {
    let mut attrs = Attrs::default();

    for attr in &field.attrs {
        if !attr.path().is_ident("from_row") { continue; }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("rename") {
                let value: LitStr = meta.value()?.parse()?;
                if attrs.rename.replace(value).is_some() { return Err(meta.error("duplicate `rename`")); }
                Ok(())
            } else if meta.path.is_ident("with") {
                let value: LitStr = meta.value()?.parse()?;
                let path: Path = value.parse().map_err(|e| {
                    meta.error(format!("invalid `with` path `{}`: {e}", value.value()))
                })?;
                if attrs.with.replace(path).is_some() {
                    return Err(meta.error("duplicate `with`"));
                }
                Ok(())
            } else if meta.path.is_ident("type") {
                if attrs.row_type.is_some() {
                    return Err(meta.error("duplicate #[from_row(type = \"...\")]"));
                }
                let value: LitStr = meta.value()?.parse()?;
                let ty: Type = value.parse().map_err(|e| {
                    meta.error(format!("invalid Rust type `{}` in `type`: {e}", value.value()))
                })?;
                if attrs.row_type.replace(ty).is_some() { return Err(meta.error("duplicate `type`")); }
                Ok(())
            } else if meta.path.is_ident("skip") {
                if attrs.skip { return Err(meta.error("duplicate `skip`")); }
                attrs.skip = true; Ok(())
            } else if meta.path.is_ident("default") {
                if attrs.default { return Err(meta.error("duplicate `default`")); }
                attrs.default = true; Ok(())
            } else {
                Err(meta.error(
                    "unsupported from_row attribute; expected `rename = \"...\"`, `with = \"...\"`, `type = \"...\"`, `skip`, or `default`"
                ))
            }
        })?;
    }
    Ok(attrs)
}