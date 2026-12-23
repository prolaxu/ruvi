//! State the way Vue's `<script setup>` has it:
//!
//! ```text
//! let count = ref(0);
//! let double: i32 = computed(|| count * 2);
//! fn add() { count += 1; }
//! watch(count, |new, old| println!("{old} -> {new}"));
//! on_mounted(|| count = 5);
//! ```
//!
//! An `<rscript>` with a `let` at its top is rewritten, before anything reads
//! it, into the store it stands for: a struct with a field per `ref`, a getter
//! per `computed` and an action per `fn`. The code is edited in place, line by
//! line, so rustc's messages point into the `.rui` file.

use std::collections::{BTreeMap, HashSet};
use std::ops::Range;

use proc_macro2::{Delimiter, Span, TokenStream, TokenTree};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Expr, Pat, Type};

use crate::rust::{classify, RustTy};

/// Line, column and what is wrong.
type Fail = (usize, usize, String);

fn fail<T>(at: Span, message: impl Into<String>) -> Result<T, Fail> {
    let p = at.start();
    Err((p.line, p.column + 1, message.into()))
}

/// What a name declared at the top of the script is.
#[derive(Clone, PartialEq)]
enum Name {
    /// A field: a `ref`, or a computed list.
    Field(RustTy),
    /// A `computed` value: a getter.
    Computed,
    /// A `fn`.
    Fn,
}

/// `let name: ty = ref(value);` and the like.
struct Let {
    name: String,
    ty: String,
    rust: RustTy,
    /// `#[ruvi(max = 500)]`.
    attrs: String,
    /// From its first attribute to its `;`.
    all: Range<usize>,
    /// The value, or the closure's body.
    value: Range<usize>,
    expr: Expr,
    computed: bool,
}

/// Marks a `computed` list's field: setting its items would be undone.
pub const COMPUTED: &str = "ruvi: computed";

struct Watch {
    name: String,
    params: Vec<String>,
    all: Range<usize>,
    value: Range<usize>,
    body: Expr,
}

