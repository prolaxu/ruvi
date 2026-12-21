//! Reads the Rust in `<rscript>` blocks: which structs are stores
//! (`#[derive(rui::Store)]`) and list items, their fields, getters (`&self`
//! methods) and actions (`&mut self` methods). Only the shape is read here;
//! rustc compiles the code itself.

use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use syn::{Fields, FnArg, ImplItem, Item, ReturnType, Type, Visibility};

/// What a field holds or a method returns, as far as `.rui` is concerned.
#[derive(Clone, Debug, PartialEq)]
pub enum RustTy {
    /// `f32`, or (`exact: false`) another number type, read `as f32`.
    Num {
        exact: bool,
    },
    Bool,
    /// `String` (`owned`), `&str` or `Cow<str>`.
    Text {
        owned: bool,
    },
    /// `rui::Color` / `[f32; 4]`.
    Color,
    /// `Vec<Item>`.
    List(String),
    /// Anything else: not usable in `.rui`, but still compared for changes.
    Other,
}

#[derive(Clone, Debug)]
pub struct Field {
    pub name: String,
    pub public: bool,
    pub ty: RustTy,
    /// `#[rui(max = N)]`.
    pub max: Option<usize>,
}

/// What a method body reads from `self`.
#[derive(Clone, Debug, PartialEq)]
pub enum Read {
    Field(String),
    Call(String),
}

#[derive(Clone, Debug)]
pub struct Method {
    pub name: String,
    pub public: bool,
    /// `Some(false)`: `&self`; `Some(true)`: `&mut self`; `None`: no `self`.
    pub mutable: Option<bool>,
    pub args: Vec<RustTy>,
    pub ret: Option<RustTy>,
    /// It returns a `Result`.
    pub fallible: bool,
    pub reads: Vec<Read>,
    /// Uses `self` other than `self.name`: depends on everything.
    pub opaque: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// A store, with the name `.rui` files use for it.
    Store(String),
    Item,
    Other,
}

#[derive(Clone, Debug)]
pub struct Struct {
    pub name: String,
    pub kind: Kind,
    pub public: bool,
    pub generic: bool,
    pub fields: Vec<Field>,
    pub methods: Vec<Method>,
    /// Where it is declared: file and line.
    pub file: String,
    pub line: usize,
}

/// One `<rscript>`: its code, and where the code starts in `file`.
#[derive(Clone, Debug)]
pub struct Source<'s> {
    pub code: &'s str,
    pub file: &'s str,
    /// 1-based line of the code's first line in `file`.
    pub line: usize,
}

/// A syntax error: file, line, column, message.
pub type SyntaxError = (String, usize, usize, String);

/// Reads every struct and inherent impl in `sources`.
pub fn read(sources: &[Source]) -> Result<Vec<Struct>, SyntaxError> {
    let mut structs: Vec<Struct> = Vec::new();
    let mut impls = Vec::new();
    for s in sources {
        let file = syn::parse_file(s.code).map_err(|e| {
            let at = e.span().start();
            (
                s.file.to_string(),
                s.line + at.line - 1,
                at.column + 1,
                e.to_string(),
            )
        })?;
        for item in file.items {
            match item {
                Item::Struct(st) => structs.push(read_struct(&st, s)),
                Item::Impl(im) if im.trait_.is_none() => {
                    if let Type::Path(p) = &*im.self_ty {
                        if let Some(last) = p.path.segments.last() {
                            impls.push((last.ident.to_string(), im.items.clone()));
                        }
                    }
                }
                _ => {}
            }
        }
    }
    for (name, items) in impls {
        let Some(st) = structs.iter_mut().find(|s| s.name == name) else {
            continue;
        };
        for it in items {
            if let ImplItem::Fn(f) = it {
                st.methods.push(read_method(&f));
            }
        }
    }
    Ok(structs)
}

fn public(v: &Visibility) -> bool {
    // `pub` and `pub(crate)` / `pub(super)` all reach the generated code.
    !matches!(v, Visibility::Inherited)
}

fn read_struct(st: &syn::ItemStruct, s: &Source) -> Struct {
    let name = st.ident.to_string();
    let mut kind = Kind::Other;
    let mut rename = None;
    for a in &st.attrs {
        if a.path().is_ident("derive") {
            let _ = a.parse_nested_meta(|m| {
                match m
                    .path
                    .segments
                    .last()
                    .map(|s| s.ident.to_string())
                    .as_deref()
                {
                    Some("Store") => kind = Kind::Store(String::new()),
                    Some("Item") if kind == Kind::Other => kind = Kind::Item,
                    _ => {}
                }
                Ok(())
            });
        } else if a.path().is_ident("rui") {
            let _ = a.parse_nested_meta(|m| {
                if m.path.is_ident("name") {
                    let v: syn::LitStr = m.value()?.parse()?;
                    rename = Some(v.value());
                }
                Ok(())
            });
        }
    }
    if let Kind::Store(n) = &mut kind {
        *n = rename.unwrap_or_else(|| snake(&name));
    }
    let mut fields = Vec::new();
    if let Fields::Named(f) = &st.fields {
        for f in &f.named {
            let mut max = None;
            for a in f.attrs.iter().filter(|a| a.path().is_ident("rui")) {
                let _ = a.parse_nested_meta(|m| {
                    if m.path.is_ident("max") {
                        let v: syn::LitInt = m.value()?.parse()?;
                        max = v.base10_parse().ok();
                    } else if m.input.peek(syn::Token![=]) {
                        let _: syn::Expr = m.value()?.parse()?;
                    }
                    Ok(())
                });
            }
            fields.push(Field {
                name: f.ident.as_ref().map(|i| i.to_string()).unwrap_or_default(),
                public: public(&f.vis),
                ty: classify(&f.ty),
                max,
            });
        }
    }
    Struct {
        name,
        kind,
        public: public(&st.vis),
        generic: !st.generics.params.is_empty(),
        fields,
        methods: Vec::new(),
        file: s.file.to_string(),
        line: s.line + st.ident.span().start().line - 1,
    }
}

