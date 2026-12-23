//! Checks over the whole program, run on the parsed statements before code
//! generation: argument counts, duplicate names, assignments whose type cannot
//! be right. Everything doubtful passes; only certain mistakes are reported.

use super::ast::{BinOp, Expr, FieldKind, Stmt, VarType};
use std::collections::HashMap;

/// Collected by the parser, which knows the line of each use.
#[derive(Default, Debug, Clone)]
pub struct Uses {
    /// (line, name, number of arguments)
    pub calls: Vec<(usize, String, usize)>,
    /// (line, name) of `name[…]` where `name` is not a declared array
    pub indexed: Vec<(usize, String)>,
}

impl Uses {
    pub fn extend(&mut self, other: Uses) {
        self.calls.extend(other.calls);
        self.indexed.extend(other.indexed);
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Byte,
    /// 16-bit or floating point
    Wide,
    Str,
    NumArray,
    StrArray,
    Unknown,
}

fn kind_of_type(t: &VarType) -> Kind {
    match t {
        VarType::Int => Kind::Byte,
        VarType::Word | VarType::Int16 | VarType::Float | VarType::Real => Kind::Wide,
        VarType::Str => Kind::Str,
        VarType::Array | VarType::WordArray | VarType::FloatArray | VarType::RealArray | VarType::Int16Array => {
            Kind::NumArray
        }
        VarType::StrArray => Kind::StrArray,
        VarType::StructArray(_) => Kind::Unknown,
    }
}

/// What a value is, as far as it is certain.
#[derive(Clone, Copy, PartialEq)]
enum Value {
    Num,
    Str,
    Unknown,
}

#[derive(Default)]
struct Checker<'a> {
    names: HashMap<&'a str, Kind>,
    fns: HashMap<&'a str, Option<&'a VarType>>,
    /// name → (line, number of parameters, source form) of a `sub` / `fn`
    routines: HashMap<&'a str, (usize, usize, String)>,
    labels: HashMap<&'a str, usize>,
    consts: HashMap<&'a str, (usize, String)>,
    errors: Vec<(usize, String)>,
}

/// Every statement with its line, in source order.
fn visit<'a>(stmts: &'a [Stmt], lines: &[usize], pos: &mut usize, f: &mut impl FnMut(&'a Stmt, usize)) {
    for s in stmts {
        let line = lines.get(*pos).copied().unwrap_or(1);
        *pos += 1;
        f(s, line);
        match s {
            Stmt::If(_, a, b) => {
                visit(a, lines, pos, f);
                if let Some(b) = b {
                    visit(b, lines, pos, f);
                }
            }
            Stmt::Loop(_, b)
            | Stmt::ForLoop { body: b, .. }
            | Stmt::WhileLoop(_, b)
            | Stmt::RepeatLoop(b, _)
            | Stmt::SubDef(_, _, b)
            | Stmt::FnDef(_, _, _, b) => visit(b, lines, pos, f),
            Stmt::Select { cases, else_body, .. } => {
                for (_, b) in cases {
                    visit(b, lines, pos, f);
                }
                if let Some(b) = else_body {
                    visit(b, lines, pos, f);
                }
            }
            _ => {}
        }
    }
}

impl<'a> Checker<'a> {
    fn declare(&mut self, name: &'a str, kind: Kind) {
        // the same name with two types (a parameter and a global): no opinion
        let k = self.names.entry(name).or_insert(kind);
        if *k != kind {
            *k = Kind::Unknown;
        }
    }

    fn kind(&self, name: &str) -> Kind {
        self.names.get(name).copied().unwrap_or(Kind::Unknown)
    }

