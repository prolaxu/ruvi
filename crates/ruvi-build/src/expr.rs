//! Binding expressions: what goes between `{` and `}` in a `.rui` file.
//!
//! ```text
//! cond ? a : b            ternary
//! match x { 'a' | 'b': v, 1: w, _: z }
//! a or b, a and b, not a  (also ||, &&, !)
//! == != > >= < <=
//! + - * / %               numbers; + also joins text: 'CPU ' + n
//! bytes(n) fixed(n, 1) …  functions, see `Func`
//! 12, 0.5, 'text', true, #22c55e, $token
//! name, store.name, item.field, list.len, getter
//! ```
//!
//! Strings compile to `Cow<str>`: fields are borrowed, and only formatted
//! values allocate.
//!
//! Expressions are parsed and type-checked at build time and compiled to
//! plain Rust; nothing is interpreted at run time.

use crate::model::{Member, VarType};
use crate::theme::Palette;

/// What a name in an expression refers to, resolved by the parser.
#[derive(Clone, Debug, PartialEq)]
pub enum Sym {
    /// Index into `Ui::vars`.
    Var(usize),
    /// Number of items in `Ui::lists[i]` (shown items, at most its max).
    ListLen(usize),
    /// `Ui::lists[i]` itself, for `count`, `find` and `join`.
    List(usize),
    /// Index into `Ui::getters`.
    Getter(usize),
    /// A field (or, `call`, a `&self` method) of an item of list `list`:
    /// the current row's, or in a nested list the outer row's.
    Item {
        list: usize,
        field: String,
        ty: VarType,
        access: Access,
        call: bool,
    },
    /// The item of list `l` itself, for `cell`.
    Row(usize),
    /// The index of the row of list `l`, from `v-for="(item, i) in list"`.
    Index(usize),
    /// `focused` inside an `input` box: whether input `k` has the keyboard.
    Focused(usize),
    /// In `@drag`: where the pointer is across the box, 0 to 1 (`$event.x`
    /// is 0, `$event.y` is 1).
    Event(&'static str),
    /// The width (0) or height (1) of what a freely placed element is in:
    /// `left="50%"`.
    Space(u8),
    /// `$event` in the handler of an event with a value: the local `ev<n>`,
    /// made by `Step::Let`.
    Payload(usize, VarType),
    /// `$event.name`: a field (or, `call`, a `&self` method) of a list item
    /// that an event carries.
    PayloadField {
        n: usize,
        field: String,
        access: Access,
        call: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Or,
    And,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    /// `+` with a string on either side: joins text, writing numbers as is.
    Concat,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Num(f32),
    Str(String),
    Bool(bool),
    Color([f32; 4]),
    Ref(Sym),
    Not(Box<Expr>),
    Neg(Box<Expr>),
    Bin(BinOp, Box<Expr>, Box<Expr>),
    If(Box<Expr>, Box<Expr>, Box<Expr>),
    Call(Func, Vec<Expr>),
    /// Scrutinee, arms (patterns, value), and the `_` value.
    Match(Box<Expr>, Vec<(Vec<Expr>, Expr)>, Box<Expr>),
}

/// The functions expressions can call; all compile to plain Rust.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Func {
    /// `bytes(n)`: `1536` -> `1.5 KB`.
    Bytes,
    /// `thousands(n)`: `1234567` -> `1,234,567`.
    Thousands,
    /// `duration(secs)`: `3h 2m`.
    Duration,
    /// `fixed(n, 1)`: `12.3`. The decimals must be a literal.
    Fixed(usize),
    /// `percent(part, whole)`: a number 0-100 (0 when `whole` is 0).
    Percent,
    Round,
    Floor,
    Ceil,
    Abs,
    Min,
    Max,
    /// `clamp(x, low, high)`.
    Clamp,
    /// `snap(x, step, from)`: the nearest of `from`, `from + step`, ...
    Snap,
    /// `alpha(color, a)`: the color with opacity `a` (0-1).
    Alpha,
    /// `mix(a, b, t)`: from color `a` (t=0) to `b` (t=1).
    Mix,
    /// `mask(text)`: a dot per character, for passwords.
    Mask,
    /// `masked(text, '##/##')`: as a box with that mask shows it. In such a
    /// box it has the fill character and the two switches too.
    Masked,
    /// `len(text)`: the number of characters.
    Len,
    Upper,
    Lower,
    Capitalize,
    /// `trim(text)`: without the spaces around it.
    Trim,
    /// `replace(text, '/', ' to ')`: every one of them.
    Replace,
    /// `clock12('14:30')`: `2:30 PM`.
    Clock12,
    /// `format_date('2026-03-09', 'D MMM')`: `9 Mar`.
    FormatDate,
    /// `line(text, n)`: the line with that place, from 0; none is ''.
    Line,
    /// `lines(text)`: how many there are that aren't empty.
    Lines,
    /// `file_name(path)`: without the folders; of each line, with commas.
    FileName,
    /// `sum(list, 'price')`: of a number field.
    Sum,
    /// `cell(row, 'name')`, with the arms of a `match` as the last.
    Cell,
    /// `initials(name)`: `Ada Lovelace` -> `AL`.
    Initials,
    /// `letter(text, n)`: the letter with that place, from 0; none is ''.
    Letter,
    /// `part('Mo|Tu|We', n)`: the part with that place, from 0; none is ''.
    Part,
    /// `on_route('/orders')`: whether that page is open, or one below it. The
    /// path of the open one is the first argument.
    OnRoute,
    /// `on_path(path, '/orders/:id')`: whether the path is such a one.
    OnPath,
    /// `path_part('/orders/7', n)`: the part with that place, from 0.
    PathPart,
    Hex,
    /// `word('ok')`: what the kit says by itself, in the app's language, with
    /// the values after it where it has a `{}`.
    Word(&'static str),
    /// `count(list, 'done')`: for how many items a bool field is true. The
    /// arguments are the list and, as text, the code that reads the field.
    Count,
    /// `find(list, 'id', value, 'name')`: the last field of the first item
    /// whose first field is that value; empty without one.
    Find,
    /// `join(list, 'done', 'name')`: the last field of each item for which the
    /// first is true, with commas.
    Join,
    /// `is_dark()`: whether the app is in its dark mode.
    IsDark,
    /// `'1 ' + color` where the color follows state: a border, and only that.
    /// Its width as text, and its color.
    Border,
}

/// Names, argument types and result type of the functions.
const FUNCS: &[(&str, &[VarType], VarType)] = {
    use VarType::*;
    &[
        ("bytes", &[F32], String),
        ("thousands", &[F32], String),
        ("duration", &[F32], String),
        ("fixed", &[F32, F32], String),
        ("percent", &[F32, F32], F32),
        ("round", &[F32], F32),
        ("floor", &[F32], F32),
        ("ceil", &[F32], F32),
        ("abs", &[F32], F32),
        ("min", &[F32, F32], F32),
        ("max", &[F32, F32], F32),
        ("clamp", &[F32, F32, F32], F32),
        ("snap", &[F32, F32, F32], F32),
        ("alpha", &[Color, F32], Color),
        ("mix", &[Color, Color, F32], Color),
        ("mask", &[String], String),
        ("masked", &[String, String], String),
        ("len", &[String], F32),
        ("upper", &[String], String),
        ("capitalize", &[String], String),
        ("lower", &[String], String),
        ("trim", &[String], String),
        ("initials", &[String], String),
        ("replace", &[String, String, String], String),
        ("clock12", &[String], String),
        ("format_date", &[String, String], String),
        ("letter", &[String, F32], String),
        ("line", &[String, F32], String),
        ("lines", &[String], F32),
        ("file_name", &[String], String),
        ("hex", &[Color], String),
        ("is_dark", &[], Bool),
        ("on_route", &[String], Bool),
        ("on_path", &[String, String], Bool),
        ("path_part", &[String, F32], String),
        ("part", &[String, F32], String),
        ("word", &[String], String),
        ("count", &[], F32),
        ("find", &[], String),
        ("join", &[], String),
        ("each", &[], String),
        ("sum", &[], F32),
        ("cell", &[], String),
    ]
};

/// The arms of a `match` on the name of a field: what the item `o` has there,
/// with `after` behind it.
pub fn cells(members: &[Member], after: &str) -> String {
    let shown = members.iter().filter(|m| m.ty != VarType::Color);
    shown
        .map(|m| match m.call {
            true => format!("{0:?} => ::ruvi::__cell(o.{0}()){after}, ", m.name),
            false => format!("{0:?} => ::ruvi::__cell(&o.{0}){after}, ", m.name),
        })
        .collect()
}

/// The function names, for messages and editors.
pub fn func_names() -> impl Iterator<Item = &'static str> {
    FUNCS.iter().map(|f| f.0)
}

/// How a Rust value becomes an expression value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// Used as is: `f32`, `bool`, colors.
    Plain,
    /// Another number type, read `as f32`.
    Num,
    /// `String`, `&str` or `Cow<str>`, read as `Cow<str>`.
    Text,
}