/// The store `code` stands for, as Rust, if it is written this way. `ty` is
/// the struct's name and `name` the store's.
pub fn expand(code: &str, ty: &str, name: &str) -> Result<Option<String>, Fail> {
    // What isn't Rust is reported when it is read as Rust.
    let Ok(tokens) = code.parse::<TokenStream>() else {
        return Ok(None);
    };
    let parts = split(tokens);
    if !parts.iter().any(|p| p.key == "let") {
        return Ok(None);
    }

    let (mut lets, mut watches, mut mounted, mut fns) = (vec![], vec![], vec![], vec![]);
    let mut known: BTreeMap<String, Name> = BTreeMap::new();
    let mut types: BTreeMap<String, String> = BTreeMap::new();
    for p in parts {
        match p.key.as_str() {
            "let" => {
                let l = read_let(code, &p, &types)?;
                let list = matches!(l.rust, RustTy::List(_));
                let kind = match l.computed && !list {
                    true => Name::Computed,
                    false => Name::Field(l.rust.clone()),
                };
                if known.insert(l.name.clone(), kind).is_some() {
                    return fail(p.span(), format!("'{}' is declared twice", l.name));
                }
                types.insert(l.name.clone(), l.ty.clone());
                lets.push(l);
            }
            "fn" => {
                let f: syn::ItemFn = match syn::parse2(p.stream()) {
                    Ok(f) => f,
                    Err(e) => return fail(e.span(), format!("Rust syntax: {e}")),
                };
                known.insert(f.sig.ident.to_string(), Name::Fn);
                fns.push(f);
            }
            "watch" => watches.push(read_watch(&p)?),
            "on_mounted" => {
                let (all, args) = call(&p)?;
                let [f] = &args[..] else {
                    return fail(p.span(), "on_mounted takes a closure: on_mounted(|| load());");
                };
                let (_, body) = closure(f)?;
                mounted.push((all, bytes(&body), body));
            }
            "" => {
                return fail(
                    p.span(),
                    "only declarations go here: let x = ref(...), let y: T = computed(|| ...), fn, watch(...), on_mounted(...), struct and use; code goes in a fn",
                )
            }
            _ => {}
        }
    }

    // A function that only works with what it is given stays one, so that the
    // methods of items can call it too.
    let looks: Vec<Look> = fns.iter().map(|f| Look::of(&known, f)).collect();
    for (f, l) in fns.iter().zip(&looks) {
        let value = !matches!(f.sig.output, syn::ReturnType::Default);
        if value && !l.uses && !f.sig.inputs.is_empty() {
            known.remove(&f.sig.ident.to_string());
        }
    }
    // One that returns a value is a getter, unless it changes something,
    // itself or by calling another.
    let result = |f: &syn::ItemFn| matches!(&f.sig.output, syn::ReturnType::Type(_, t) if matches!(&**t, Type::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == "Result")));
    let mut changes: HashSet<String> = HashSet::new();
    loop {
        let before = changes.len();
        for (f, l) in fns.iter().zip(&looks) {
            let plain = matches!(f.sig.output, syn::ReturnType::Default) || result(f);
            if plain || l.changes || l.calls.iter().any(|c| changes.contains(c)) {
                changes.insert(f.sig.ident.to_string());
            }
        }
        if changes.len() == before {
            break;
        }
    }

    let mut edits = Edits::default();
    let mut fields = String::new();
    let mut refresh = String::new();
    for l in &lets {
        let Let { name, ty: t, .. } = l;
        let list = matches!(l.rust, RustTy::List(_));
        let head = match (l.computed, list) {
            (true, false) => format!("impl {ty} {{ pub fn {name}(&self) -> {t} {{ "),
            (true, true) => {
                refresh += &format!(
                    "let v = self.ruvi_compute_{name}(); if v != self.{name} {{ self.{name} = v; }} "
                );
                format!("impl {ty} {{ fn ruvi_compute_{name}(&self) -> {t} {{ ")
            }
            _ => format!("impl {ty} {{ fn ruvi_start_{name}() -> {t} {{ "),
        };
        if !l.computed {
            fields += &format!(
                "{} #[ruvi(default = {ty}::ruvi_start_{name}())] pub {name}: {t}, ",
                l.attrs
            );
        } else if list {
            fields += &format!("#[doc = {COMPUTED:?}] {} pub {name}: {t}, ", l.attrs);
        }
        let (before, after) = match (&l.rust, &l.expr) {
            (RustTy::Text { owned: true }, Expr::Lit(_)) => ("::std::string::String::from(", ")"),
            (RustTy::Num { .. }, e) if !l.computed && is_number(e) => ("", ""),
            _ => ("", ""),
        };
        let cast = match (&l.rust, &l.expr) {
            // `let x: f32 = ref(0)`.
            (RustTy::Num { .. }, e) if is_number(e) => format!(" as {t}"),
            _ => String::new(),
        };
        edits.replace(code, l.all.start..l.value.start, head + before);
        edits.replace(code, l.value.end..l.all.end, format!("{after}{cast} }} }}"));
        if l.computed {
            Rewrite::new(&known, &mut edits).visit_expr(&l.expr);
        }
    }
    let mut watched = String::new();
    for (k, w) in watches.iter().enumerate() {
        let Some(t) = types.get(&w.name) else {
            return fail(
                w.body.span(),
                format!(
                    "watch(...) follows a ref or a computed, and '{}' is neither",
                    w.name
                ),
            );
        };
        let now = match known.get(&w.name) {
            Some(Name::Computed) => format!("self.{}()", w.name),
            _ => format!("self.{}.clone()", w.name),
        };
        fields += &format!("ruvi_was_{k}: ::std::option::Option<{t}>, ");
        watched += &format!(
            "let now = {now}; if self.ruvi_was_{k}.as_ref() != ::std::option::Option::Some(&now) {{ if let ::std::option::Option::Some(old) = self.ruvi_was_{k}.replace(now.clone()) {{ self.ruvi_watch_{k}(now, old); again = true; }} }} "
        );
        let param = |i: usize| w.params.get(i).map_or("_", String::as_str);
        let head = format!(
            "impl {ty} {{ fn ruvi_watch_{k}(&mut self, {}: {t}, {}: {t}) {{ ",
            param(0),
            param(1)
        );
        edits.replace(code, w.all.start..w.value.start, head);
        edits.replace(code, w.value.end..w.all.end, "; } }".into());
        let mut r = Rewrite::new(&known, &mut edits);
        r.scopes.push(w.params.iter().cloned().collect());
        r.visit_expr(&w.body);
    }
    if mounted.len() > 1 {
        let (_, _, second) = &mounted[1];
        return fail(
            second.span(),
            "on_mounted is already there; put both in one",
        );
    }
    for (all, value, body) in &mounted {
        let head = format!("impl {ty} {{ pub fn init(&mut self) {{ ");
        edits.replace(code, all.start..value.start, head);
        edits.replace(code, value.end..all.end, "; } }".into());
        Rewrite::new(&known, &mut edits).visit_expr(body);
    }
    for f in &fns {
        let id = f.sig.ident.to_string();
        if !known.contains_key(&id) {
            continue;
        }
        let whole = bytes(f);
        edits.insert(whole.start, format!("impl {ty} {{ "));
        if matches!(f.vis, syn::Visibility::Inherited) {
            edits.insert(f.sig.fn_token.span.byte_range().start, "pub ".into());
        }
        let this = match changes.contains(&id) {
            true => "&mut self",
            false => "&self",
        };
        let comma = if f.sig.inputs.is_empty() { "" } else { ", " };
        let open = f.sig.paren_token.span.open().byte_range().end;
        edits.insert(open, format!("{this}{comma}"));
        edits.insert(whole.end, " }".into());
        Rewrite::new(&known, &mut edits).visit_item_fn(f);
    }

    let mut out =
        format!("#[derive(::ruvi::Store)] #[ruvi(name = {name:?})] pub struct {ty} {{ {fields}}} ");
    if !refresh.is_empty() || !watched.is_empty() {
        out += &format!("impl {ty} {{ pub fn ruvi_refresh(&mut self) {{ ");
        out += &match watched.is_empty() {
            true => refresh,
            // What a watcher changes can be watched too.
            false => format!("for _ in 0..100 {{ {refresh}let mut again = false; {watched}if !again {{ break; }} }} "),
        };
        out += "} } ";
    }
    // Before the first declaration, on its line.
    let first = lets.iter().map(|l| l.all.start).min().unwrap_or(0);
    Ok(Some(edits.apply(code, first, &out)))
}