    fn value(&self, e: &Expr) -> Value {
        match e {
            Expr::StringLit(_) | Expr::StrN(_) => Value::Str,
            // a one-character string or its code
            Expr::ChrStr(_) => Value::Unknown,
            Expr::Var(n) => match self.kind(n) {
                Kind::Byte | Kind::Wide => Value::Num,
                Kind::Str => Value::Str,
                _ => Value::Unknown,
            },
            Expr::ArrayGet(n, _) => match self.kind(n) {
                Kind::StrArray => Value::Str,
                Kind::NumArray | Kind::Str => Value::Num,
                _ => Value::Unknown,
            },
            Expr::StructGet { field_kind: FieldKind::Str(_), .. } => Value::Str,
            Expr::BinOp(l, BinOp::Add, r) => match (self.value(l), self.value(r)) {
                (Value::Str, _) | (_, Value::Str) => Value::Str,
                (Value::Num, Value::Num) => Value::Num,
                _ => Value::Unknown,
            },
            Expr::FnCall(n, _) if matches!(n.as_str(), "left$" | "right$" | "mid$") => Value::Str,
            Expr::FnCall(n, _) => match self.fns.get(n.as_str()) {
                Some(Some(VarType::Str)) => Value::Str,
                Some(Some(_)) => Value::Num,
                _ => Value::Unknown,
            },
            _ => Value::Num,
        }
    }

    fn collect(&mut self, s: &'a Stmt, line: usize) {
        match s {
            Stmt::VarDecl { name, vtype, expr } => {
                let kind = match vtype {
                    Some(t) => kind_of_type(t),
                    None => match self.value(expr) {
                        Value::Str => Kind::Str,
                        Value::Num => Kind::Byte,
                        Value::Unknown => Kind::Unknown,
                    },
                };
                self.declare(name, kind);
            }
            Stmt::SubDef(name, params, _) | Stmt::FnDef(name, params, ..) => {
                let text = format!("{s:?}");
                match self.routines.get(name.as_str()) {
                    // the same file included twice is harmless
                    Some((first, _, other)) if *other != text => self.errors.push((
                        line,
                        format!("'{name}' is already defined at line {first}"),
                    )),
                    Some(_) => {}
                    None => {
                        self.routines.insert(name, (line, params.len(), text));
                    }
                }
                if let Stmt::FnDef(_, _, ret, _) = s {
                    self.fns.insert(name, ret.as_ref());
                }
                for (p, t) in params {
                    self.declare(p, t.as_ref().map_or(Kind::Unknown, kind_of_type));
                }
            }
            Stmt::Label(name) => {
                if let Some(first) = self.labels.insert(name, line) {
                    self.errors.push((line, format!("label '{name}' is already defined at line {first}")));
                }
            }
            Stmt::Const(name, v) => {
                let text = format!("{v:?}");
                match self.consts.get(name.as_str()) {
                    Some((first, other)) if *other != text => self.errors.push((
                        line,
                        format!("constant '{name}' already has another value (line {first})"),
                    )),
                    _ => {
                        self.consts.insert(name, (line, text));
                    }
                }
            }
            _ => {}
        }
    }

    fn check_store(&self, s: &Stmt) -> Option<String> {
        let (name, element, expr) = match s {
            Stmt::Assign(n, e) => (n, false, e),
            Stmt::VarDecl { name, expr, vtype: Some(VarType::Int | VarType::Word | VarType::Int16 | VarType::Str) } => {
                (name, false, expr)
            }
            Stmt::ArraySet(n, _, e) => (n, true, e),
            Stmt::Inc(n) | Stmt::Dec(n) | Stmt::Read(n) => {
                return match self.kind(n) {
                    Kind::Str => Some(format!("'{n}' is a string variable")),
                    Kind::NumArray | Kind::StrArray => Some(format!("'{n}' is an array: use {n}[index]")),
                    _ if self.is_const(n) => Some(format!("'{n}' is a constant and cannot be changed")),
                    _ => None,
                }
            }
            _ => return None,
        };
        let kind = self.kind(name);
        let value = self.value(expr);
        if !element {
            if self.is_const(name) {
                return Some(format!("'{name}' is a constant and cannot be changed"));
            }
            if matches!(kind, Kind::NumArray | Kind::StrArray) {
                return Some(format!("'{name}' is an array: use {name}[index] = …"));
            }
            if let (Kind::Byte | Kind::Wide, Expr::FixedLit(_, v, true)) = (kind, expr) {
                let integer = !matches!(s, Stmt::Assign(..)) || kind == Kind::Byte;
                if integer && *v > 65535.0 {
                    return Some(format!("{v} does not fit into '{name}' (0 to 65535): use a single variable"));
                }
            }
        }
        // the type of the place that takes the value
        let wants_str = match (kind, element) {
            (Kind::Str, false) | (Kind::StrArray, true) => true,
            (Kind::Byte | Kind::Wide, false) | (Kind::NumArray, true) => false,
            _ => return None,
        };
        let what = if element { format!("{name}[…]") } else { format!("'{name}'") };
        match (wants_str, value) {
            (true, Value::Num) => Some(format!("{what} is a string: use str$(…) to store a number in it")),
            // `var p: word = text` takes the address of the string
            (false, Value::Str) if kind == Kind::Wide && matches!(expr, Expr::Var(_)) => None,
            (false, Value::Str) => {
                Some(format!("{what} is a number: use val(…) or asc(…) to store a string in it"))
            }
            _ => None,
        }
    }