/// Begins a color for each mode, the light one first, as in CSS.
pub const LIGHT_DARK: &str = "light-dark(";

/// Resolves names while parsing: `$token` to a color and paths to symbols.
pub trait Resolve {
    fn token(&self, name: &str) -> Result<[f32; 4], String>;
    fn path(&self, path: &str) -> Result<(Sym, VarType), String>;
    /// The list that `path` names, and what its items have.
    fn list(&self, path: &str) -> Result<(Sym, Vec<Member>), String>;
    /// The item that `name` is in a `v-for`, and what it has.
    fn row(&self, name: &str) -> Result<(Sym, Vec<Member>), String>;
    /// Whether `path` is of an item, which doesn't have that.
    fn lacks(&self, path: &str) -> bool;
    /// Where the colors go that are made of tokens.
    fn palette(&self) -> &Palette;
}

/// Stand-ins for `<` and `&` written raw inside `{...}`; see `parse::escape_exprs`.
pub const LT: char = '\u{E000}';
pub const AMP: char = '\u{E001}';
/// Before the name of a prop that a component sets, when that isn't simply
/// setting what `v-model` bound; see `parse::component::subst_words`.
pub const PROP: char = '\u{E002}';
/// Before the name of a `v-for` item or index that is given to a component,
/// where the same name can mean another; see `parse::list::row_mark`.
pub const ROW: char = '\u{E003}';

/// Parses and type-checks `src` (without the braces).
pub fn parse(src: &str, r: &dyn Resolve) -> Result<(Expr, VarType), String> {
    let src = &src.replace(LT, "<").replace(AMP, "&");
    let mut p = Parser {
        s: src.as_bytes(),
        src,
        i: 0,
        r,
        depth: 0,
        parts: 0,
    };
    let e = p.ternary()?;
    p.ws();
    if p.i < p.s.len() {
        return Err(format!(
            "unexpected '{}' in '{{{src}}}'",
            src[p.i..].chars().next().unwrap_or(' ')
        ));
    }
    Ok((e.0.simplify(), e.1))
}

struct Parser<'a> {
    s: &'a [u8],
    src: &'a str,
    i: usize,
    r: &'a dyn Resolve,
    /// How deep in brackets, branches and signs this is.
    depth: usize,
    /// Values so far.
    parts: usize,
}

/// More than these is a mistake, and would use up the stack.
const MAX_DEPTH: usize = 64;
const MAX_PARTS: usize = 1000;

type Typed = (Expr, VarType);