/// One thing at the top of a script.
struct Part {
    /// `let`, `fn`, `watch`, `on_mounted`, another item's keyword, or "".
    key: String,
    tokens: Vec<TokenTree>,
}

impl Part {
    fn stream(&self) -> TokenStream {
        self.tokens.iter().cloned().collect()
    }

    fn span(&self) -> Span {
        let mut all = self.tokens.iter();
        let key = all.find(|t| matches!(t, TokenTree::Ident(i) if *i == self.key));
        key.unwrap_or(&self.tokens[0]).span()
    }

    fn range(&self) -> Range<usize> {
        let last = &self.tokens[self.tokens.len() - 1];
        self.tokens[0].span().byte_range().start..last.span().byte_range().end
    }
}

fn split(tokens: TokenStream) -> Vec<Part> {
    let mut out = Vec::new();
    let mut now: Vec<TokenTree> = Vec::new();
    let mut key: Option<String> = None;
    let mut attr = false;
    for t in tokens {
        match &t {
            TokenTree::Punct(p) if key.is_none() && (p.as_char() == '#' || p.as_char() == '!') => {
                attr = true;
            }
            TokenTree::Group(_) if attr && key.is_none() => attr = false,
            TokenTree::Ident(i) if key.is_none() => match i.to_string().as_str() {
                "pub" | "async" | "unsafe" | "extern" | "crate" => {}
                k @ ("let" | "fn" | "watch" | "on_mounted" | "use" | "const" | "static"
                | "type" | "struct" | "enum" | "impl" | "trait" | "mod" | "union"
                | "macro_rules") => key = Some(k.into()),
                _ => key = Some(String::new()),
            },
            // `const fn`.
            TokenTree::Ident(i) if key.as_deref() == Some("const") && *i == "fn" => {
                key = Some("fn".into())
            }
            _ => {}
        }
        let brace = matches!(&t, TokenTree::Group(g) if g.delimiter() == Delimiter::Brace);
        let semi = matches!(&t, TokenTree::Punct(p) if p.as_char() == ';');
        now.push(t);
        let blocks = matches!(
            key.as_deref(),
            Some("fn" | "struct" | "enum" | "impl" | "trait" | "mod" | "union" | "macro_rules")
        );
        if key.is_some() && (semi || brace && blocks) {
            out.push(Part {
                key: key.take().unwrap_or_default(),
                tokens: std::mem::take(&mut now),
            });
        }
    }
    if !now.is_empty() {
        out.push(Part {
            key: key.unwrap_or_default(),
            tokens: now,
        });
    }
    out
}

fn bytes(t: &impl quote::ToTokens) -> Range<usize> {
    // `span()` covers only the first token outside nightly's macros.
    let toks = t.to_token_stream();
    let (mut a, mut b) = (usize::MAX, 0);
    for t in toks {
        let r = t.span().byte_range();
        a = a.min(r.start);
        b = b.max(r.end);
    }
    a..b
}

fn read_let(code: &str, p: &Part, types: &BTreeMap<String, String>) -> Result<Let, Fail> {
    const HOW: &str =
        "state is declared as let count = ref(0); or let double: i32 = computed(|| count * 2);";
    let at = p
        .tokens
        .iter()
        .position(|t| matches!(t, TokenTree::Ident(i) if *i == "let"));
    let at = at.unwrap_or(0);
    let attrs = &p.tokens[..at];
    let mut rest = p.tokens[at + 1..].iter().peekable();
    if matches!(rest.peek(), Some(TokenTree::Ident(i)) if *i == "mut") {
        rest.next();
    }
    let Some(TokenTree::Ident(name)) = rest.next() else {
        return fail(p.span(), HOW);
    };
    let mut ty: Vec<TokenTree> = Vec::new();
    if matches!(rest.peek(), Some(TokenTree::Punct(c)) if c.as_char() == ':') {
        rest.next();
        // `Option<Box<dyn Fn() -> i32>>` has a `>` of its own, but no `=`.
        while let Some(t) =
            rest.next_if(|t| !matches!(t, TokenTree::Punct(c) if c.as_char() == '='))
        {
            ty.push(t.clone());
        }
    }
    let rest: Vec<&TokenTree> = rest.collect();
    let (what, args) = match &rest[..] {
        [_, TokenTree::Ident(w), TokenTree::Group(g), TokenTree::Punct(_)]
            if ["ref", "reactive", "computed"].contains(&w.to_string().as_str()) =>
        {
            (w.to_string(), g)
        }
        _ => return fail(name.span(), HOW),
    };
    let computed = what == "computed";
    let expr: Expr = match syn::parse2(args.stream()) {
        Ok(e) => e,
        Err(e) if args.stream().is_empty() => {
            let _ = e;
            return fail(name.span(), format!("{what}() needs a value to start with"));
        }
        Err(e) => return fail(e.span(), format!("Rust syntax: {e}")),
    };
    let expr = match computed {
        true => match closure(&expr) {
            Ok((params, body)) if params.is_empty() => body,
            _ => {
                return fail(
                    name.span(),
                    "computed takes a closure: computed(|| count * 2)",
                )
            }
        },
        false => expr,
    };
    let text = |t: &[TokenTree]| match (t.first(), t.last()) {
        (Some(a), Some(b)) => {
            code[a.span().byte_range().start..b.span().byte_range().end].replace('\n', " ")
        }
        _ => String::new(),
    };
    let ty = match ty.is_empty() {
        false => text(&ty),
        true => match infer(&expr, types) {
            Some(t) => t,
            None => {
                return fail(
                    name.span(),
                    format!("say what '{name}' holds, like let {name}: Vec<Todo> = {what}(...)"),
                )
            }
        },
    };
    let rust = match syn::parse_str::<Type>(&ty) {
        Ok(t) => classify(&t),
        Err(e) => return fail(name.span(), format!("Rust syntax: {e}")),
    };
    // Doc comments stay out: they are attributes too.
    let mut kept = String::new();
    for pair in attrs.windows(2) {
        if let [TokenTree::Punct(_), TokenTree::Group(g)] = pair {
            let doc =
                matches!(g.stream().into_iter().next(), Some(TokenTree::Ident(i)) if i == "doc");
            if !doc {
                kept += &text(pair);
            }
        }
    }
    Ok(Let {
        name: name.to_string(),
        rust,
        ty,
        attrs: kept,
        all: p.range(),
        value: bytes(&expr),
        expr,
        computed,
    })
}

