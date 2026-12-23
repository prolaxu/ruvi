//! The derives behind `#[derive(ruvi::Store)]` and `#[derive(ruvi::Item)]`.
//!
//! Both write `Clone`, `PartialEq` and `Default` for the struct, which ruvi
//! needs to see what changed. Field attributes:
//!
//! - `#[ruvi(default = 1.5)]`: the field's starting value (any expression).
//! - `#[ruvi(max = 500)]` on a `Vec` field: how many items the UI shows at
//!   most (100 if not given). Also gives `Self::FIELD_MAX`.
//! - `#[ruvi(skip)]`: a field the UI never reads, like a database handle. It
//!   needs only `Default`: clones get a fresh default and `==` ignores it.
//!
//! On a store, `#[ruvi(name = "sys")]` changes the name `.rui` files use
//! (by default the struct name in snake_case: `SystemStats` -> `system_stats`).

use proc_macro::TokenStream;
use proc_macro2::TokenStream as Tokens;
use quote::{format_ident, quote};
use syn::{parse_macro_input, Data, DeriveInput, Expr, Fields, Lit, Type};

/// A store: state the `.rui` file reads, getters (`&self` methods) and
/// actions (`&mut self` methods) it calls.
#[proc_macro_derive(Store, attributes(ruvi))]
pub fn store(input: TokenStream) -> TokenStream {
    derive(parse_macro_input!(input as DeriveInput)).into()
}

/// One item of a store's list (`Vec<Item>`).
#[proc_macro_derive(Item, attributes(ruvi))]
pub fn item(input: TokenStream) -> TokenStream {
    derive(parse_macro_input!(input as DeriveInput)).into()
}

/// A component's props, like Vue's `defineProps`. The `.rui` compiler reads
/// the struct and fills the props in at build time, so this generates nothing.
#[proc_macro_derive(Props, attributes(ruvi))]
pub fn props(_: TokenStream) -> TokenStream {
    TokenStream::new()
}

/// A component's events, like Vue's `defineEmits`: one variant per event
/// (`ValueChanged` is `@value-changed`), with a value if it has one
/// (`Picked(i32)`; the handler reads `$event`). Read by the compiler; generates nothing.
#[proc_macro_derive(Emits)]
pub fn emits(_: TokenStream) -> TokenStream {
    TokenStream::new()
}

const DEFAULT_MAX: usize = 100;