impl Parser<'_> {
    fn ws(&mut self) {
        while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }

    /// Consumes `tok` if it comes next. Words must not run on into an identifier.
    fn eat(&mut self, tok: &str) -> bool {
        self.ws();
        let t = tok.as_bytes();
        if !self.s[self.i..].starts_with(t) {
            return false;
        }
        let word = t[0].is_ascii_alphabetic();
        if word
            && self
                .s
                .get(self.i + t.len())
                .is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_')
        {
            return false;
        }
        self.i += t.len();
        true
    }

    fn err<T>(&self, msg: impl Into<String>) -> Result<T, String> {
        Err(format!("{} in '{{{}}}'", msg.into(), self.src))
    }

    /// One level down, for what can hold itself.
    fn deeper(&mut self, next: fn(&mut Self) -> Result<Typed, String>) -> Result<Typed, String> {
        if self.depth >= MAX_DEPTH {
            return Err(format!(
                "this goes more than {MAX_DEPTH} levels deep; work it out in a getter"
            ));
        }
        self.depth += 1;
        let r = next(self);
        self.depth -= 1;
        r
    }

    fn ternary(&mut self) -> Result<Typed, String> {
        self.deeper(Self::ternary_in)
    }

    fn ternary_in(&mut self) -> Result<Typed, String> {
        let c = self.or()?;
        if !self.eat("?") {
            return Ok(c);
        }
        if c.1 != VarType::Bool {
            return self.err(format!(
                "the condition before '?' is a {}, not a bool",
                c.1.name()
            ));
        }
        let a = self.ternary()?;
        if !self.eat(":") {
            return self.err("expected ':' after the '?' branch");
        }
        let b = self.ternary()?;
        if a.1 != b.1 {
            return self.err(format!(
                "the two branches are a {} and a {}; they must have the same type",
                a.1.name(),
                b.1.name()
            ));
        }
        Ok((Expr::If(Box::new(c.0), Box::new(a.0), Box::new(b.0)), a.1))
    }

    fn logic(
        &mut self,
        words: [&str; 2],
        op: BinOp,
        next: fn(&mut Self) -> Result<Typed, String>,
    ) -> Result<Typed, String> {
        let mut l = next(self)?;
        while self.eat(words[0]) || self.eat(words[1]) {
            let r = next(self)?;
            if l.1 != VarType::Bool || r.1 != VarType::Bool {
                return self.err(format!("'{}' needs bools on both sides", words[0]));
            }
            l = (Expr::Bin(op, Box::new(l.0), Box::new(r.0)), VarType::Bool);
        }
        Ok(l)
    }

    fn or(&mut self) -> Result<Typed, String> {
        self.logic(["or", "||"], BinOp::Or, Self::and)
    }

    fn and(&mut self) -> Result<Typed, String> {
        self.logic(["and", "&&"], BinOp::And, Self::cmp)
    }

    fn cmp(&mut self) -> Result<Typed, String> {
        let mut l = self.add()?;
        let ops = [
            ("==", BinOp::Eq),
            ("!=", BinOp::Ne),
            ("<=", BinOp::Le),
            (">=", BinOp::Ge),
            ("<", BinOp::Lt),
            (">", BinOp::Gt),
        ];
        let Some(&(sym, op)) = ops.iter().find(|(t, _)| self.eat(t)) else {
            return Ok(l);
        };
        let mut r = self.add()?;
        // A fixed number against text (a component's label="98" next to
        // label != ''): compare it as the text it was written as.
        let as_text = |t: &Typed| match t.0.fold() {
            Some(Expr::Num(n)) if t.1 == VarType::F32 => {
                Some((Expr::Str(format!("{n}")), VarType::String))
            }
            _ => None,
        };
        if l.1 == VarType::F32 && r.1 == VarType::String {
            if let Some(t) = as_text(&l) {
                l = t;
            }
        } else if l.1 == VarType::String && r.1 == VarType::F32 {
            if let Some(t) = as_text(&r) {
                r = t;
            }
        }
        if l.1 != r.1 {
            return self.err(format!(
                "cannot compare a {} with a {}",
                l.1.name(),
                r.1.name()
            ));
        }
        let ordered = matches!(op, BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge);
        if (ordered && l.1 != VarType::F32) || l.1 == VarType::Color {
            return self.err(format!("'{sym}' does not work on a {}", l.1.name()));
        }
        Ok((Expr::Bin(op, Box::new(l.0), Box::new(r.0)), VarType::Bool))
    }

    fn arith(
        &mut self,
        ops: &[(&str, BinOp)],
        next: fn(&mut Self) -> Result<Typed, String>,
    ) -> Result<Typed, String> {
        let mut l = next(self)?;
        loop {
            let Some(&(sym, op)) = ops.iter().find(|(t, _)| self.eat(t)) else {
                return Ok(l);
            };
            let r = next(self)?;
            // A color joins text only when fixed (`'1 ' + color` for a border, in a component).
            let text = |t: &Typed| {
                matches!(t.1, VarType::String | VarType::F32)
                    || (t.1 == VarType::Color && matches!(t.0.fold(), Some(Expr::Color(_))))
            };
            if op == BinOp::Add
                && (l.1 == VarType::String || r.1 == VarType::String)
                && text(&l)
                && text(&r)
            {
                l = (
                    Expr::Bin(BinOp::Concat, Box::new(l.0), Box::new(r.0)),
                    VarType::String,
                );
                continue;
            }
            if op == BinOp::Add && l.1 == VarType::String && r.1 == VarType::Color {
                l = (Expr::Call(Func::Border, vec![l.0, r.0]), VarType::String);
                continue;
            }
            if l.1 != VarType::F32 || r.1 != VarType::F32 {
                return self.err(format!(
                    "'{sym}' needs numbers on both sides (or text, for +)"
                ));
            }
            l = (Expr::Bin(op, Box::new(l.0), Box::new(r.0)), VarType::F32);
        }
    }

    fn add(&mut self) -> Result<Typed, String> {
        self.arith(&[("+", BinOp::Add), ("-", BinOp::Sub)], Self::mul)
    }

    fn mul(&mut self) -> Result<Typed, String> {
        self.arith(
            &[("*", BinOp::Mul), ("/", BinOp::Div), ("%", BinOp::Rem)],
            Self::unary,
        )
    }

    fn unary(&mut self) -> Result<Typed, String> {
        self.deeper(Self::unary_in)
    }

    fn unary_in(&mut self) -> Result<Typed, String> {
        if self.eat("not") || (self.peek_not_ne() && self.eat("!")) {
            let e = self.unary()?;
            if e.1 != VarType::Bool {
                return self.err("'not' needs a bool");
            }
            return Ok((Expr::Not(Box::new(e.0)), VarType::Bool));
        }
        if self.eat("-") {
            let e = self.unary()?;
            if e.1 != VarType::F32 {
                return self.err("'-' needs a number");
            }
            return Ok(match e.0 {
                Expr::Num(n) => (Expr::Num(-n), VarType::F32),
                e => (Expr::Neg(Box::new(e)), VarType::F32),
            });
        }
        self.primary()
    }

    fn peek_not_ne(&mut self) -> bool {
        self.ws();
        self.s.get(self.i) == Some(&b'!') && self.s.get(self.i + 1) != Some(&b'=')
    }

    fn primary(&mut self) -> Result<Typed, String> {
        self.parts += 1;
        if self.parts > MAX_PARTS {
            return Err(format!(
                "this has more than {MAX_PARTS} values; work it out in a getter"
            ));
        }
        self.ws();
        let Some(&c) = self.s.get(self.i) else {
            return self.err("expected a value");
        };
        let start = self.i;
        let take = |p: &mut Self, f: fn(u8) -> bool| {
            while p.i < p.s.len() && f(p.s[p.i]) {
                p.i += 1;
            }
            &p.src[start..p.i]
        };
        match c {
            b'(' => {
                self.i += 1;
                let e = self.ternary()?;
                if !self.eat(")") {
                    return self.err("missing ')'");
                }
                Ok(e)
            }
            b'\'' => {
                self.i += 1;
                let mut s = String::new();
                let mut from = self.i;
                loop {
                    match self.s.get(self.i) {
                        None => return self.err("unclosed string"),
                        Some(b'\'') => break,
                        // `\'` is a quote, `\\` a backslash.
                        Some(b'\\') if matches!(self.s.get(self.i + 1), Some(b'\'' | b'\\')) => {
                            s.push_str(&self.src[from..self.i]);
                            from = self.i + 1;
                            self.i += 2;
                        }
                        Some(_) => self.i += 1,
                    }
                }
                s.push_str(&self.src[from..self.i]);
                self.i += 1;
                Ok((Expr::Str(s), VarType::String))
            }
            b'0'..=b'9' | b'.' => {
                let t = take(self, |c| c.is_ascii_digit() || c == b'.');
                match t.parse::<f32>() {
                    Ok(n) => Ok((Expr::Num(n), VarType::F32)),
                    Err(_) => self.err(format!("bad number '{t}'")),
                }
            }
            b'#' => {
                let t = take(self, |c| c == b'#' || c == b'~' || c.is_ascii_hexdigit());
                match crate::parse::parse_hex(t) {
                    Some(c) => Ok((Expr::Color(c), VarType::Color)),
                    None => self.err(format!("bad color '{t}'")),
                }
            }
            b'$' => {
                self.i += 1;
                let t = take(self, |c| {
                    c.is_ascii_alphanumeric() || c == b'-' || c == b'_'
                });
                let name = &t[1..];
                if name == "event" {
                    // `$event.x` / `$event.y` in a @drag handler.
                    // `take` gives the whole token from its start: `$event.x`.
                    let whole = take(self, |c| {
                        c == b'.' || c == b'_' || c.is_ascii_alphanumeric()
                    });
                    return match self.r.path(whole) {
                        Ok((s, ty)) => Ok((Expr::Ref(s), ty)),
                        Err(e) => self.err(e),
                    };
                }
                // `$accent/20`: a fifth of it. A color can't be divided.
                let digit = |p: &Self, i: usize| p.s.get(i).is_some_and(u8::is_ascii_digit);
                let part = self.s.get(self.i) == Some(&b'/') && digit(self, self.i + 1);
                if part {
                    self.i += 1;
                    while digit(self, self.i) || self.s.get(self.i) == Some(&b'.') {
                        self.i += 1;
                    }
                }
                let name = &self.src[start + 1..self.i];
                match self.r.token(name) {
                    Ok(c) => Ok((Expr::Color(c), VarType::Color)),
                    Err(e) => self.err(e),
                }
            }
            _ if self.src[start..].starts_with(LIGHT_DARK) => {
                self.i += LIGHT_DARK.len();
                let light = self.ternary()?;
                let comma = self.eat(",");
                let dark = match comma {
                    true => self.ternary()?,
                    false => return self.err("light-dark() takes two colors"),
                };
                if !self.eat(")") {
                    return self.err("light-dark() takes two colors");
                }
                if (light.1, dark.1) != (VarType::Color, VarType::Color) {
                    return self
                        .err("light-dark() takes two colors, for the light and the dark mode");
                }
                let (light, dark) = (light.0.simplify(), dark.0.simplify());
                let e = match (&light, &dark) {
                    (Expr::Color(l), Expr::Color(d)) => Expr::Color(self.r.palette().pair(*l, *d)),
                    _ => {
                        let is_dark = Expr::Call(Func::IsDark, Vec::new());
                        Expr::If(Box::new(is_dark), Box::new(dark), Box::new(light))
                    }
                };
                Ok((e, VarType::Color))
            }
            c if c.is_ascii_alphabetic() || c == b'_' => {
                let t = take(self, |c| {
                    c.is_ascii_alphanumeric() || c == b'_' || c == b'.'
                });
                if t == "match" {
                    return self.matches();
                }
                if self.s.get(self.i) == Some(&b'(') {
                    return self.call(t);
                }
                match t {
                    "true" => Ok((Expr::Bool(true), VarType::Bool)),
                    "false" => Ok((Expr::Bool(false), VarType::Bool)),
                    "transparent" => Ok((Expr::Color([0.0; 4]), VarType::Color)),
                    path => self.field(path),
                }
            }
            _ if self.src[start..].starts_with(ROW) => {
                self.i += ROW.len_utf8();
                let t = take(self, |c| {
                    c.is_ascii_alphanumeric() || c == b'_' || c == b'.'
                });
                self.field(t)
            }
            b'@' => self.err(
                "'@' is for events (@click=\"...\"); inside a component use a prop by its name",
            ),
            _ => {
                let c = self.src[start..].chars().next().unwrap_or(' ');
                self.err(format!("unexpected '{c}'"))
            }
        }
    }

    /// `path`, or what `[name]` and `??` after it say: `item[option_label]` is
    /// the field that a prop names, and none if the name is empty.
    /// `item.icon ?? ''` is `''` if the items have no such field, which is
    /// known when the app is built.
    fn field(&mut self, path: &str) -> Result<Typed, String> {
        let mut named = None;
        if self.s.get(self.i) == Some(&b'[') {
            self.i += 1;
            let (name, _) = self.ternary()?;
            let Expr::Str(name) = name.simplify() else {
                return self.err(format!(
                    "{path}[...] takes the name of a field, as text that doesn't follow state"
                ));
            };
            if !self.eat("]") {
                return self.err("missing ']'");
            }
            named = Some(name);
        }
        let other = self.eat("??");
        let (path, lacks) = match named {
            Some(name) if name.is_empty() => {
                if !other {
                    return self.err(format!("{path}[''] is no field"));
                }
                return self.primary();
            }
            // One that is named has to be there.
            Some(name) => (format!("{path}.{name}"), false),
            None => (path.to_string(), other && self.r.lacks(path)),
        };
        if lacks {
            return self.primary();
        }
        let (sym, ty) = self.r.path(&path)?;
        if other {
            self.unused(&format!("'{path}'"), ty)?;
        }
        Ok((Expr::Ref(sym), ty))
    }

    /// What is after a `??` that isn't needed. It may name a field that these
    /// items don't have.
    fn unused(&mut self, what: &str, ty: VarType) -> Result<(), String> {
        let from = self.i;
        match self.primary() {
            Ok((_, or)) if or != ty => self.err(format!(
                "{what} is a {}, and what is after ?? a {}",
                ty.name(),
                or.name()
            )),
            Ok(_) => Ok(()),
            Err(_) => {
                self.i = from;
                self.skip_value();
                Ok(())
            }
        }
    }

    /// To after the value that comes next, and the `??` after it.
    fn skip_value(&mut self) {
        self.ws();
        let mut text = false;
        while let Some(c) = self.s.get(self.i) {
            match c {
                b'\'' => text = !text,
                _ if text => {}
                b'(' | b'[' => {
                    self.i += 1;
                    self.skip_args();
                    continue;
                }
                b'_' | b'.' | b'$' | b'#' | b'-' => {}
                c if c.is_ascii_alphanumeric() || !c.is_ascii() => {}
                _ => break,
            }
            self.i += 1;
        }
        if self.eat("??") {
            self.skip_value();
        }
    }

    /// To after the bracket that ends the arguments this is in.
    fn skip_args(&mut self) {
        let (mut depth, mut text) = (1, false);
        while let Some(c) = self.s.get(self.i).filter(|_| depth > 0) {
            match c {
                b'\\' if text => self.i += 1,
                b'\'' => text = !text,
                b'(' | b'[' if !text => depth += 1,
                b')' | b']' if !text => depth -= 1,
                _ => {}
            }
            self.i += 1;
        }
    }

    /// `count(list, 'done')`, `find(list, 'id', value, 'name')` and
    /// `join(list, 'done', 'name')`, after the '('.
    fn about_list(&mut self, name: &str) -> Result<Typed, String> {
        self.ws();
        if self.src[self.i..].starts_with(ROW) {
            self.i += ROW.len_utf8();
        }
        let from = self.i;
        while self
            .s
            .get(self.i)
            .is_some_and(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.'))
        {
            self.i += 1;
        }
        let path = &self.src[from..self.i];
        let (list, members) = self.r.list(path)?;
        let mut args = Vec::new();
        while self.eat(",") {
            args.push(self.ternary()?);
        }
        if !self.eat(")") {
            return self.err(format!("expected ',' or ')' in {name}(...)"));
        }
        // The code that reads a field that holds one of `takes`.
        let read = |arg: &Typed, takes: &[VarType]| {
            let Expr::Str(field) = arg.0.clone().simplify() else {
                return self.err(format!("{name}() takes the names of fields as text"));
            };
            let have = |m: &&Member| takes.contains(&m.ty);
            let Some(m) = members.iter().filter(have).find(|m| m.name == field) else {
                let names: Vec<&str> = members.iter().filter(have).map(|m| &*m.name).collect();
                let kind = match takes {
                    [t] => t.name().to_string(),
                    _ => "text or number".into(),
                };
                return self.err(format!(
                    "{name}(): the items of '{path}' have no {kind} field '{field}'; they have: {}",
                    names.join(", ")
                ));
            };
            let call = if m.call { "()" } else { "" };
            Ok(Expr::Str(match (m.ty, m.access) {
                (VarType::F32, _) => format!("(o.{field}{call} as f32).to_string()"),
                (VarType::String, _) => format!("o.{field}{call}.to_string()"),
                _ => format!("o.{field}{call}"),
            }))
        };
        const SHOWN: &[VarType] = &[VarType::String, VarType::F32];
        const ON: &[VarType] = &[VarType::Bool];
        let list = Expr::Ref(list);
        Ok(match (name, args.as_slice()) {
            ("count", [on]) => (
                Expr::Call(Func::Count, vec![list, read(on, ON)?]),
                VarType::F32,
            ),
            ("find", [key, (value, VarType::String | VarType::F32), shown]) => {
                let (key, shown) = (read(key, SHOWN)?, read(shown, SHOWN)?);
                (
                    Expr::Call(Func::Find, vec![list, key, value.clone(), shown]),
                    VarType::String,
                )
            }
            ("sum", [of]) => (
                Expr::Call(Func::Sum, vec![list, read(of, &[VarType::F32])?]),
                VarType::F32,
            ),
            ("join", [shown]) => (
                Expr::Call(
                    Func::Join,
                    vec![list, Expr::Str("true".into()), read(shown, SHOWN)?],
                ),
                VarType::String,
            ),
            ("each", [shown]) => {
                let read = read(shown, SHOWN)?;
                let ends = Expr::Str("\\n".into());
                (
                    Expr::Call(Func::Join, vec![list, Expr::Str("true".into()), read, ends]),
                    VarType::String,
                )
            }
            ("join", [on, shown]) => (
                Expr::Call(Func::Join, vec![list, read(on, ON)?, read(shown, SHOWN)?]),
                VarType::String,
            ),
            _ => {
                return self.err(match name {
                    "count" => "write count(page.todos, 'done')",
                    "each" => "write each(page.people, 'name'): a line for each",
                    "find" => "write find(page.people, 'id', page.picked, 'name')",
                    "sum" => "write sum(cart.items, 'price')",
                    _ => "write join(page.people, 'name'), or join(page.people, 'invited', 'name')",
                })
            }
        })
    }

    /// `cell(row, 'name')`, after the '(': the text of the field that is only
    /// known when the app runs, or nothing if the row has no such field.
    fn cell(&mut self) -> Result<Typed, String> {
        self.ws();
        // As it is put in for a slot's value.
        let around = self.eat("(");
        let from = self.i;
        if self.src[self.i..].starts_with(ROW) {
            self.i += ROW.len_utf8();
        }
        while let Some(b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'_') = self.s.get(self.i) {
            self.i += 1;
        }
        let (row, members) = self.r.row(&self.src[from..self.i])?;
        if around && !self.eat(")") {
            return self.err("expected ')' in cell(...)");
        }
        let name = match self.eat(",") {
            true => Some(self.ternary()?),
            false => None,
        };
        match name {
            Some((name, VarType::String)) if self.eat(")") => Ok((
                Expr::Call(
                    Func::Cell,
                    vec![
                        Expr::Ref(row),
                        name,
                        Expr::Str(cells(&members, ".to_string()")),
                    ],
                ),
                VarType::String,
            )),
            _ => self.err("write cell(row, 'name'): the item of a v-for and the name of its field"),
        }
    }

    /// `name(args)`, with the '(' next.
    fn call(&mut self, name: &str) -> Result<Typed, String> {
        let Some(&(_, params, ret)) = FUNCS.iter().find(|f| f.0 == name) else {
            let names: Vec<&str> = func_names().collect();
            return self.err(format!(
                "unknown function '{name}'; expected one of {}",
                names.join(", ")
            ));
        };
        self.i += 1;
        if matches!(name, "count" | "find" | "join" | "each" | "sum") {
            let from = self.i;
            let found = self.about_list(name);
            if found.is_err() {
                self.i = from;
                self.skip_args();
            }
            // As after a field: known when the app is built.
            return match (found, self.eat("??")) {
                (Err(_), true) => self.primary(),
                (Ok(e), true) => self.unused(&format!("{name}()"), e.1).map(|_| e),
                (found, false) => found,
            };
        }
        if name == "cell" {
            return self.cell();
        }
        let mut args = Vec::new();
        if !self.eat(")") {
            loop {
                args.push(self.ternary()?);
                if self.eat(")") {
                    break;
                }
                if !self.eat(",") {
                    return self.err(format!("expected ',' or ')' in {name}(...)"));
                }
            }
        }
        if name == "word" {
            return self.word(args);
        }
        if args.len() != params.len() {
            return self.err(format!(
                "{name}() takes {} argument(s), not {}",
                params.len(),
                args.len()
            ));
        }
        for (k, ((_, have), want)) in args.iter().zip(params.iter()).enumerate() {
            if have != want {
                return self.err(format!(
                    "argument {} of {name}() is a {}, not a {}",
                    k + 1,
                    have.name(),
                    want.name()
                ));
            }
        }
        let mut args: Vec<Expr> = args.into_iter().map(|a| a.0).collect();
        let func = match name {
            "bytes" => Func::Bytes,
            "thousands" => Func::Thousands,
            "duration" => Func::Duration,
            "fixed" => match args.pop() {
                Some(Expr::Num(n)) if (0.0..=9.0).contains(&n) && n.fract() == 0.0 => {
                    Func::Fixed(n as usize)
                }
                _ => {
                    return self.err(
                        "the decimals of fixed(n, decimals) must be a whole number from 0 to 9",
                    )
                }
            },
            "percent" => Func::Percent,
            "round" => Func::Round,
            "floor" => Func::Floor,
            "ceil" => Func::Ceil,
            "abs" => Func::Abs,
            "min" => Func::Min,
            "max" => Func::Max,
            "clamp" => Func::Clamp,
            "snap" => Func::Snap,
            "alpha" => Func::Alpha,
            "mask" => Func::Mask,
            "masked" => Func::Masked,
            "len" => Func::Len,
            "upper" => Func::Upper,
            "lower" => Func::Lower,
            "capitalize" => Func::Capitalize,
            "initials" => Func::Initials,
            "replace" => Func::Replace,
            "clock12" => Func::Clock12,
            "format_date" => Func::FormatDate,
            "letter" => Func::Letter,
            "line" => Func::Line,
            "lines" => Func::Lines,
            "file_name" => Func::FileName,
            "hex" => Func::Hex,
            "is_dark" => Func::IsDark,
            "on_path" => Func::OnPath,
            "path_part" => Func::PathPart,
            // Never in an app without pages of its own.
            "on_route" => match self.r.path("route.path") {
                Ok((path, VarType::String)) => {
                    args.insert(0, Expr::Ref(path));
                    Func::OnRoute
                }
                _ => return Ok((Expr::Bool(false), ret)),
            },
            "part" => Func::Part,
            _ => Func::Mix,
        };
        if func == Func::Mix {
            let args: Vec<Expr> = args.iter().map(|a| a.clone().simplify()).collect();
            if let [Expr::Color(a), Expr::Color(b), Expr::Num(t)] = args[..] {
                if let Some(c) = self.r.palette().mixed(a, b, t) {
                    return Ok((Expr::Color(c), ret));
                }
            }
        }
        Ok((Expr::Call(func, args), ret))
    }

    /// `word('min_length', 3)`.
    fn word(&self, args: Vec<Typed>) -> Result<Typed, String> {
        let mut args = args.into_iter();
        let Some((Expr::Str(name), _)) = args.next().map(|(e, t)| (e.simplify(), t)) else {
            return self.err("word() takes the name of a word, like word('cancel')");
        };
        let Some(&(name, holes)) = crate::words::WORDS.iter().find(|w| w.0 == name) else {
            let hint = crate::utility::hint(&name, crate::words::WORDS.iter().map(|w| w.0));
            return self.err(format!("the kit has no word '{name}'{hint}"));
        };
        let mut values = Vec::new();
        for (e, t) in args {
            if !matches!(t, VarType::F32 | VarType::String) {
                return self.err(format!("a {} can't be in a word", t.name()));
            }
            values.push(e);
        }
        if values.len() != holes {
            return self.err(format!(
                "the word '{name}' takes {holes} values after its name, not {}",
                values.len()
            ));
        }
        Ok((Expr::Call(Func::Word(name), values), VarType::String))
    }

    /// `match x { a | b: v, ..., _: w }`, after the word `match`.
    fn matches(&mut self) -> Result<Typed, String> {
        let (scrut, ty) = self.or()?;
        if ty == VarType::Color {
            return self.err("match does not work on colors");
        }
        if !self.eat("{") {
            return self.err("expected '{' after match's value");
        }
        let mut arms = Vec::new();
        let mut out: Option<VarType> = None;
        let mut check = |p: &Self, t: VarType| match out {
            Some(o) if o != t => p.err(format!(
                "match arms give a {} and a {}; they must have the same type",
                o.name(),
                t.name()
            )),
            _ => {
                out = Some(t);
                Ok(())
            }
        };
        loop {
            self.ws();
            if self.s.get(self.i) == Some(&b'_')
                && !self
                    .s
                    .get(self.i + 1)
                    .is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_')
            {
                self.i += 1;
                if !self.eat(":") {
                    return self.err("expected ':' after '_'");
                }
                let (v, t) = self.ternary()?;
                check(self, t)?;
                self.eat(",");
                if !self.eat("}") {
                    return self.err("the '_' arm must be the last one in a match");
                }
                return Ok((
                    Expr::Match(Box::new(scrut), arms, Box::new(v)),
                    out.expect("set"),
                ));
            }
            if self.eat("}") {
                return self.err("a match needs a last '_: value' arm for anything else");
            }
            let mut pats = Vec::new();
            loop {
                let (p, t) = self.unary()?;
                if t != ty {
                    return self.err(format!(
                        "a match on a {} cannot have a {} pattern",
                        ty.name(),
                        t.name()
                    ));
                }
                pats.push(p);
                if !self.eat("|") {
                    break;
                }
            }
            if !self.eat(":") {
                return self.err("expected ':' after a match pattern");
            }
            let (v, t) = self.ternary()?;
            check(self, t)?;
            arms.push((pats, v));
            if !self.eat(",") {
                self.ws();
                if self.s.get(self.i) == Some(&b'}') {
                    return self.err("a match needs a last '_: value' arm for anything else");
                }
                if self.s.get(self.i) != Some(&b'_') {
                    return self.err("expected ',' between match arms");
                }
            }
        }
    }
}