/// The type of a value, where it is plain to see.
fn infer(e: &Expr, types: &BTreeMap<String, String>) -> Option<String> {
    use syn::{BinOp, Lit, UnOp};
    let name = |p: &syn::Path| p.segments.last().map(|s| s.ident.to_string());
    Some(match e {
        Expr::Lit(l) => match &l.lit {
            Lit::Int(n) if n.suffix().is_empty() => "i32".into(),
            Lit::Int(n) => n.suffix().into(),
            Lit::Float(n) if n.suffix().is_empty() => "f32".into(),
            Lit::Float(n) => n.suffix().into(),
            Lit::Bool(_) => "bool".into(),
            Lit::Str(_) => "String".into(),
            _ => return None,
        },
        Expr::Paren(p) => return infer(&p.expr, types),
        Expr::Unary(u) if matches!(u.op, UnOp::Not(_)) => "bool".into(),
        Expr::Unary(u) => return infer(&u.expr, types),
        Expr::Cast(c) => quote::ToTokens::to_token_stream(&c.ty).to_string(),
        Expr::Binary(b) => match b.op {
            BinOp::Eq(_)
            | BinOp::Ne(_)
            | BinOp::Lt(_)
            | BinOp::Le(_)
            | BinOp::Gt(_)
            | BinOp::Ge(_)
            | BinOp::And(_)
            | BinOp::Or(_) => "bool".into(),
            // A literal takes the other side's type.
            _ => match (is_number(&b.left), is_number(&b.right)) {
                (true, false) => return infer(&b.right, types),
                _ => return infer(&b.left, types),
            },
        },
        Expr::Path(p) => types.get(&p.path.get_ident()?.to_string())?.clone(),
        Expr::Macro(m) if name(&m.mac.path)? == "format" => "String".into(),
        Expr::MethodCall(m) => match m.method.to_string().as_str() {
            "len" | "count" => "usize".into(),
            "is_empty" | "any" | "all" | "contains" | "starts_with" | "ends_with" | "is_some"
            | "is_none" => "bool".into(),
            "to_string" | "to_uppercase" | "to_lowercase" | "to_owned" if text(&m.receiver) => {
                "String".into()
            }
            "to_string" | "to_uppercase" | "to_lowercase" | "join" => "String".into(),
            _ => return None,
        },
        Expr::Call(c) => match &*c.func {
            // `String::new()`, `String::from("x")`.
            Expr::Path(p) if p.path.segments.len() == 2 => {
                let (of, f) = (&p.path.segments[0], &p.path.segments[1]);
                let own = ["new", "default", "from"].contains(&f.ident.to_string().as_str());
                let plain = of.ident == "String" || f.ident == "default" && of.arguments.is_empty();
                if !own || !plain {
                    return None;
                }
                of.ident.to_string()
            }
            _ => return None,
        },
        Expr::Struct(s) => name(&s.path)?,
        _ => return None,
    })
}

fn text(e: &Expr) -> bool {
    matches!(e, Expr::Lit(l) if matches!(l.lit, syn::Lit::Str(_)))
}

fn is_number(e: &Expr) -> bool {
    match e {
        Expr::Lit(l) => matches!(l.lit, syn::Lit::Int(_) | syn::Lit::Float(_)),
        Expr::Unary(u) => matches!(u.op, syn::UnOp::Neg(_)) && is_number(&u.expr),
        _ => false,
    }
}

/// `name(a, b);` as where it is and `[a, b]`.
fn call(p: &Part) -> Result<(Range<usize>, Vec<Expr>), Fail> {
    let group = p.tokens.iter().find_map(|t| match t {
        TokenTree::Group(g) if g.delimiter() == Delimiter::Parenthesis => Some(g),
        _ => None,
    });
    let Some(g) = group else {
        return fail(p.span(), format!("{} is called like a function", p.key));
    };
    let args = syn::parse::Parser::parse2(
        syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated,
        g.stream(),
    );
    match args {
        Ok(a) => Ok((p.range(), a.into_iter().collect())),
        Err(e) => fail(e.span(), format!("Rust syntax: {e}")),
    }
}

