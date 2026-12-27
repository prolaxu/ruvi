//! Reads the Rust in `<rscript>` blocks: which structs are stores
//! (`#[derive(ruvi::Store)]`) and list items, their fields, getters (`&self`
//! methods) and actions (`&mut self` methods), and a component's
//! `#[derive(ruvi::Props)]` struct and `#[derive(ruvi::Emits)]` enum. Only the
//! shape is read here; rustc compiles the code itself.

use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use syn::ext::IdentExt;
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
    /// `ruvi::Color` / `[f32; 4]`.
    Color,
    /// `Vec<Item>`.
    List(String),
    /// Another type by its name: a list's item, if a struct has that name.
    Named(String),
    /// A reference to one, `&Row`: what a method can take.
    Ref(String),
    /// `Option<T>`: a prop that can be left out.
    Option(Box<RustTy>),
    /// Anything else: not usable in `.rui`, but still compared for changes.
    Other,
}

#[derive(Clone, Debug)]
pub struct Field {
    pub name: String,
    pub public: bool,
    pub ty: RustTy,
    /// `#[ruvi(max = N)]`.
    pub max: Option<usize>,
    /// `#[ruvi(default = ...)]` on a prop, as `.rui` text: `"primary"` is
    /// `primary`, `false` is `false`.
    pub default: Option<String>,
    /// `#[ruvi(from = "list table")]` on a prop: the components around that
    /// it takes its value from when it isn't given.
    pub from: Vec<String>,
    /// `#[ruvi(each = "carousel-slide.name")]`: a line for each such element
    /// that a use holds, with what the attribute is.
    pub each: Option<(String, String)>,
    /// `#[ruvi(start)]` on a prop that the component changes: a fixed value
    /// is what it starts with, and then it is the component's own.
    pub start: bool,
    /// Its line in the file.
    pub line: usize,
    /// A `computed` list, worked out again after every change; see `setup`.
    pub computed: bool,
    /// What is wrong in its `#[ruvi(...)]`: said for a prop; for others the
    /// derive says it.
    pub wrong: Option<String>,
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

/// An event a component sends: `Saved`, `Picked(i32)` with a value, or
/// `Moved(usize, usize)` with several.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub name: String,
    /// What `$event` is in its handler; `Other` if that can't be read.
    pub values: Vec<RustTy>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// A store, with the name `.rui` files use for it.
    Store(String),
    Item,
    /// A component's props, like Vue's `defineProps`.
    Props,
    /// A component's events, like Vue's `defineEmits`: an enum, whose
    /// variants are its events (`ValueChanged` is `value-changed`).
    Emits(Vec<Event>),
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
    /// Its first line (with attributes and docs) and last line.
    pub lines: (usize, usize),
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
                Item::Enum(en) if derives(&en.attrs, "Emits") => structs.push(read_emits(&en, s)),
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
                    Some("Props") => kind = Kind::Props,
                    Some("Item") if kind == Kind::Other => kind = Kind::Item,
                    _ => {}
                }
                Ok(())
            });
        } else if a.path().is_ident("ruvi") {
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
            let mut default = None;
            let mut from = Vec::new();
            let mut each = None;
            let mut start = false;
            let mut wrong = None;
            for a in f.attrs.iter().filter(|a| a.path().is_ident("ruvi")) {
                let r = a.parse_nested_meta(|m| {
                    if kind == Kind::Props
                        && !["default", "from", "start", "each"].iter().any(|k| m.path.is_ident(k))
                    {
                        return Err(m.error(
                            "a prop takes #[ruvi(default = ...)], #[ruvi(from = \"...\")] and #[ruvi(start)]",
                        ));
                    }
                    if m.path.is_ident("start") {
                        start = true;
                    } else if m.path.is_ident("max") {
                        let v: syn::LitInt = m.value()?.parse()?;
                        max = v.base10_parse().ok();
                    } else if m.input.peek(syn::Token![=]) {
                        let e: syn::Expr = m.value()?.parse()?;
                        if m.path.is_ident("default") {
                            default = Some(ruvi_text(&e));
                        } else if m.path.is_ident("from") {
                            let tags = ruvi_text(&e);
                            from = tags.split_whitespace().map(str::to_string).collect();
                        } else if m.path.is_ident("each") {
                            let what = ruvi_text(&e);
                            let Some((tag, attr)) = what.split_once('.') else {
                                return Err(m.error("write #[ruvi(each = \"element.attribute\")]"));
                            };
                            each = Some((tag.to_string(), attr.to_string()));
                        }
                    }
                    Ok(())
                });
                wrong = wrong.or(r.err().map(|e| e.to_string()));
            }
            fields.push(Field {
                // `r#type` is written `type`.
                name: f
                    .ident
                    .as_ref()
                    .map(|i| i.unraw().to_string())
                    .unwrap_or_default(),
                public: public(&f.vis),
                ty: classify(&f.ty),
                max,
                default,
                from,
                each,
                wrong,
                line: s.line + f.ident.as_ref().map_or(1, |i| i.span().start().line) - 1,
                start,
                computed: f.attrs.iter().any(is_computed),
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
        lines: lines_of(st, s),
    }
}

/// Whether `attrs` has `#[derive(..., name)]` (as `name` or `ruvi::name`).
fn derives(attrs: &[syn::Attribute], name: &str) -> bool {
    let mut found = false;
    for a in attrs.iter().filter(|a| a.path().is_ident("derive")) {
        let _ = a.parse_nested_meta(|m| {
            found |= m.path.segments.last().is_some_and(|s| s.ident == name);
            Ok(())
        });
    }
    found
}

/// The first and last line of an item, its attributes included.
fn lines_of(item: &impl ToTokens, s: &Source) -> (usize, usize) {
    let toks = item.to_token_stream();
    let (mut lo, mut hi) = (usize::MAX, 0);
    for t in toks {
        let span = t.span();
        lo = lo.min(span.start().line);
        hi = hi.max(span.end().line);
    }
    (s.line + lo - 1, s.line + hi - 1)
}

/// A `#[ruvi(default = ...)]` value as `.rui` text.
fn ruvi_text(e: &syn::Expr) -> String {
    match e {
        syn::Expr::Lit(l) => match &l.lit {
            syn::Lit::Str(v) => v.value(),
            syn::Lit::Bool(b) => b.value.to_string(),
            syn::Lit::Int(n) => n.base10_digits().to_string(),
            syn::Lit::Float(n) => n.base10_digits().to_string(),
            other => other.to_token_stream().to_string(),
        },
        syn::Expr::Unary(u) if matches!(u.op, syn::UnOp::Neg(_)) => {
            format!("-{}", ruvi_text(&u.expr))
        }
        other => other.to_token_stream().to_string(),
    }
}

fn read_emits(en: &syn::ItemEnum, s: &Source) -> Struct {
    let event = |v: &syn::Variant| Event {
        name: snake(&v.ident.to_string()).replace('_', "-"),
        values: match &v.fields {
            Fields::Unit => Vec::new(),
            Fields::Unnamed(f) => f.unnamed.iter().map(|f| classify(&f.ty)).collect(),
            Fields::Named(_) => vec![RustTy::Other],
        },
    };
    let events = en.variants.iter().map(event).collect();
    Struct {
        name: en.ident.to_string(),
        kind: Kind::Emits(events),
        public: public(&en.vis),
        generic: false,
        fields: Vec::new(),
        methods: Vec::new(),
        file: s.file.to_string(),
        line: s.line + en.ident.span().start().line - 1,
        lines: lines_of(en, s),
    }
}

fn read_method(f: &syn::ImplItemFn) -> Method {
    let mut mutable = None;
    let mut args = Vec::new();
    // `T` of `fn show<T>(&mut self, rows: &[T])` is no struct of that name.
    let any = |t: RustTy| match t {
        RustTy::List(n) if f.sig.generics.type_params().any(|p| p.ident == n) => {
            RustTy::List("_".into())
        }
        t => t,
    };
    for a in &f.sig.inputs {
        match a {
            FnArg::Receiver(r) if r.reference.is_some() => mutable = Some(r.mutability.is_some()),
            FnArg::Receiver(_) => mutable = Some(true),
            FnArg::Typed(t) => args.push(any(classify(&t.ty))),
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

/// `ruvi::Column`, which an app's own `Column` isn't.
pub const COLUMN: &str = "ruvi::Column";

/// The name of the struct that a list's items are.
fn item(p: &syn::TypePath) -> Option<String> {
    let mut all = p.path.segments.iter().rev().map(|s| s.ident.to_string());
    let name = all.next()?;
    Some(
        match name == "Column" && all.next().as_deref() == Some("ruvi") {
            true => COLUMN.into(),
            false => name,
        },
    )
}

/// What `.rui` files can read of a `ruvi::Column`.
pub fn column() -> Struct {
    const CODE: &str = "#[derive(ruvi::Item)] pub struct Column { pub name: String, pub label: String, pub field: String, pub format: String, pub align: String, pub width: f32, pub sortable: bool, pub hidden: bool } impl Column { pub fn shows(&self) -> &str { &self.name } }";
    let source = Source {
        code: CODE,
        file: "ruvi::Column",
        line: 1,
    };
    let st = read(&[source]).ok().and_then(|all| all.into_iter().next());
    Struct {
        name: COLUMN.into(),
        ..st.expect("it is Rust")
    }
}

/// `#[doc = "ruvi: computed"]`, which `setup` puts on such a field.
fn is_computed(a: &syn::Attribute) -> bool {
    let syn::Meta::NameValue(m) = &a.meta else {
        return false;
    };
    m.path.is_ident("doc")
        && matches!(&m.value, syn::Expr::Lit(l) if matches!(&l.lit, syn::Lit::Str(s) if s.value() == crate::setup::COMPUTED))
}

pub fn classify(ty: &Type) -> RustTy {
    match ty {
        Type::Paren(p) => classify(&p.elem),
        Type::Group(g) => classify(&g.elem),
        // Only text is read through a reference: `&str`, `&String`.
        Type::Reference(r) => match classify(&r.elem) {
            RustTy::Text { .. } => RustTy::Text { owned: false },
            RustTy::Other if matches!(&*r.elem, Type::Path(p) if p.path.is_ident("str")) => {
                RustTy::Text { owned: false }
            }
            RustTy::Named(n) => RustTy::Ref(n),
            _ => match &*r.elem {
                Type::Slice(s) => match &*s.elem {
                    Type::Path(p) => item(p).map_or(RustTy::Other, RustTy::List),
                    _ => RustTy::Other,
                },
                _ => RustTy::Other,
            },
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
                // A prop that takes any list: its component names the fields.
                ("Vec", [Type::Infer(_)]) => RustTy::List("_".into()),
                ("Vec", [Type::Path(ip)]) => item(ip).map_or(RustTy::Other, RustTy::List),
                ("Option", [t]) => RustTy::Option(Box::new(classify(t))),
                (n, []) if n != "str" => RustTy::Named(n.to_string()),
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