impl Expr {
    /// The value, when it does not depend on state: literals, and `?:`,
    /// `not`, `and`, `or`, `==`, `!=` and `+` of them.
    pub fn fold(&self) -> Option<Expr> {
        Some(match self {
            Expr::Num(_) | Expr::Str(_) | Expr::Bool(_) | Expr::Color(_) => self.clone(),
            Expr::Not(e) => match e.fold()? {
                Expr::Bool(b) => Expr::Bool(!b),
                _ => return None,
            },
            Expr::Neg(e) => match e.fold()? {
                Expr::Num(n) => Expr::Num(-n),
                _ => return None,
            },
            Expr::If(c, a, b) => match c.fold()? {
                Expr::Bool(true) => a.fold()?,
                Expr::Bool(false) => b.fold()?,
                _ => return None,
            },
            Expr::Bin(op, a, b) => {
                let (a, b) = (a.fold()?, b.fold()?);
                match (op, a, b) {
                    (BinOp::And, Expr::Bool(x), Expr::Bool(y)) => Expr::Bool(x && y),
                    (BinOp::Or, Expr::Bool(x), Expr::Bool(y)) => Expr::Bool(x || y),
                    (BinOp::Eq, x, y) => Expr::Bool(x == y),
                    (BinOp::Ne, x, y) => Expr::Bool(x != y),
                    (BinOp::Lt, Expr::Num(x), Expr::Num(y)) => Expr::Bool(x < y),
                    (BinOp::Le, Expr::Num(x), Expr::Num(y)) => Expr::Bool(x <= y),
                    (BinOp::Gt, Expr::Num(x), Expr::Num(y)) => Expr::Bool(x > y),
                    (BinOp::Ge, Expr::Num(x), Expr::Num(y)) => Expr::Bool(x >= y),
                    (BinOp::Add, Expr::Num(x), Expr::Num(y)) => Expr::Num(x + y),
                    (BinOp::Sub, Expr::Num(x), Expr::Num(y)) => Expr::Num(x - y),
                    (BinOp::Mul, Expr::Num(x), Expr::Num(y)) => Expr::Num(x * y),
                    (BinOp::Div, Expr::Num(x), Expr::Num(y)) if y != 0.0 => Expr::Num(x / y),
                    (BinOp::Concat, x, y) => Expr::Str(x.text()? + &y.text()?),
                    _ => return None,
                }
            }
            // Colors from constants, as `ruvi::color` computes them.
            Expr::Call(Func::Alpha, args) => match (args[0].fold()?, args[1].fold()?) {
                (Expr::Color(c), Expr::Num(a)) => Expr::Color([c[0], c[1], c[2], a]),
                _ => return None,
            },
            // Worked out, so that a `v-if` on it costs nothing.
            Expr::Call(Func::Letter, args) => match (args[0].fold()?, args[1].fold()?) {
                (Expr::Str(s), Expr::Num(n)) => Expr::Str(
                    s.chars()
                        .nth(n as usize)
                        .map(String::from)
                        .unwrap_or_default(),
                ),
                _ => return None,
            },
            Expr::Call(Func::Part, args) => match (args[0].fold()?, args[1].fold()?) {
                (Expr::Str(s), Expr::Num(n)) => {
                    Expr::Str(s.split('|').nth(n as usize).unwrap_or_default().into())
                }
                _ => return None,
            },
            Expr::Call(Func::Mix, args) => {
                match (args[0].fold()?, args[1].fold()?, args[2].fold()?) {
                    (Expr::Color(a), Expr::Color(b), Expr::Num(t)) => {
                        let t = t.clamp(0.0, 1.0);
                        Expr::Color(std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t))
                    }
                    _ => return None,
                }
            }
            _ => return None,
        })
    }

    /// The same value with everything known at build time worked out: what a
    /// component's fixed props decide costs nothing in the app.
    pub fn simplify(self) -> Expr {
        let each = |args: Vec<Expr>| args.into_iter().map(Expr::simplify).collect::<Vec<_>>();
        let e = match self {
            Expr::Not(e) => match e.simplify() {
                Expr::Not(inner) => *inner,
                e => Expr::Not(Box::new(e)),
            },
            Expr::Neg(e) => Expr::Neg(Box::new(e.simplify())),
            Expr::Bin(op, a, b) => match (op, a.simplify(), b.simplify()) {
                (BinOp::And, Expr::Bool(true), x) | (BinOp::And, x, Expr::Bool(true)) => x,
                (BinOp::Or, Expr::Bool(false), x) | (BinOp::Or, x, Expr::Bool(false)) => x,
                (BinOp::And, Expr::Bool(false), _) | (BinOp::And, _, Expr::Bool(false)) => {
                    Expr::Bool(false)
                }
                (BinOp::Or, Expr::Bool(true), _) | (BinOp::Or, _, Expr::Bool(true)) => {
                    Expr::Bool(true)
                }
                (_, a, b) => Expr::Bin(op, Box::new(a), Box::new(b)),
            },
            Expr::If(c, a, b) => match (c.simplify(), a.simplify(), b.simplify()) {
                (Expr::Bool(true), a, _) => a,
                (Expr::Bool(false), _, b) => b,
                (_, a, b) if a == b => a,
                (c, a, b) => Expr::If(Box::new(c), Box::new(a), Box::new(b)),
            },
            Expr::Call(f, args) => Expr::Call(f, each(args)),
            Expr::Match(m, arms, other) => Expr::Match(
                Box::new(m.simplify()),
                arms.into_iter()
                    .map(|(pats, v)| (each(pats), v.simplify()))
                    .collect(),
                Box::new(other.simplify()),
            ),
            e => e,
        };
        e.fold().unwrap_or(e)
    }

    /// The same with `to` wherever it reads `what`.
    pub fn swap(&self, what: &Expr, to: &Expr) -> Expr {
        let one = |e: &Expr| Box::new(e.swap(what, to));
        let all = |args: &[Expr]| args.iter().map(|e| e.swap(what, to)).collect::<Vec<_>>();
        match self {
            e if e == what => to.clone(),
            Expr::Not(e) => Expr::Not(one(e)),
            Expr::Neg(e) => Expr::Neg(one(e)),
            Expr::Bin(op, a, b) => Expr::Bin(*op, one(a), one(b)),
            Expr::If(c, a, b) => Expr::If(one(c), one(a), one(b)),
            Expr::Call(f, args) => Expr::Call(*f, all(args)),
            Expr::Match(m, arms, other) => {
                let arms = arms.iter().map(|(p, v)| (all(p), v.swap(what, to)));
                Expr::Match(one(m), arms.collect(), one(other))
            }
            e => e.clone(),
        }
    }

    /// Whether this is text picked from literals: `on ? 'a' : 'b'`.
    pub fn picks_literals(&self) -> bool {
        match self {
            Expr::Str(_) => true,
            Expr::If(_, a, b) => a.picks_literals() && b.picks_literals(),
            Expr::Match(_, arms, other) => {
                arms.iter().all(|(_, v)| v.picks_literals()) && other.picks_literals()
            }
            _ => false,
        }
    }

    /// Whether a [`Func::Border`] is anywhere in this.
    pub fn has_border(&self) -> bool {
        match self {
            Expr::Not(a) | Expr::Neg(a) => a.has_border(),
            Expr::Bin(_, a, b) => a.has_border() || b.has_border(),
            Expr::If(c, a, b) => c.has_border() || a.has_border() || b.has_border(),
            Expr::Call(f, args) => *f == Func::Border || args.iter().any(Expr::has_border),
            Expr::Match(m, arms, other) => {
                m.has_border() || other.has_border() || arms.iter().any(|(_, v)| v.has_border())
            }
            _ => false,
        }
    }

    /// Whether this reads anything that can change.
    pub fn is_const(&self) -> bool {
        let mut reads = false;
        self.each_sym(&mut |_| reads = true);
        !reads
    }

    /// A literal as attribute text: `fill`, `12`, `true`, `#rrggbbaa`.
    pub fn text(&self) -> Option<String> {
        Some(match self {
            Expr::Str(s) => s.clone(),
            Expr::Num(n) => format!("{n}"),
            Expr::Bool(b) => b.to_string(),
            Expr::Color(c) => crate::theme::text(*c),
            _ => return None,
        })
    }

    /// Puts `with(value)` where this text shows `value`: not where it is only
    /// compared or counted.
    pub fn show_as(&mut self, value: &Expr, with: &dyn Fn(Expr) -> Expr) {
        if self == value {
            *self = with(value.clone());
            return;
        }
        match self {
            Expr::If(_, a, b) => {
                a.show_as(value, with);
                b.show_as(value, with);
            }
            Expr::Bin(BinOp::Add, a, b) => {
                a.show_as(value, with);
                b.show_as(value, with);
            }
            Expr::Match(_, arms, rest) => {
                arms.iter_mut().for_each(|a| a.1.show_as(value, with));
                rest.show_as(value, with);
            }
            Expr::Call(Func::Mask | Func::Upper | Func::Lower, args) => {
                args.iter_mut().for_each(|a| a.show_as(value, with));
            }
            _ => {}
        }
    }

    /// Calls `f` for every symbol this expression reads.
    pub fn each_sym(&self, f: &mut dyn FnMut(&Sym)) {
        match self {
            Expr::Ref(s) => f(s),
            Expr::Not(e) | Expr::Neg(e) => e.each_sym(f),
            Expr::Bin(_, a, b) => {
                a.each_sym(f);
                b.each_sym(f);
            }
            Expr::If(c, a, b) => {
                c.each_sym(f);
                a.each_sym(f);
                b.each_sym(f);
            }
            Expr::Call(_, args) => args.iter().for_each(|a| a.each_sym(f)),
            Expr::Match(m, arms, other) => {
                m.each_sym(f);
                for (pats, v) in arms {
                    pats.iter().for_each(|p| p.each_sym(f));
                    v.each_sym(f);
                }
                other.each_sym(f);
            }
            Expr::Num(_) | Expr::Str(_) | Expr::Bool(_) | Expr::Color(_) => {}
        }
    }

    /// Rust source for this expression. `sym` gives the code for a symbol;
    /// strings must come out as `Cow<str>`.
    pub fn rust(&self, sym: &dyn Fn(&Sym) -> String) -> String {
        const OWNED: &str = "::std::borrow::Cow::<str>::Owned";
        match self {
            Expr::Num(n) => format!("{n:?}_f32"),
            Expr::Str(s) => format!("::std::borrow::Cow::<str>::Borrowed({s:?})"),
            Expr::Bool(b) => b.to_string(),
            Expr::Color(c) => format!("[{:?}_f32, {:?}, {:?}, {:?}]", c[0], c[1], c[2], c[3]),
            Expr::Ref(s) => sym(s),
            Expr::Not(e) => format!("!({})", e.rust(sym)),
            Expr::Neg(e) => format!("-({})", e.rust(sym)),
            Expr::Bin(BinOp::Concat, a, b) => {
                format!(
                    "{OWNED}(::std::format!(\"{{}}{{}}\", {}, {}))",
                    a.rust(sym),
                    b.rust(sym)
                )
            }
            Expr::Bin(op, a, b) => {
                let o = match op {
                    BinOp::Or => "||",
                    BinOp::And => "&&",
                    BinOp::Eq => "==",
                    BinOp::Ne => "!=",
                    BinOp::Lt => "<",
                    BinOp::Le => "<=",
                    BinOp::Gt => ">",
                    BinOp::Ge => ">=",
                    BinOp::Add => "+",
                    BinOp::Sub => "-",
                    BinOp::Mul => "*",
                    BinOp::Div => "/",
                    BinOp::Rem => "%",
                    BinOp::Concat => unreachable!("handled above"),
                };
                // Text against a literal: compared with a plain `&str`.
                let (a, b) = match (&**a, &**b) {
                    (Expr::Str(_), Expr::Str(_)) => (a.rust(sym), b.rust(sym)),
                    (x, Expr::Str(s)) => (x.rust(sym), format!("{s:?}")),
                    // Only == and != take text, so the sides can swap.
                    (Expr::Str(s), x) => (x.rust(sym), format!("{s:?}")),
                    (a, b) => (a.rust(sym), b.rust(sym)),
                };
                format!("({a} {o} {b})")
            }
            Expr::If(c, a, b) => format!(
                "(if {} {{ {} }} else {{ {} }})",
                c.rust(sym),
                a.rust(sym),
                b.rust(sym)
            ),
            Expr::Call(func @ (Func::Count | Func::Find | Func::Join | Func::Sum), args) => {
                let list = args[0].rust(sym);
                let read = |k: usize| match &args[k] {
                    Expr::Str(code) => code.as_str(),
                    _ => unreachable!("made by `about_list`"),
                };
                match func {
                    Func::Count => {
                        format!("({list}.iter().filter(|o| {}).count() as f32)", read(1))
                    }
                    // Added up as f64: many small ones count next to a big one.
                    Func::Sum => format!("({list}.iter().map(|o| ({}) as f64).sum::<f64>() as f32)", read(1).trim_end_matches(".to_string()")),
                    Func::Find => format!(
                        "{OWNED}({{ let ruvi_v = ({}).to_string(); {list}.iter().find(|o| {} == ruvi_v).map(|o| {}).unwrap_or_default() }})",
                        args[2].rust(sym),
                        read(1),
                        read(3)
                    ),
                    Func::Join if args.len() == 4 => format!(
                        "{OWNED}({list}.iter().map(|o| {} + \"\\n\").collect::<::std::string::String>())",
                        read(2)
                    ),
                    Func::Join if read(1) == "true" => format!(
                        "{OWNED}({list}.iter().map(|o| {}).collect::<::std::vec::Vec<_>>().join(\", \"))",
                        read(2)
                    ),
                    _ => format!(
                        "{OWNED}({list}.iter().filter(|o| {}).map(|o| {}).collect::<::std::vec::Vec<_>>().join(\", \"))",
                        read(1),
                        read(2)
                    ),
                }
            }
            Expr::Call(Func::Cell, args) => {
                let [row, name, Expr::Str(cells)] = &args[..] else {
                    unreachable!("made by `cell`");
                };
                format!(
                    "{OWNED}({{ let o = &{}; match &*{} {{ {cells}_ => ::std::string::String::new() }} }})",
                    row.rust(sym),
                    name.rust(sym)
                )
            }
            Expr::Call(func, args) => {
                let a: Vec<String> = args.iter().map(|a| a.rust(sym)).collect();
                match func {
                    Func::Bytes => {
                        format!("{OWNED}(::ruvi::fmt::bytes(({}).max(0.0) as u64))", a[0])
                    }
                    Func::Thousands => {
                        format!(
                            "{OWNED}(::ruvi::fmt::thousands(({}).max(0.0) as u64))",
                            a[0]
                        )
                    }
                    Func::Duration => format!("{OWNED}(::ruvi::fmt::duration(({}) as f64))", a[0]),
                    Func::Fixed(n) => format!("{OWNED}(::std::format!(\"{{:.{n}}}\", {}))", a[0]),
                    Func::Percent => format!(
                        "(if {1} > 0.0 {{ ({0}) / ({1}) * 100.0 }} else {{ 0.0_f32 }})",
                        a[0], a[1]
                    ),
                    Func::Round => format!("({}).round()", a[0]),
                    Func::Floor => format!("({}).floor()", a[0]),
                    Func::Ceil => format!("({}).ceil()", a[0]),
                    Func::Abs => format!("({}).abs()", a[0]),
                    Func::Min => format!("({}).min({})", a[0], a[1]),
                    Func::Max => format!("({}).max({})", a[0], a[1]),
                    Func::Snap => format!("::ruvi::fmt::snap({}, {}, {})", a[0], a[1], a[2]),
                    Func::Clamp => format!("({}).max({}).min({})", a[0], a[1], a[2]),
                    Func::Alpha => format!("::ruvi::color::alpha({}, {})", a[0], a[1]),
                    Func::Mix => format!("::ruvi::color::mix({}, {}, {})", a[0], a[1], a[2]),
                    Func::Mask => format!(
                        "{OWNED}(\"\\u{{2022}}\".repeat(({}).chars().count()))",
                        a[0]
                    ),
                    Func::Masked => {
                        let or = |k: usize, d: &'static str| a.get(k).map_or(d, |a| a.as_str());
                        format!(
                            "{OWNED}(::ruvi::mask::show(&{}, &{}, &{}, {}, {}))",
                            a[0],
                            a[1],
                            or(2, "\"\""),
                            or(3, "false"),
                            or(4, "false")
                        )
                    }
                    Func::Len => format!("(({}).chars().count() as f32)", a[0]),
                    Func::Upper => format!("{OWNED}(({}).to_uppercase())", a[0]),
                    Func::Lower => format!("{OWNED}(({}).to_lowercase())", a[0]),
                    Func::Trim => format!("{OWNED}(({}).trim().to_string())", a[0]),
                    Func::Border => unreachable!("borders are split into width and color"),
                    Func::IsDark => "::ruvi::theme::is_dark()".into(),
                    Func::OnRoute => format!("::ruvi::route::under(&{}, &{})", a[0], a[1]),
                    Func::OnPath => format!("::ruvi::route::fits(&{}, &{})", a[0], a[1]),
                    Func::PathPart => format!(
                        "{OWNED}(::ruvi::route::part(&{}, ({}) as usize).to_string())",
                        a[0], a[1]
                    ),
                    Func::Word(name) if a.is_empty() => format!("::ruvi::words::word({name:?})"),
                    Func::Word(name) => {
                        let values: Vec<String> = a.iter().map(|a| format!("&{a}")).collect();
                        format!(
                            "{OWNED}(::ruvi::words::with({name:?}, &[{}]))",
                            values.join(", ")
                        )
                    }
                    Func::Count | Func::Find | Func::Join | Func::Sum | Func::Cell => unreachable!("written above"),
                    Func::Part => format!(
                        "{OWNED}(({}).split('|').nth(({}) as usize).map(String::from).unwrap_or_default())",
                        a[0], a[1]
                    ),
                    Func::Hex => format!("{OWNED}(::ruvi::color::to_hex({}))", a[0]),
                    Func::Capitalize => {
                        format!("{OWNED}(::ruvi::fmt::capitalize(&{}))", a[0])
                    }
                    Func::Replace => {
                        format!("{OWNED}(({}).replace(&*{}, &{}))", a[0], a[1], a[2])
                    }
                    Func::Clock12 => format!("{OWNED}(::ruvi::fmt::clock12(&{}))", a[0]),
                    Func::FormatDate => {
                        format!("{OWNED}(::ruvi::date::format(&{}, &{}))", a[0], a[1])
                    }
                    Func::Initials => format!("{OWNED}(::ruvi::fmt::initials(&{}))", a[0]),
                    Func::Line => format!(
                        "{OWNED}(({}).split('\\n').nth(({}) as usize).map(String::from).unwrap_or_default())",
                        a[0], a[1]
                    ),
                    Func::Lines => format!(
                        "(({}).split('\\n').filter(|l| !l.is_empty()).count() as f32)",
                        a[0]
                    ),
                    Func::FileName => format!("{OWNED}(::ruvi::__names(&{}))", a[0]),
                    Func::Letter => format!(
                        "{OWNED}(({}).chars().nth(({}) as usize).map(String::from).unwrap_or_default())",
                        a[0], a[1]
                    ),
                }
            }
            Expr::Match(m, arms, other) => {
                let mut out = format!("({{ let ruvi_m = {}; ", m.rust(sym));
                for (pats, v) in arms {
                    let cond: Vec<String> = pats
                        .iter()
                        .map(|p| match (&**m, p) {
                            (Expr::Str(_), _) => format!("ruvi_m == {}", p.rust(sym)),
                            (_, Expr::Str(s)) => format!("ruvi_m == {s:?}"),
                            _ => format!("ruvi_m == {}", p.rust(sym)),
                        })
                        .collect();
                    out += &format!("if {} {{ {} }} else ", cond.join(" || "), v.rust(sym));
                }
                out += &format!("{{ {} }} }})", other.rust(sym));
                out
            }
        }
    }
}

/// The first letter of every word in upper case, as `ruvi::fmt::capitalize`.
pub fn capitalize(s: &str) -> String {
    let mut start = true;
    let each = s.chars().flat_map(|c| {
        let up = std::mem::replace(&mut start, c.is_whitespace());
        let upper = up.then(|| c.to_uppercase());
        let same = (!up).then_some(c);
        upper.into_iter().flatten().chain(same)
    });
    each.collect()
}