/// `|a, b| body`.
fn closure(e: &Expr) -> Result<(Vec<String>, Expr), Fail> {
    let Expr::Closure(c) = e else {
        return fail(e.span(), "expected a closure, like || ...");
    };
    let mut params = Vec::new();
    for p in &c.inputs {
        match p {
            Pat::Ident(i) => params.push(i.ident.to_string()),
            Pat::Wild(_) => params.push("_".into()),
            p => return fail(p.span(), "expected a name here"),
        }
    }
    Ok((params, (*c.body).clone()))
}

fn read_watch(p: &Part) -> Result<Watch, Fail> {
    const HOW: &str = "watch follows one ref or computed: watch(count, |new, old| ...);";
    let (all, args) = call(p)?;
    let [Expr::Path(of), f] = &args[..] else {
        return fail(p.span(), HOW);
    };
    let Some(name) = of.path.get_ident() else {
        return fail(p.span(), HOW);
    };
    let (params, body) = closure(f)?;
    if params.len() > 2 {
        return fail(p.span(), HOW);
    }
    Ok(Watch {
        name: name.to_string(),
        params,
        all,
        value: bytes(&body),
        body,
    })
}

#[derive(Default)]
struct Edits(Vec<(Range<usize>, String)>);

impl Edits {
    fn insert(&mut self, at: usize, text: String) {
        self.0.push((at..at, text));
    }

    /// Keeps the lines that `range` spans.
    fn replace(&mut self, code: &str, range: Range<usize>, text: String) {
        let lines = code[range.clone()].matches('\n').count();
        self.0.push((range, text + &"\n".repeat(lines)));
    }

    /// `code` with all of them, and `head` at `first` before the others there.
    fn apply(mut self, code: &str, first: usize, head: &str) -> String {
        self.0.sort_by_key(|(r, _)| (r.start, r.end));
        let mut out = String::with_capacity(code.len() * 2);
        let (mut at, mut head) = (0, Some(head));
        for (r, text) in self.0 {
            out.push_str(&code[at..r.start]);
            if r.start == first {
                out.push_str(head.take().unwrap_or(""));
            }
            out.push_str(&text);
            at = r.end;
        }
        out.push_str(&code[at..]);
        out
    }
}

/// What a `fn` does with the script's state.
#[derive(Default)]
struct Look {
    uses: bool,
    changes: bool,
    calls: Vec<String>,
}

impl Look {
    fn of(known: &BTreeMap<String, Name>, f: &syn::ItemFn) -> Look {
        let mut none = Edits::default();
        let mut r = Rewrite::new(known, &mut none);
        r.visit_item_fn(f);
        r.look
    }
}

/// Puts `self.` before the script's own names, where nothing nearer has the
/// same name.
struct Rewrite<'e> {
    known: &'e BTreeMap<String, Name>,
    edits: &'e mut Edits,
    scopes: Vec<HashSet<String>>,
    look: Look,
}

/// Methods that change what they are called on.
const CHANGING: &[&str] = &[
    "push",
    "push_str",
    "pop",
    "clear",
    "insert",
    "remove",
    "retain",
    "sort",
    "sort_by",
    "sort_by_key",
    "sort_unstable",
    "reverse",
    "truncate",
    "extend",
    "append",
    "drain",
    "dedup",
    "swap",
    "swap_remove",
    "iter_mut",
    "get_mut",
    "last_mut",
    "first_mut",
    "edit",
    "take",
    "replace",
    "entry",
];

/// Macros whose text can name variables: `"{count}"`.
const FORMATS: &[&str] = &[
    "format",
    "print",
    "println",
    "eprint",
    "eprintln",
    "write",
    "writeln",
    "panic",
    "assert",
    "assert_eq",
    "assert_ne",
    "debug_assert",
    "todo",
    "unimplemented",
    "unreachable",
];

impl<'e> Rewrite<'e> {
    fn new(known: &'e BTreeMap<String, Name>, edits: &'e mut Edits) -> Self {
        Rewrite {
            known,
            edits,
            scopes: Vec::new(),
            look: Look::default(),
        }
    }