fn read_method(f: &syn::ImplItemFn) -> Method {
    let mut mutable = None;
    let mut args = Vec::new();
    for a in &f.sig.inputs {
        match a {
            FnArg::Receiver(r) if r.reference.is_some() => mutable = Some(r.mutability.is_some()),
            FnArg::Receiver(_) => mutable = Some(true),
            FnArg::Typed(t) => args.push(classify(&t.ty)),
        }
    }
    let ret = match &f.sig.output {
        ReturnType::Default => None,
        ReturnType::Type(_, t) => Some(classify(t)),
    };
    let fallible = matches!(&f.sig.output, ReturnType::Type(_, t)
        if matches!(&**t, Type::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == "Result")));
    let mut reads = Vec::new();
    let mut opaque = false;
    scan(f.block.to_token_stream(), &mut reads, &mut opaque);
    Method {
        name: f.sig.ident.to_string(),
        public: public(&f.vis),
        mutable,
        args,
        ret,
        fallible,
        reads,
        opaque,
    }
}

/// Finds `self.name` (a field) and `self.name(...)` (a method call).
fn scan(ts: TokenStream, reads: &mut Vec<Read>, opaque: &mut bool) {
    let toks: Vec<TokenTree> = ts.into_iter().collect();
    for (i, t) in toks.iter().enumerate() {
        match t {
            TokenTree::Group(g) => scan(g.stream(), reads, opaque),
            TokenTree::Ident(id) if id == "self" => {
                let dot =
                    matches!(toks.get(i + 1), Some(TokenTree::Punct(p)) if p.as_char() == '.');
                match (dot, toks.get(i + 2)) {
                    (true, Some(TokenTree::Ident(name))) => {
                        let call = matches!(toks.get(i + 3), Some(TokenTree::Group(g)) if g.delimiter() == proc_macro2::Delimiter::Parenthesis);
                        let r = if call {
                            Read::Call(name.to_string())
                        } else {
                            Read::Field(name.to_string())
                        };
                        if !reads.contains(&r) {
                            reads.push(r);
                        }
                    }
                    _ => *opaque = true,
                }
            }
            _ => {}
        }
    }
}

/// The last path segment's name, and its generic type arguments.
fn last(p: &syn::TypePath) -> Option<(String, Vec<&Type>)> {
    let seg = p.path.segments.last()?;
    let args = match &seg.arguments {
        syn::PathArguments::AngleBracketed(a) => a
            .args
            .iter()
            .filter_map(|g| match g {
                syn::GenericArgument::Type(t) => Some(t),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    Some((seg.ident.to_string(), args))
}

fn classify(ty: &Type) -> RustTy {
    match ty {
        Type::Paren(p) => classify(&p.elem),
        Type::Group(g) => classify(&g.elem),
        // Only text is read through a reference: `&str`, `&String`.
        Type::Reference(r) => match classify(&r.elem) {
            RustTy::Text { .. } => RustTy::Text { owned: false },
            RustTy::Other if matches!(&*r.elem, Type::Path(p) if p.path.is_ident("str")) => {
                RustTy::Text { owned: false }
            }
            _ => RustTy::Other,
        },
        Type::Array(a) => {
            let four = matches!(&a.len, syn::Expr::Lit(l) if matches!(&l.lit, syn::Lit::Int(n) if n.base10_digits() == "4"));
            if four && classify(&a.elem) == (RustTy::Num { exact: true }) {
                RustTy::Color
            } else {
                RustTy::Other
            }
        }
        Type::Path(p) => match last(p) {
            Some((n, args)) => match (n.as_str(), args.as_slice()) {
                ("f32", _) => RustTy::Num { exact: true },
                (
                    "f64" | "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32"
                    | "u64" | "u128" | "usize",
                    _,
                ) => RustTy::Num { exact: false },
                ("bool", _) => RustTy::Bool,
                ("String", _) => RustTy::Text { owned: true },
                ("Cow", _) => RustTy::Text { owned: false },
                ("Color", _) => RustTy::Color,
                ("Vec", [Type::Path(ip)]) => {
                    last(ip).map_or(RustTy::Other, |(n, _)| RustTy::List(n))
                }
                _ => RustTy::Other,
            },
            None => RustTy::Other,
        },
        _ => RustTy::Other,
    }
}

/// `SystemStats` -> `system_stats`.
pub fn snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}