fn derive(input: DeriveInput) -> Tokens {
    let name = &input.ident;
    let (imp, ty, wh) = input.generics.split_for_impl();
    let Data::Struct(data) = &input.data else {
        return syn::Error::new_spanned(&input.ident, "ruvi stores and items must be structs")
            .to_compile_error();
    };
    let Fields::Named(fields) = &data.fields else {
        return syn::Error::new_spanned(&input.ident, "ruvi stores and items need named fields")
            .to_compile_error();
    };
    let mut clones = Vec::new();
    let mut clone_froms = Vec::new();
    let mut eqs = Vec::new();
    let mut defaults = Vec::new();
    let mut consts = Vec::new();
    let mut saves = Vec::new();
    let mut loads = Vec::new();
    for f in &fields.named {
        let id = f.ident.as_ref().expect("named");
        let mut default: Option<Expr> = None;
        let mut max: Option<usize> = None;
        let mut skip = false;
        for a in f.attrs.iter().filter(|a| a.path().is_ident("ruvi")) {
            let r = a.parse_nested_meta(|m| {
                if m.path.is_ident("skip") {
                    skip = true;
                } else if m.path.is_ident("default") {
                    default = Some(m.value()?.parse()?);
                } else if m.path.is_ident("max") {
                    let lit: Lit = m.value()?.parse()?;
                    match lit {
                        Lit::Int(n) => max = Some(n.base10_parse()?),
                        _ => return Err(m.error("max is a whole number, like #[ruvi(max = 500)]")),
                    }
                } else {
                    return Err(m.error(
                        "expected #[ruvi(default = ...)], #[ruvi(max = ...)] or #[ruvi(skip)]",
                    ));
                }
                Ok(())
            });
            if let Err(e) = r {
                return e.to_compile_error();
            }
        }
        if skip {
            clones.push(quote! { #id: ::std::default::Default::default() });
        } else {
            clones.push(quote! { #id: ::std::clone::Clone::clone(&self.#id) });
            clone_froms
                .push(quote! { ::std::clone::Clone::clone_from(&mut self.#id, &source.#id); });
            eqs.push(quote! { self.#id == other.#id });
            let key = id.to_string();
            saves.push(quote! { fields.extend((&Field(&self.#id)).save_field(#key)); });
            loads.push(quote! {
                if let Some(v) = from.get(#key) {
                    (&mut FieldMut(&mut self.#id)).load_field(v);
                }
            });
        }
        // A number for a number field is cast (`default = 20` for an f32);
        // anything else converts with Into (`default = "m"` for a String).
        let numeric = match &f.ty {
            syn::Type::Path(p) => p.path.get_ident().is_some_and(|i| {
                [
                    "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32",
                    "u64", "u128", "usize",
                ]
                .contains(&i.to_string().as_str())
            }),
            _ => false,
        };
        let ty = &f.ty;
        defaults.push(match default {
            Some(e) if numeric && is_number(&e) => quote! { #id: (#e) as #ty },
            Some(e) => quote! { #id: ::std::convert::Into::into(#e) },
            None => quote! { #id: ::std::default::Default::default() },
        });
        if is_vec(&f.ty) {
            let c = format_ident!("{}_MAX", id.to_string().to_uppercase());
            let n = max.unwrap_or(DEFAULT_MAX);
            consts.push(quote! {
                /// How many items of this list the UI shows at most.
                pub const #c: usize = #n;
            });
        } else if max.is_some() {
            return syn::Error::new_spanned(id, "max only applies to a Vec field")
                .to_compile_error();
        }
    }
    let eq = if eqs.is_empty() {
        quote!(true)
    } else {
        quote!(#(#eqs)&&*)
    };
    quote! {
        impl #imp ::std::clone::Clone for #name #ty #wh {
            fn clone(&self) -> Self {
                Self { #(#clones,)* }
            }
            // Field by field, reusing what is already allocated.
            fn clone_from(&mut self, source: &Self) {
                #(#clone_froms)*
            }
        }
        impl #imp ::std::cmp::PartialEq for #name #ty #wh {
            fn eq(&self, other: &Self) -> bool {
                #eq
            }
        }
        impl #imp ::std::default::Default for #name #ty #wh {
            fn default() -> Self {
                Self { #(#defaults,)* }
            }
        }
        // For the dev tools. A field of a type they can't save is left out.
        #[cfg(debug_assertions)]
        #[allow(unused_imports, unused_mut, unused_variables, clippy::needless_borrow)]
        impl #imp ::ruvi::dev::State for #name #ty #wh {
            fn save(&self) -> ::ruvi::dev::Value {
                use ::ruvi::dev::fields::{Field, Kept as _, Skipped as _};
                let mut fields = ::std::vec::Vec::new();
                #(#saves)*
                ::ruvi::dev::Value::Map(fields)
            }
            fn load(&mut self, from: &::ruvi::dev::Value) {
                use ::ruvi::dev::fields::{FieldMut, KeptMut as _, SkippedMut as _};
                #(#loads)*
            }
        }
        #[allow(dead_code)]
        impl #imp #name #ty #wh {
            #(#consts)*
        }
    }
}

fn is_vec(ty: &Type) -> bool {
    matches!(ty, Type::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == "Vec"))
}

/// A number literal, maybe negative: `20`, `1.5`, `-3`.
fn is_number(e: &Expr) -> bool {
    match e {
        Expr::Lit(l) => matches!(l.lit, Lit::Int(_) | Lit::Float(_)),
        Expr::Unary(u) => matches!(u.op, syn::UnOp::Neg(_)) && is_number(&u.expr),
        Expr::Paren(p) => is_number(&p.expr),
        _ => false,
    }
}