    fn is_const(&self, name: &str) -> bool {
        self.consts.contains_key(name) && !self.names.contains_key(name)
    }
}

/// Statements after an `end` of the main program that can never run: most often the
/// `end` was meant to close a block that is closed already.
pub fn unreachable(stmts: &[Stmt], lines: &[usize]) -> Option<String> {
    let mut top = vec![];
    let (mut depth_end, mut pos) = (0usize, 0usize);
    visit(stmts, lines, &mut 0, &mut |s, line| {
        if pos >= depth_end {
            top.push((s, line));
            let mut inside = 0;
            visit(std::slice::from_ref(s), &[], &mut 0, &mut |_, _| inside += 1);
            depth_end = pos + inside;
        }
        pos += 1;
    });
    let end = top.iter().position(|(s, _)| matches!(s, Stmt::EndProgram))?;
    let next = top[end + 1..].iter().find(|(s, _)| {
        !matches!(
            s,
            Stmt::SubDef(..) | Stmt::FnDef(..) | Stmt::Data(_) | Stmt::ArrayData(..) | Stmt::TypeDef { .. }
                | Stmt::Const(..) | Stmt::Incbin { .. } | Stmt::LoadSid { .. } | Stmt::MapLoad { .. }
                | Stmt::KoalaLoad { .. } | Stmt::Org(_) | Stmt::EndProgram | Stmt::Bye
        )
    })?;
    if matches!(next.0, Stmt::Label(_)) {
        return None;
    }
    Some(format!(
        "line {}: warning: this 'end' closes no block, so it ends the program; line {} and the lines after it never run",
        top[end].1, next.1
    ))
}

/// Errors (`line N: …`) of the program `stmts` (blocks flattened); `lines` has
/// the source line of each statement in source order.
pub fn check(stmts: &[Stmt], lines: &[usize], uses: &Uses) -> Vec<String> {
    let mut c = Checker::default();
    visit(stmts, lines, &mut 0, &mut |s, line| c.collect(s, line));
    let mut found = vec![];
    visit(stmts, lines, &mut 0, &mut |s, line| found.extend(c.check_store(s).map(|e| (line, e))));
    for (line, name, given) in &uses.calls {
        if let Some((_, takes, _)) = c.routines.get(name.as_str()) {
            if given != takes {
                let s = if *takes == 1 { "" } else { "s" };
                found.push((*line, format!("'{name}' takes {takes} argument{s}, {given} given")));
            }
        }
    }
    for (line, name) in &uses.indexed {
        if matches!(c.kind(name), Kind::Byte) {
            found.push((*line, format!("'{name}' is not an array or a string")));
        }
    }
    c.errors.extend(found);
    c.errors.sort_by_key(|(line, _)| *line);
    let mut out: Vec<String> = vec![];
    for (line, e) in c.errors {
        let e = format!("line {line}: {e}");
        if !out.contains(&e) {
            out.push(e);
        }
    }
    out
}