    fn name(&self, id: &str) -> Option<&'e Name> {
        if self.scopes.iter().any(|s| s.contains(id)) {
            return None;
        }
        self.known.get(id)
    }

    fn scoped(&mut self, f: impl FnOnce(&mut Self)) {
        self.scopes.push(HashSet::new());
        f(self);
        self.scopes.pop();
    }

    fn bind(&mut self, p: &Pat) {
        struct Names<'s>(&'s mut HashSet<String>);
        impl<'a> Visit<'a> for Names<'_> {
            fn visit_pat_ident(&mut self, p: &'a syn::PatIdent) {
                self.0.insert(p.ident.to_string());
                visit::visit_pat_ident(self, p);
            }
        }
        if self.scopes.is_empty() {
            self.scopes.push(HashSet::new());
        }
        if let Some(s) = self.scopes.last_mut() {
            Names(s).visit_pat(p);
        }
    }

    /// The code for one of the script's names, as a value.
    fn value(id: &str, n: &Name) -> String {
        match n {
            Name::Computed => format!("self.{id}()"),
            _ => format!("self.{id}"),
        }
    }

    fn put(&mut self, id: &syn::Ident, called: bool) {
        let name = id.to_string();
        let Some(n) = self.name(&name) else { return };
        self.look.uses = true;
        let r = id.span().byte_range();
        self.edits.insert(r.start, "self.".into());
        if *n == Name::Computed && !called {
            self.edits.insert(r.end, "()".into());
        }
    }

    /// Whether `e` is (a part of) a field of the script's state.
    fn state(&self, e: &Expr) -> bool {
        match e {
            Expr::Path(p) => p
                .path
                .get_ident()
                .is_some_and(|i| matches!(self.name(&i.to_string()), Some(Name::Field(_)))),
            Expr::Field(f) => self.state(&f.base),
            Expr::Index(i) => self.state(&i.expr),
            Expr::Paren(p) => self.state(&p.expr),
            Expr::MethodCall(m) => self.state(&m.receiver),
            _ => false,
        }
    }

    fn tokens(&mut self, ts: TokenStream) {
        let all: Vec<TokenTree> = ts.into_iter().collect();
        for (i, t) in all.iter().enumerate() {
            match t {
                TokenTree::Group(g) => self.tokens(g.stream()),
                TokenTree::Ident(id) => {
                    let punct = |k: Option<usize>| match k.and_then(|k| all.get(k)) {
                        Some(TokenTree::Punct(p)) => p.as_char(),
                        _ => ' ',
                    };
                    let (b, bb) = (punct(i.checked_sub(1)), punct(i.checked_sub(2)));
                    let member = b == '.' && bb != '.' || b == ':' && bb == ':';
                    let label = punct(Some(i + 1)) == ':';
                    if !member && !label {
                        let called = matches!(all.get(i + 1), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis);
                        self.put(id, called);
                    }
                }
                _ => {}
            }
        }
    }
}

impl<'a> Visit<'a> for Rewrite<'_> {
    fn visit_item(&mut self, _: &'a syn::Item) {
        // A fn in a fn can't see the state either.
    }

    fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
        self.scoped(|s| {
            for a in &f.sig.inputs {
                if let syn::FnArg::Typed(t) = a {
                    s.bind(&t.pat);
                }
            }
            s.visit_block(&f.block);
        });
    }

    fn visit_block(&mut self, b: &'a syn::Block) {
        self.scoped(|s| visit::visit_block(s, b));
    }

    fn visit_local(&mut self, l: &'a syn::Local) {
        if let Some(i) = &l.init {
            self.visit_expr(&i.expr);
            if let Some((_, e)) = &i.diverge {
                self.visit_expr(e);
            }
        }
        self.bind(&l.pat);
    }

    fn visit_expr_closure(&mut self, c: &'a syn::ExprClosure) {
        self.scoped(|s| {
            c.inputs.iter().for_each(|p| s.bind(p));
            s.visit_expr(&c.body);
        });
    }

    fn visit_arm(&mut self, a: &'a syn::Arm) {
        self.scoped(|s| {
            s.bind(&a.pat);
            if let Some((_, g)) = &a.guard {
                s.visit_expr(g);
            }
            s.visit_expr(&a.body);
        });
    }

    fn visit_expr_for_loop(&mut self, f: &'a syn::ExprForLoop) {
        self.visit_expr(&f.expr);
        self.scoped(|s| {
            s.bind(&f.pat);
            s.visit_block(&f.body);
        });
    }

    fn visit_expr_if(&mut self, i: &'a syn::ExprIf) {
        self.scoped(|s| {
            s.visit_expr(&i.cond);
            s.visit_block(&i.then_branch);
        });
        if let Some((_, e)) = &i.else_branch {
            self.visit_expr(e);
        }
    }

    fn visit_expr_while(&mut self, w: &'a syn::ExprWhile) {
        self.scoped(|s| {
            s.visit_expr(&w.cond);
            s.visit_block(&w.body);
        });
    }

    fn visit_expr_let(&mut self, l: &'a syn::ExprLet) {
        self.visit_expr(&l.expr);
        self.bind(&l.pat);
    }

    fn visit_expr_assign(&mut self, a: &'a syn::ExprAssign) {
        self.look.changes |= self.state(&a.left);
        visit::visit_expr_assign(self, a);
    }

    fn visit_expr_binary(&mut self, b: &'a syn::ExprBinary) {
        use syn::BinOp::*;
        let sets = matches!(
            b.op,
            AddAssign(_)
                | SubAssign(_)
                | MulAssign(_)
                | DivAssign(_)
                | RemAssign(_)
                | BitXorAssign(_)
                | BitAndAssign(_)
                | BitOrAssign(_)
                | ShlAssign(_)
                | ShrAssign(_)
        );
        self.look.changes |= sets && self.state(&b.left);
        visit::visit_expr_binary(self, b);
    }

    fn visit_expr_reference(&mut self, r: &'a syn::ExprReference) {
        self.look.changes |= r.mutability.is_some() && self.state(&r.expr);
        visit::visit_expr_reference(self, r);
    }

    fn visit_expr_method_call(&mut self, m: &'a syn::ExprMethodCall) {
        let changing = CHANGING.contains(&m.method.to_string().as_str());
        self.look.changes |= changing && self.state(&m.receiver);
        visit::visit_expr_method_call(self, m);
    }

    /// `count.value`, as in Vue, is `count`.
    fn visit_expr_field(&mut self, f: &'a syn::ExprField) {
        let of = match &*f.base {
            Expr::Path(p) => p.path.get_ident(),
            _ => None,
        };
        let named = matches!(&f.member, syn::Member::Named(m) if m == "value");
        if let (Some(id), true) = (of, named) {
            let own = match self.name(&id.to_string()) {
                Some(Name::Field(t)) => !matches!(
                    t,
                    RustTy::Other | RustTy::Named(_) | RustTy::Ref(_) | RustTy::Option(_)
                ),
                Some(Name::Computed) => true,
                _ => false,
            };
            if own {
                self.put(id, false);
                let from = f.dot_token.span().byte_range().start;
                let to = f.member.span().byte_range().end;
                self.edits.0.push((from..to, String::new()));
                return;
            }
        }
        visit::visit_expr_field(self, f);
    }

    fn visit_expr_call(&mut self, c: &'a syn::ExprCall) {
        let id = match &*c.func {
            Expr::Path(p) => p.path.get_ident(),
            _ => None,
        };
        match id {
            Some(id) => {
                if self.name(&id.to_string()) == Some(&Name::Fn) {
                    self.look.calls.push(id.to_string());
                }
                self.put(id, true);
            }
            None => self.visit_expr(&c.func),
        }
        c.args.iter().for_each(|a| self.visit_expr(a));
    }

    fn visit_expr_path(&mut self, p: &'a syn::ExprPath) {
        if let (None, Some(id)) = (&p.qself, p.path.get_ident()) {
            self.put(id, false);
        }
    }

    /// `Todo { text }` takes a copy of `text`.
    fn visit_field_value(&mut self, f: &'a syn::FieldValue) {
        if f.colon_token.is_some() {
            return self.visit_expr(&f.expr);
        }
        let syn::Member::Named(id) = &f.member else {
            return;
        };
        let name = id.to_string();
        if let Some(n) = self.name(&name) {
            self.look.uses = true;
            let v = Self::value(&name, n);
            self.edits
                .insert(id.span().byte_range().end, format!(": {v}.clone()"));
        }
    }

    fn visit_macro(&mut self, m: &'a syn::Macro) {
        let last = m.path.segments.last().map(|s| s.ident.to_string());
        let formats = last.is_some_and(|n| FORMATS.contains(&n.as_str()));
        let args = m
            .parse_body_with(syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated);
        let mut given = HashSet::new();
        match &args {
            Ok(args) => {
                for a in args {
                    match a {
                        // `format!("{n}", n = count)`.
                        Expr::Assign(x) if formats => {
                            if let Expr::Path(p) = &*x.left {
                                given.extend(p.path.get_ident().map(|i| i.to_string()));
                            }
                            self.visit_expr(&x.right);
                        }
                        a => self.visit_expr(a),
                    }
                }
            }
            Err(_) => self.tokens(m.tokens.clone()),
        }
        if !formats {
            return;
        }
        let mut names = Vec::new();
        for t in m.tokens.clone() {
            if let TokenTree::Literal(l) = t {
                if let Ok(s) = syn::parse_str::<syn::LitStr>(&l.to_string()) {
                    names.extend(captures(&s.value()));
                }
            }
        }
        let Some(end) = m.tokens.clone().into_iter().last() else {
            return;
        };
        let comma = matches!(&end, TokenTree::Punct(p) if p.as_char() == ',');
        let mut extra = String::new();
        for id in names {
            if given.contains(&id) {
                continue;
            }
            if let Some(n) = self.name(&id) {
                self.look.uses = true;
                extra += &format!(", {id} = {}", Self::value(&id, n));
                given.insert(id);
            }
        }
        if !extra.is_empty() {
            let extra = match comma {
                true => extra[1..].to_string(),
                false => extra,
            };
            self.edits.insert(end.span().byte_range().end, extra);
        }
    }
}

/// The variables a format string names: `"{a} {b:>3} {{c}}"` -> a, b.
fn captures(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(i) = rest.find('{') {
        rest = &rest[i + 1..];
        if let Some(r) = rest.strip_prefix('{') {
            rest = r;
            continue;
        }
        let end = rest.find(['}', ':']).unwrap_or(rest.len());
        let name = rest[..end].trim();
        let word = name.chars().all(|c| c.is_alphanumeric() || c == '_');
        if word && name.starts_with(|c: char| c.is_alphabetic() || c == '_') {
            out.push(name.to_string());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::expand;

    /// Without the line of the struct, and with single spaces.
    fn body(code: &str) -> String {
        let out = expand(code, "S", "s").unwrap().unwrap();
        assert_eq!(out.lines().count(), code.lines().count(), "{out}");
        assert!(syn::parse_file(&out).is_ok(), "{out}");
        let out: Vec<&str> = out.split_whitespace().collect();
        out.join(" ")
    }

    fn message(code: &str) -> (usize, String) {
        let e = expand(code, "S", "s").unwrap_err();
        (e.0, e.2)
    }

    #[test]
    fn a_plain_script_is_left_alone() {
        assert!(expand("pub struct A; fn f() { let x = 1; }", "S", "s")
            .unwrap()
            .is_none());
    }

    #[test]
    fn refs_computed_and_fns_become_a_store() {
        let s = body("let count = ref(0);\nlet x: f32 = ref(2);\nlet name = ref(\"ada\");\nlet big = computed(|| count > 9);\nfn add(n: i32) { count += n; }");
        for part in [
            "#[ruvi(name = \"s\")] pub struct S {",
            "#[ruvi(default = S::ruvi_start_count())] pub count: i32,",
            "pub x: f32, #[ruvi(default = S::ruvi_start_name())] pub name: String,",
            "fn ruvi_start_x() -> f32 { 2 as f32 }",
            "fn ruvi_start_name() -> String { ::std::string::String::from(\"ada\") }",
            "pub fn big(&self) -> bool { self.count > 9 }",
            "pub fn add(&mut self, n: i32) { self.count += n; }",
        ] {
            assert!(s.contains(part), "{part}\n{s}");
        }
    }

    #[test]
    fn nearer_names_win() {
        let s = body("let n = ref(0);\nfn f(m: i32) { let a = n; let n = m; g(n); [1].iter().for_each(|n| g(n)); }\nfn h() { for n in 0..n { g(n) } if let Some(n) = x(n) { g(n) } else { g(n) } }");
        assert!(
            s.contains("{ let a = self.n; let n = m; g(n); [1].iter().for_each(|n| g(n)); }"),
            "{s}"
        );
        assert!(s.contains("{ for n in 0..self.n { g(n) } if let Some(n) = x(self.n) { g(n) } else { g(self.n) } }"), "{s}");
    }

    #[test]
    fn text_items_and_value() {
        let s = body("let t = ref(\"\");\nlet n = ref(0);\nlet d = computed(|| n * 2);\nfn f() { log(format!(\"{t} {{n}} {d:>3}\")); push(Todo { t, done: n.value > 1 }); println!(\"{}\", d); }");
        assert!(
            s.contains("format!(\"{t} {{n}} {d:>3}\", t = self.t, d = self.d())"),
            "{s}"
        );
        assert!(
            s.contains("Todo { t: self.t.clone(), done: self.n > 1 }"),
            "{s}"
        );
        assert!(s.contains("println!(\"{}\", self.d())"), "{s}");
    }

    #[test]
    fn what_a_fn_may_change() {
        let s = body("let v: Vec<i32> = ref(vec![]);\nfn last() -> i32 { v[0] }\nfn next() -> i32 { v.push(1); 2 }\nfn both() -> i32 { next() }\nfn twice(n: i32) -> i32 { n * 2 }\nfn save() -> Result<(), String> { Ok(()) }");
        assert!(s.contains("pub fn last(&self) -> i32 { self.v[0] }"), "{s}");
        assert!(
            s.contains("pub fn next(&mut self) -> i32 { self.v.push(1); 2 }"),
            "{s}"
        );
        assert!(
            s.contains("pub fn both(&mut self) -> i32 { self.next() }"),
            "{s}"
        );
        assert!(
            s.contains("} fn twice(n: i32) -> i32 { n * 2 }"),
            "a plain function: {s}"
        );
        assert!(s.contains("pub fn save(&mut self) -> Result"), "{s}");
    }

    #[test]
    fn watch_mounted_and_lists() {
        let s = body("let n = ref(0);\nlet all: Vec<A> = ref(vec![]);\n#[ruvi(max = 9)]\nlet some: Vec<A> = computed(|| all.iter().filter(|a| a.n > n).cloned().collect());\nwatch(n, |new, old| {\n  log(new, old, n);\n});\non_mounted(|| n = 5);");
        assert!(s.contains("#[ruvi(max = 9)] pub some: Vec<A>,"), "{s}");
        assert!(
            s.contains(
                "fn ruvi_compute_some(&self) -> Vec<A> { self.all.iter().filter(|a| a.n > self.n)"
            ),
            "{s}"
        );
        assert!(
            s.contains(
                "fn ruvi_watch_0(&mut self, new: i32, old: i32) { { log(new, old, self.n); }; }"
            ),
            "{s}"
        );
        assert!(s.contains("pub fn init(&mut self) { self.n = 5; }"), "{s}");
        assert!(s.contains("pub fn ruvi_refresh(&mut self)"), "{s}");
    }

    #[test]
    fn messages_say_what_to_write() {
        let (line, m) = message("let a = ref(0);\nlet v = ref(vec![]);");
        assert_eq!((line, m.contains("say what 'v' holds")), (2, true), "{m}");
        assert!(message("let a = 5;").1.contains("ref(0)"));
        assert!(message("let a = ref();").1.contains("needs a value"));
        assert!(message("let a = ref(0);\na += 1;")
            .1
            .contains("code goes in a fn"));
        assert!(message("let a = ref(0);\nlet a = ref(1);")
            .1
            .contains("twice"));
        assert!(message("let a = ref(0);\nwatch(b, |n| ());")
            .1
            .contains("neither"));
    }
}
