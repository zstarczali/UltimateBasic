use super::ast::{BinOp, ColorTarget, Expr, Stmt, VarType};
use super::lexer::Token;
use super::lexer::Token::{LBracket, RBracket};

fn token_label(t: &Token) -> String {
    match t {
        Token::StringLit(s) => format!("\"{}\"", s),
        Token::Number(n) => n.to_string(),
        Token::Addr(n) => format!("${:04X}", n),
        Token::Ident(s) => s.clone(),
        Token::Eof => "<end of file>".into(),
        Token::Newline => "<newline>".into(),
        Token::Assign => "'='".into(),
        Token::Plus => "'+'".into(),
        Token::Minus => "'-'".into(),
        Token::Star => "'*'".into(),
        Token::Slash => "'/'".into(),
        Token::LParen => "'('".into(),
        Token::RParen => "')'".into(),
        Token::LBracket => "'['".into(),
        Token::RBracket => "']'".into(),
        Token::Comma => "','".into(),
        Token::Colon => "':'".into(),
        Token::Eq => "'=='".into(),
        Token::NotEq => "'!='".into(),
        Token::Lt => "'<'".into(),
        Token::Gt => "'>'".into(),
        Token::LtEq => "'<='".into(),
        Token::GtEq => "'>='".into(),
        // Keywords: show as lowercase source text
        other => format!("'{}'", format!("{:?}", other).to_lowercase()),
    }
}

/// Type names that are not keywords.
fn is_type_name(n: &str) -> bool {
    matches!(n, "byte" | "bool" | "boolean" | "integer" | "single" | "double" | "long")
}

/// Statements that are not keywords (their names stay usable).
fn is_plain_statement(n: &str) -> bool {
    matches!(n, "restore" | "swap" | "locate" | "upic" | "option")
}

/// Value of a constant expression with a fraction (`1.5 * 2`).
fn fold_real_const(e: &Expr) -> Option<f64> {
    Some(match e {
        Expr::Number(n) => *n as f64,
        Expr::FixedLit(_, v, _) => *v,
        Expr::BinOp(l, op, r) => {
            let (l, r) = (fold_real_const(l)?, fold_real_const(r)?);
            match op {
                BinOp::Add => l + r,
                BinOp::Sub => l - r,
                BinOp::Mul => l * r,
                BinOp::Div if r != 0.0 => l / r,
                _ => return None,
            }
        }
        _ => return None,
    })
}

/// Recursively fold constant arithmetic/bitwise expressions at parse time.
/// `Number(a) op Number(b)` → `Number(result)` using i16 wrapping arithmetic.
/// Comparison ops are NOT folded (they return 0/1 but context differs).
fn fold_const_expr(e: Expr) -> Expr {
    match e {
        Expr::BinOp(l, op, r) => {
            let l = fold_const_expr(*l);
            let r = fold_const_expr(*r);
            if let (Expr::Number(a), Expr::Number(b)) = (&l, &r) {
                // Only exact results are folded here: `7 / 2` or `300 * 300`
                // keep their operator, so a floating-point (SINGLE / DOUBLE)
                // context can compute 3.5 / 90000. Integer contexts fold the
                // rest in the code generator (`fold_int`), with the old result.
                let (a, b) = (*a, *b);
                let exact: Option<i64> = match op {
                    BinOp::Add => Some(a as i64 + b as i64),
                    BinOp::Sub => Some(a as i64 - b as i64),
                    BinOp::Mul => Some(a as i64 * b as i64),
                    BinOp::Div if b != 0 && a % b == 0 => Some((a / b) as i64),
                    BinOp::Div => None,
                    _ => crate::compiler::ast::fold_int_op(a, &op, b).map(|v| v as i64),
                };
                if let Some(v) = exact {
                    if (i16::MIN as i64..=i16::MAX as i64).contains(&v) {
                        return Expr::Number(v as i16);
                    }
                }
            }
            Expr::BinOp(Box::new(l), op, Box::new(r))
        }
        other => other,
    }
}

/// One piece of a PRINT USING format string.
#[derive(Debug, Clone, PartialEq)]
enum UsingPiece {
    Text(String),
    /// numeric field: positions before the point (with sign / commas), decimals, flags
    /// (1 commas, 2 leading '+', 4 trailing '-', 8 point) — `f_using`'s A / X / Y
    Num(u8, u8, u8),
    /// string field: `&` (0 = whole string), `!` (1), `\  \` (its width)
    Str(u8),
}

/// Split a PRINT USING format (QBasic subset) into text and fields.
fn parse_using_format(fmt: &str) -> Result<Vec<UsingPiece>, String> {
    let c: Vec<char> = fmt.chars().collect();
    let at = |i: usize| c.get(i).copied().unwrap_or('\0');
    let mut out = vec![];
    let mut text = String::new();
    let flush = |text: &mut String, out: &mut Vec<UsingPiece>, piece: UsingPiece| {
        if !text.is_empty() {
            out.push(UsingPiece::Text(std::mem::take(text)));
        }
        out.push(piece);
    };
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        let starts_num =
            ch == '#' || (ch == '.' && at(i + 1) == '#') || (ch == '+' && (at(i + 1) == '#' || at(i + 1) == '.' && at(i + 2) == '#'));
        if ch == '_' && i + 1 < c.len() {
            text.push(c[i + 1]);
            i += 2;
        } else if (ch == '*' && at(i + 1) == '*' || ch == '$' && at(i + 1) == '$') && matches!(at(i + 2), '#' | '.' | '*' | '$') {
            return Err(format!("PRINT USING: '{ch}{ch}' fields are not supported (use '#', '.', ',', '+', '-')"));
        } else if ch == '&' || ch == '!' {
            flush(&mut text, &mut out, UsingPiece::Str(if ch == '!' { 1 } else { 0 }));
            i += 1;
        } else if ch == '\\' && c[i + 1..].contains(&'\\') {
            let close = i + 1 + c[i + 1..].iter().position(|&x| x == '\\').unwrap();
            flush(&mut text, &mut out, UsingPiece::Str((close - i + 1) as u8));
            i = close + 1;
        } else if starts_num {
            let (mut w, mut d, mut f) = (0u8, 0u8, 0u8);
            if ch == '+' {
                f |= 2;
                w += 1;
                i += 1;
            }
            while at(i) == '#' || (at(i) == ',' && w > 0) {
                if at(i) == ',' {
                    f |= 1;
                }
                w += 1;
                i += 1;
            }
            if at(i) == '.' {
                f |= 8;
                i += 1;
                while at(i) == '#' {
                    d += 1;
                    i += 1;
                }
            }
            if at(i) == '^' {
                return Err("PRINT USING: '^^^^' (exponent) fields are not supported".into());
            }
            if at(i) == '-' {
                f |= 4;
                i += 1;
            }
            if d > 9 {
                return Err("PRINT USING: at most 9 decimals".into());
            }
            if w as usize + d as usize > 30 {
                return Err("PRINT USING: a numeric field is at most 30 characters".into());
            }
            flush(&mut text, &mut out, UsingPiece::Num(w, d, f));
        } else {
            text.push(ch);
            i += 1;
        }
    }
    if !text.is_empty() {
        out.push(UsingPiece::Text(text));
    }
    Ok(out)
}

/// Integer constant (array bounds, `const`): folded with the integer rules,
/// whatever the result.
fn fold_int_const(e: Expr) -> Expr {
    let e = fold_const_expr(e);
    match crate::compiler::ast::fold_int(&e) {
        Some(n) => Expr::Number(n),
        None => e,
    }
}

/// One field of a struct type, flattened (`pos.x` for a nested type) with its
/// kind and its default bytes (`image.len() == kind.width()`).
#[derive(Debug, Clone)]
struct StructField {
    name: String,
    kind: super::ast::FieldKind,
    image: Vec<u8>,
}

/// Settings a program gives with `option …` lines (and the CLI).
#[derive(Debug, Clone)]
pub struct SourceOptions {
    /// C64 BASIC PRINT spacing (`option basic print`, `--basic-print`).
    pub basic_print: bool,
    /// Characters of a computed string variable (`option strings n`, 1-255; 80).
    pub str_cap: u8,
    /// String-array slot size in bytes: a power of two, 32 (31 characters) by
    /// default; `option strings n, m` gives m characters, rounded up.
    pub str_slot: u16,
    /// `string * n`: characters of single variables, or of the elements of an array.
    pub str_lens: std::collections::HashMap<String, u8>,
}

#[derive(Clone)]
pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    line: usize,
    consts: std::collections::HashMap<String, i16>,
    declared_vars: std::collections::HashSet<String>,
    /// Declared dimensions for multi-dimensional arrays (row-major).
    /// Only populated for arrays declared with 2+ dimensions, e.g. `array(8, 8)`.
    array_dims: std::collections::HashMap<String, Vec<u16>>,
    /// User-defined struct types: name → field list (in declaration order).
    /// Each field carries (name, VarType); only Int and Word field types are
    /// supported. Field byte offsets are computed on demand from this list.
    types: std::collections::HashMap<String, Vec<(String, VarType)>>,
    /// Which struct type a declared array holds, if any.
    /// `var enemies: TEntity = array(3)` inserts `enemies → TEntity`.
    array_types: std::collections::HashMap<String, String>,
    base_dir: Option<std::path::PathBuf>,
    errors: Vec<String>,
    skip_var_check: bool,
    upic_loaded: bool,
    /// line of the first `upic` command other than `upic load`
    upic_used: Option<usize>,
    statement_lines: Vec<usize>,
    /// `explicit` directive is active — every var / sub-param / fn-param must
    /// declare its type. Set by a pre-scan that looks for the `explicit` token.
    explicit_types: bool,
    /// C64 BASIC PRINT spacing (`--basic-print` / `option basic print`): a `,`
    /// between print items becomes `Expr::PrintZone`.
    basic_print: bool,
    /// `option recursion`: no compile error for call cycles (the program keeps its own state;
    /// parameters and locals still live in fixed zero-page slots)
    allow_recursion: bool,
    /// `option strings n, m` (codegen limits, see `SourceOptions`).
    str_cap: u8,
    str_slot: u16,
    /// Names of every `sub` / `fn` (pre-scanned), for QBasic-style bare calls
    /// (`koszont "zsolt"`) and for telling `;` print separators from statements.
    sub_names: std::collections::HashSet<String>,
    fn_names: std::collections::HashSet<String>,
    /// While parsing a `fn` body: (fn name, hidden result var, result used).
    /// QBasic returns a value by assigning to the function name.
    fn_result: Option<(String, String, bool)>,
    /// Arrays that may be indexed QBasic-style with parentheses: `tabla(1, 2)`.
    array_names: std::collections::HashSet<String>,
    /// Element type of each array (`input t(i)` reads into one of these).
    array_elem_types: std::collections::HashMap<String, VarType>,
    /// sub/fn name → names of the subs/fns its body calls (for the recursion check).
    call_graph: std::collections::HashMap<String, std::collections::BTreeSet<String>>,
    /// Nesting depth of QBasic `select case` (names its hidden selector var).
    select_depth: usize,
    /// Names declared `as single|double` (variables, arrays, parameters,
    /// function results): a statement that mentions one is a floating-point
    /// statement, where 32768-65535 literals keep their unsigned value.
    real_names: std::collections::HashSet<String>,
    /// Parsing the body of a routine closed by `end sub` / `end function`: a
    /// bare `end` alone on its line there ends the program (QBasic).
    qb_routine: bool,
    /// Line of the last `syntax_error`: one report per line, the rest are its consequences.
    syntax_error_line: Option<usize>,
    /// Loops around the statement being parsed (`break` / `continue` need one).
    loop_depth: usize,
    /// Struct types as byte layouts (fields in order, nested types flattened).
    struct_layouts: std::collections::HashMap<String, Vec<StructField>>,
    /// Struct-typed parameters of the routine being parsed: name → type.
    struct_vars: std::collections::HashMap<String, String>,
    /// Struct parameters found by `parse_param_list`, taken by the body.
    pending_struct_params: Vec<(String, String)>,
    /// `const NAME = "text"` / `const NAME = 1.5` (whole numbers are in `consts`).
    value_consts: std::collections::HashMap<String, Expr>,
    /// Declared types of scalar variables and parameters seen so far.
    var_types: std::collections::HashMap<String, VarType>,
    uses: super::check::Uses,
    /// Functions with a string result.
    str_fns: std::collections::HashSet<String>,
    /// Functions of `PRELUDE` the program calls.
    prelude: std::collections::BTreeSet<&'static str>,
    /// Parsing an `include`d file: the main file adds the prelude.
    included: bool,
    /// First pass over the program (`parse`): the files seen so far, with their routines.
    trial: Option<Vec<super::scopes::File>>,
    /// Which names are locals of a routine (from the first pass).
    scopes: std::rc::Rc<super::scopes::Scopes>,
    /// The `include`d file being parsed (`None`: the main program).
    file: Option<std::path::PathBuf>,
    /// Parsing the body of a `sub` / `fn`.
    in_routine: bool,
    /// Parameters of that routine.
    params: std::collections::HashSet<String>,
    /// `var p: TName`: a struct variable, kept as an array with one element.
    struct_scalars: std::collections::HashSet<String>,
    /// `option integer`: numbers without a type are 16-bit signed.
    wide_default: bool,
    /// `* n` after `string`, for the declaration being parsed.
    str_len: Option<u8>,
    /// Variables and arrays declared `string * n`.
    str_lens: std::collections::HashMap<String, u8>,
}

/// A place a value can be stored in: `x`, `a[i]`, `t[i].field`, `p.field`.
#[derive(Clone)]
enum Target {
    Var(String),
    Element(String, Expr),
    Field { arr: String, idx: Expr, off: u16, kind: super::ast::FieldKind, elem_size: u16 },
}

impl Target {
    fn get(&self) -> Expr {
        match self.clone() {
            Target::Var(n) => Expr::Var(n),
            Target::Element(a, i) => Expr::ArrayGet(a, Box::new(i)),
            Target::Field { arr, idx, off, kind, elem_size } => {
                Expr::StructGet { arr, idx: Box::new(idx), field_offset: off, field_kind: kind, elem_size }
            }
        }
    }

    fn set(&self, expr: Expr) -> Stmt {
        match self.clone() {
            Target::Var(n) => Stmt::Assign(n, expr),
            Target::Element(a, i) => Stmt::ArraySet(a, i, expr),
            Target::Field { arr, idx, off, kind, elem_size } => {
                Stmt::StructSet { arr, idx, field_offset: off, field_kind: kind, elem_size, expr }
            }
        }
    }

    fn name(&self) -> &str {
        match self {
            Target::Var(n) | Target::Element(n, _) | Target::Field { arr: n, .. } => n,
        }
    }
}

/// Evaluating `e` twice gives the same value and has no side effects.
fn is_repeatable(e: &Expr) -> bool {
    match e {
        Expr::Number(_) | Expr::Var(_) | Expr::FixedLit(..) => true,
        Expr::BinOp(l, _, r) => is_repeatable(l) && is_repeatable(r),
        Expr::ArrayGet(_, i) | Expr::StructGet { idx: i, .. } => is_repeatable(i),
        _ => false,
    }
}

/// String functions written in the language itself; only the ones a program
/// calls are compiled into it. `{case}` is filled in by `prelude_source`.
const PRELUDE: &[(&str, &str)] = &[
    (
        "instr",
        "fn instr(instr__h: string, instr__n: string): byte
var instr__i = 0
var instr__j = 0
if instr__n[0] = 0 then return 1
while instr__h[instr__i] <> 0
instr__j = 0
while instr__n[instr__j] <> 0
if instr__h[instr__i + instr__j] <> instr__n[instr__j] then break
instr__j = instr__j + 1
end
if instr__n[instr__j] = 0 then return instr__i + 1
instr__i = instr__i + 1
end
return 0
end
",
    ),
    ("ucase$", "fn ucase$(ucase__s: string): string\nvar ucase__r: string\nvar ucase__i = 0\nvar ucase__c = 0\n{case}return ucase__r\nend\n"),
    ("lcase$", "fn lcase$(lcase__s: string): string\nvar lcase__r: string\nvar lcase__i = 0\nvar lcase__c = 0\n{case}return lcase__r\nend\n"),
    (
        "hex$",
        "fn hex$(hex__n: word): string
var hex__s: string = \"0123456789ABCDEF\"
var hex__h: byte = hex__n shr 8
var hex__l: byte = hex__n and 255
if hex__h = 0 then return chr$(hex__s[hex__l shr 4]) + chr$(hex__s[hex__l and 15])
return chr$(hex__s[hex__h shr 4]) + chr$(hex__s[hex__h and 15]) + chr$(hex__s[hex__l shr 4]) + chr$(hex__s[hex__l and 15])
end
",
    ),
    ("inkey$", "fn inkey$(): string\nvar inkey__c = inkey()\nif inkey__c = 0 then return \"\"\nreturn chr$(inkey__c)\nend\n"),
];

/// Source of a `PRELUDE` function. Without `lowercase` the C64 shows a single
/// case, so `ucase$` / `lcase$` return the text as it is.
fn prelude_source(name: &str, source: &str, two_cases: bool) -> String {
    let p = name.trim_end_matches("case$");
    let body = if two_cases {
        // letters are $41-$5A (lower) and $61-$7A or, from the keyboard, $C1-$DA (upper)
        let change = if name == "ucase$" {
            "if ucase__c >= $41 and ucase__c <= $5A then ucase__c = ucase__c + $20\n"
        } else {
            "if lcase__c >= $C1 and lcase__c <= $DA then lcase__c = lcase__c - $60\n\
             if lcase__c >= $61 and lcase__c <= $7A then lcase__c = lcase__c - $20\n"
        };
        format!(
            "while {p}case__s[{p}case__i] <> 0\n{p}case__c = {p}case__s[{p}case__i]\n{change}\
             {p}case__r = {p}case__r + chr$({p}case__c)\n{p}case__i = {p}case__i + 1\nend\n"
        )
    } else {
        format!("{p}case__r = {p}case__s\n")
    };
    source.replace("{case}", &body)
}

/// QBasic's `dim shared x` declares like `dim x`; `shared x` in a routine says what is true
/// anyway (it uses the program's `x`). Both words go away.
fn drop_shared(tokens: &mut Vec<Token>) {
    let is_shared = |t: Option<&Token>| matches!(t, Some(Token::Ident(s)) if s == "shared");
    let mut i = 0;
    while i < tokens.len() {
        if is_shared(tokens.get(i)) && matches!(tokens.get(i + 1), Some(Token::Ident(a)) if a != "as") {
            let starts = i == 0 || matches!(tokens[i - 1], Token::Newline | Token::Colon | Token::Semicolon);
            if i > 0 && tokens[i - 1] == Token::Dim {
                tokens.remove(i);
            } else if starts {
                let end = tokens[i..].iter().position(|t| matches!(t, Token::Newline | Token::Colon | Token::Eof));
                tokens.drain(i..end.map_or(tokens.len(), |n| i + n));
            }
        }
        i += 1;
    }
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self::new_with_consts_and_base(tokens, Default::default(), None)
    }

    pub fn new_with_base(tokens: Vec<Token>, base_dir: std::path::PathBuf) -> Self {
        Self::new_with_consts_and_base(tokens, Default::default(), Some(base_dir))
    }

    pub fn new_with_consts(
        tokens: Vec<Token>,
        consts: std::collections::HashMap<String, i16>,
    ) -> Self {
        Self::new_with_consts_and_base(tokens, consts, None)
    }

    pub fn new_with_consts_and_base(
        tokens: Vec<Token>,
        consts: std::collections::HashMap<String, i16>,
        base_dir: Option<std::path::PathBuf>,
    ) -> Self {
        Self {
            tokens,
            pos: 0,
            line: 1,
            consts,
            declared_vars: std::collections::HashSet::new(),
            array_dims: std::collections::HashMap::new(),
            types: std::collections::HashMap::new(),
            array_types: std::collections::HashMap::new(),
            base_dir,
            errors: vec![],
            skip_var_check: false,
            upic_loaded: false,
            upic_used: None,
            statement_lines: vec![],
            explicit_types: false,
            basic_print: false,
            allow_recursion: false,
            str_cap: 80,
            str_slot: 32,
            sub_names: std::collections::HashSet::new(),
            fn_names: std::collections::HashSet::new(),
            fn_result: None,
            array_names: std::collections::HashSet::new(),
            array_elem_types: std::collections::HashMap::new(),
            call_graph: std::collections::HashMap::new(),
            select_depth: 0,
            real_names: std::collections::HashSet::new(),
            qb_routine: false,
            syntax_error_line: None,
            loop_depth: 0,
            struct_layouts: std::collections::HashMap::new(),
            struct_vars: std::collections::HashMap::new(),
            pending_struct_params: vec![],
            value_consts: std::collections::HashMap::new(),
            var_types: std::collections::HashMap::new(),
            uses: Default::default(),
            str_fns: Default::default(),
            prelude: Default::default(),
            included: false,
            trial: None,
            scopes: Default::default(),
            file: None,
            in_routine: false,
            params: Default::default(),
            struct_scalars: Default::default(),
            wide_default: false,
            str_len: None,
            str_lens: Default::default(),
        }
    }

    pub fn errors(&self) -> &[String] {
        &self.errors
    }

    pub fn statement_lines(&self) -> &[usize] {
        &self.statement_lines
    }

    /// Calls and subscripts, for the checks that need the whole program (`check.rs`).
    pub fn uses(&self) -> &super::check::Uses {
        &self.uses
    }

    /// Enable `explicit` mode: every `var`, `sub`-param, and `fn`-param
    /// declaration must carry a `:type` annotation. Enabled by the CLI flag
    /// `--explicit`; a line `option explicit` in the source does the same.
    pub fn set_explicit(&mut self, on: bool) {
        self.explicit_types = on;
    }

    pub fn set_basic_print(&mut self, on: bool) {
        self.basic_print = on;
    }

    /// C64 BASIC PRINT spacing on (option, or `option basic print` in the source).
    pub fn basic_print(&self) -> bool {
        self.basic_print
    }

    /// Everything the `option …` lines set (for the code generator).
    pub fn source_options(&self) -> SourceOptions {
        SourceOptions { basic_print: self.basic_print, str_cap: self.str_cap, str_slot: self.str_slot, str_lens: self.str_lens.clone() }
    }

    /// `option basic print` at the start of a statement: switch the mode on and
    /// drop the three tokens (the line stays, empty).
    fn take_option_directives(&mut self) {
        let mut i = 0;
        while i + 2 < self.tokens.len() {
            let at_start = i == 0 || matches!(self.tokens[i - 1], Token::Newline | Token::Colon);
            if at_start
                && matches!(&self.tokens[i], Token::Ident(o) if o == "option")
                && matches!(&self.tokens[i + 1], Token::Ident(b) if b == "basic")
                && self.tokens[i + 2] == Token::Print
            {
                self.basic_print = true;
                self.tokens.drain(i..i + 3);
                if i > 0 && self.tokens.get(i) == Some(&Token::Colon) {
                    self.tokens.remove(i);
                }
                continue;
            }
            // `option explicit`: every declaration needs a type (`--explicit`)
            if at_start
                && matches!(&self.tokens[i], Token::Ident(o) if o == "option")
                && matches!(&self.tokens[i + 1], Token::Ident(e) if e == "explicit")
            {
                self.explicit_types = true;
                self.tokens.drain(i..i + 2);
                if i > 0 && self.tokens.get(i) == Some(&Token::Colon) {
                    self.tokens.remove(i);
                }
                continue;
            }
            // `option recursion`: allow call cycles (check_recursion reports nothing)
            if at_start
                && matches!(&self.tokens[i], Token::Ident(o) if o == "option")
                && matches!(&self.tokens[i + 1], Token::Ident(r) if r == "recursion")
            {
                self.allow_recursion = true;
                self.tokens.drain(i..i + 2);
                if i > 0 && self.tokens.get(i) == Some(&Token::Colon) {
                    self.tokens.remove(i);
                }
                continue;
            }
            // `option integer`: 16-bit signed numbers where no type is given
            if at_start
                && matches!(&self.tokens[i], Token::Ident(o) if o == "option")
                && matches!(&self.tokens[i + 1], Token::Ident(r) if r == "integer")
            {
                self.wide_default = true;
                self.tokens.drain(i..i + 2);
                if i > 0 && self.tokens.get(i) == Some(&Token::Colon) {
                    self.tokens.remove(i);
                }
                continue;
            }
            // `option strings n [, m]`: string variable / array element length
            if at_start
                && matches!(&self.tokens[i], Token::Ident(o) if o == "option")
                && matches!(&self.tokens[i + 1], Token::Ident(s) if s == "strings")
            {
                let num = |t: Option<&Token>| match t {
                    Some(Token::Number(n)) => Some(*n as i32),
                    _ => None,
                };
                let mut end = i + 2;
                let n = num(self.tokens.get(end));
                end += 1;
                let mut m = None;
                if self.tokens.get(end) == Some(&Token::Comma) {
                    m = num(self.tokens.get(end + 1));
                    end += 2;
                }
                match (n, m) {
                    (Some(n @ 1..=255), m) if m.is_none_or(|m| (1..=255).contains(&m)) => {
                        self.str_cap = n as u8;
                        if let Some(m) = m {
                            self.str_slot = ((m + 1) as u16).next_power_of_two().max(32);
                        }
                    }
                    _ => self.errors.push(
                        "option strings: lengths must be 1-255 (option strings 200 or option strings 200, 63)".into(),
                    ),
                }
                self.tokens.drain(i..end.min(self.tokens.len()));
                continue;
            }
            i += 1;
        }
    }

    /// Parse a SID file at compile time and build a LoadSid statement.
    ///
    /// PSID/RSID header layout (big-endian):
    ///   $00-$03  magic "PSID" or "RSID"
    ///   $04-$05  version (1 or 2)
    ///   $06-$07  data offset into file (= $76 for v1, $7C for v2)
    ///   $08-$09  load address (0 = first 2 bytes of data are the address)
    ///   $0A-$0B  init address
    ///   $0C-$0D  play address
    ///   ... more header fields ...
    ///   At data_offset: music data
    fn parse_load_sid(&mut self, filename: &str, override_addr: Option<u16>) -> Option<Stmt> {
        // Resolve the path relative to the source file's directory.
        let path: std::path::PathBuf = if let Some(base) = &self.base_dir {
            base.join(filename)
        } else {
            std::path::PathBuf::from(filename)
        };

        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                self.errors
                    .push(format!("load sid: cannot read '{}': {}", path.display(), e));
                return None;
            }
        };

        // Validate magic and minimum header size (need at least 14 bytes for the address fields)
        if bytes.len() < 14 || (&bytes[0..4] != b"PSID" && &bytes[0..4] != b"RSID") {
            self.errors.push(format!(
                "load sid: '{}' is not a valid PSID/RSID file",
                filename
            ));
            return None;
        }

        let data_offset = u16::from_be_bytes([bytes[0x06], bytes[0x07]]) as usize;
        let load_addr_hdr = u16::from_be_bytes([bytes[0x08], bytes[0x09]]);
        let init_addr = u16::from_be_bytes([bytes[0x0A], bytes[0x0B]]);
        let play_addr = u16::from_be_bytes([bytes[0x0C], bytes[0x0D]]);

        if data_offset >= bytes.len() {
            self.errors.push(format!(
                "load sid: '{}' data offset beyond file end",
                filename
            ));
            return None;
        }

        let music_raw = &bytes[data_offset..];

        // If load address in header is 0, the first two bytes of the data are the load address (PRG-style).
        let (load_addr_from_file, music_data) = if load_addr_hdr == 0 {
            if music_raw.len() < 2 {
                self.errors
                    .push(format!("load sid: '{}' truncated data section", filename));
                return None;
            }
            let a = u16::from_le_bytes([music_raw[0], music_raw[1]]);
            (a, music_raw[2..].to_vec())
        } else {
            (load_addr_hdr, music_raw.to_vec())
        };

        // An explicit address in source overrides whatever the SID header says.
        let load_addr = override_addr.unwrap_or(load_addr_from_file);

        // Inject sid_init and sid_play as compile-time constants so the source
        // code can reference them in expressions, sys calls, irq statements, etc.
        self.consts.insert("sid_init".to_string(), init_addr as i16);
        self.consts.insert("sid_play".to_string(), play_addr as i16);

        Some(Stmt::LoadSid {
            load_addr,
            init_addr,
            play_addr,
            data: music_data,
        })
    }

    /// `tune [at addr]` ... `end` — inline SID tracker tune. Builds the player
    /// and data at compile time and emits a `LoadSid`, so `sid_init`,
    /// `sid_play` and `music play|stop|pause|resume` work as for `load sid`.
    ///
    /// Lines inside the block:
    ///   speed N                                   frames per row
    ///   inst id, ctrl, ad, sr, pw, cutoff, resfilt, modevol
    ///   order p, p, ...                           pattern order
    ///   pat p, voice, "C-4 01", "...", ...        up to 32 rows for voice 0-2
    fn parse_tune_block(&mut self) -> Option<Stmt> {
        use super::tune::{self, Cell, Instrument, TuneDef, ROWS};
        let mut base = tune::DEFAULT_ADDR;
        if self.peek() == &Token::At {
            self.advance();
            base = self.parse_addr();
        }
        self.expect_newline();
        let mut def = TuneDef::default();
        let mut ok = true;
        loop {
            self.skip_newlines();
            match self.peek().clone() {
                Token::End => {
                    self.advance();
                    break;
                }
                Token::Eof => {
                    self.errors.push("tune: missing 'end'".to_string());
                    ok = false;
                    break;
                }
                _ => {}
            }
            let word = match self.advance() {
                Token::Ident(s) => s.to_lowercase(),
                Token::Speed => "speed".to_string(),
                other => {
                    self.errors.push(format!("tune: unexpected {:?}", other));
                    ok = false;
                    while !matches!(self.peek(), Token::Newline | Token::Eof) {
                        self.advance();
                    }
                    continue;
                }
            };
            let mut nums: Vec<u16> = Vec::new();
            let mut cells: Vec<String> = Vec::new();
            while !matches!(self.peek(), Token::Newline | Token::Eof) {
                match self.peek().clone() {
                    Token::Comma => {
                        self.advance();
                    }
                    Token::StringLit(s) => {
                        self.advance();
                        cells.push(s);
                    }
                    _ => nums.push(self.parse_addr()),
                }
            }
            match word.as_str() {
                "speed" => {
                    if let Some(&n) = nums.first() {
                        def.speed = n.clamp(1, 255) as u8;
                    } else {
                        self.errors.push("tune: 'speed' needs a number".to_string());
                        ok = false;
                    }
                }
                "inst" | "imod" | "ifilt" | "igate" | "itab" => {
                    let (need, usage) = match word.as_str() {
                        "inst" => (8, "'inst' needs id, ctrl, ad, sr, pw, cutoff, resfilt, modevol"),
                        "imod" => (7, "'imod' needs id, vibdelay, vibspeed, vibdepth, pwmspeed, pwmmin, pwmmax"),
                        "ifilt" => (4, "'ifilt' needs id, cutend, sweep, pingpong"),
                        "igate" => (4, "'igate' needs id, gatetimer, hardrestart, firstwave"),
                        _ => (3, "'itab' needs id, speed, loop (255 = none), then step strings like \"41 +4\""),
                    };
                    let count_ok = if word == "itab" { nums.len() == need } else { nums.len() == need && cells.is_empty() };
                    if !count_ok || nums[0] > 255 {
                        self.errors.push(format!("tune: {}", usage));
                        ok = false;
                        continue;
                    }
                    let id = nums[0] as usize;
                    if def.insts.len() <= id {
                        def.insts.resize(id + 1, Instrument::default());
                    }
                    let ins = &mut def.insts[id];
                    match word.as_str() {
                        "inst" => {
                            ins.ctrl = nums[1] as u8;
                            ins.ad = nums[2] as u8;
                            ins.sr = nums[3] as u8;
                            ins.pw = nums[4];
                            ins.cutoff = nums[5];
                            ins.res_filt = nums[6] as u8;
                            ins.mode_vol = nums[7] as u8;
                        }
                        "imod" => {
                            ins.vib_delay = nums[1].min(255) as u8;
                            ins.vib_speed = nums[2].min(15) as u8;
                            ins.vib_depth = nums[3].min(15) as u8;
                            ins.pwm_speed = nums[4].min(255) as u8;
                            ins.pwm_min = nums[5].min(4095);
                            ins.pwm_max = nums[6].min(4095);
                        }
                        "ifilt" => {
                            ins.cut_end = Some(nums[1].min(2047));
                            ins.cut_speed = nums[2].min(127) as u8;
                            ins.cut_ping = nums[3] != 0;
                        }
                        "igate" => {
                            ins.gate_timer = nums[1].min(15) as u8;
                            ins.hard_restart = nums[2] != 0;
                            ins.first_wave = nums[3] as u8;
                        }
                        _ => {
                            if cells.len() > tune::MAX_TABLE_STEPS {
                                self.errors.push(format!("tune: a table has at most {} steps", tune::MAX_TABLE_STEPS));
                                ok = false;
                                continue;
                            }
                            ins.table_speed = nums[1].clamp(1, 15) as u8;
                            ins.table_loop = nums[2].min(255) as u8;
                            ins.table.clear();
                            for text in &cells {
                                match tune::parse_table_step(text) {
                                    Ok(step) => ins.table.push(step),
                                    Err(e) => {
                                        self.errors.push(format!("tune: instrument {} table: {}", id, e));
                                        ok = false;
                                    }
                                }
                            }
                        }
                    }
                }
                "order" => def.order.extend(nums.iter().map(|&n| n as u8)),
                "pat" => {
                    if nums.len() != 2 || nums[1] > 2 {
                        self.errors.push("tune: 'pat' needs pattern, voice (0-2), then row strings".to_string());
                        ok = false;
                    } else if cells.len() > ROWS {
                        self.errors.push(format!("tune: a pattern has at most {} rows", ROWS));
                        ok = false;
                    } else if nums[0] as usize >= tune::MAX_PATTERNS {
                        self.errors.push(format!("tune: pattern number must be 0-{}", tune::MAX_PATTERNS - 1));
                        ok = false;
                    } else {
                        let (p, v) = (nums[0] as usize, nums[1] as usize);
                        if def.patterns.len() <= p {
                            def.patterns.resize(p + 1, [[Cell::default(); ROWS]; 3]);
                        }
                        for (r, text) in cells.iter().enumerate() {
                            match tune::parse_cell(text) {
                                Ok(c) => def.patterns[p][v][r] = c,
                                Err(e) => {
                                    self.errors.push(format!("tune: pattern {} voice {} row {}: {}", p, v, r, e));
                                    ok = false;
                                }
                            }
                        }
                    }
                }
                other => {
                    self.errors.push(format!(
                        "tune: unknown line '{}' (use speed, inst, imod, ifilt, igate, itab, order, pat)",
                        other
                    ));
                    ok = false;
                }
            }
        }
        if !ok {
            return None;
        }
        match tune::build(&def, base) {
            Ok(data) => {
                self.consts.insert("sid_init".to_string(), base as i16);
                self.consts.insert("sid_play".to_string(), base.wrapping_add(3) as i16);
                Some(Stmt::LoadSid {
                    load_addr: base,
                    init_addr: base,
                    play_addr: base.wrapping_add(3),
                    data,
                })
            }
            Err(e) => {
                self.errors.push(e);
                None
            }
        }
    }

    /// `upic` followed by one of its commands (a variable may have that name otherwise).
    fn at_upic(&self) -> bool {
        matches!(self.peek(), Token::Ident(n) if n == "upic")
            && match self.peek2() {
                Token::Load | Token::On | Token::Off => true,
                Token::Ident(w) => w == "show",
                _ => false,
            }
    }

    /// `upic load "f.upic"` / `upic on` / `upic show` / `upic off` (compiler/upic.rs).
    fn parse_upic(&mut self) -> Option<Stmt> {
        use crate::compiler::upic;
        self.advance();
        let addr = match self.advance() {
            Token::On => upic::ON,
            Token::Off => upic::OFF,
            Token::Load => {
                let Token::StringLit(filename) = self.peek().clone() else {
                    self.errors.push(format!("line {}: upic load expects a quoted file name", self.line));
                    return None;
                };
                self.advance();
                if self.upic_loaded {
                    self.errors.push(format!("line {}: upic load: a program holds one picture", self.line));
                    return None;
                }
                self.upic_loaded = true;
                let path = match &self.base_dir {
                    Some(base) => base.join(&filename),
                    None => std::path::PathBuf::from(&filename),
                };
                let bytes = match std::fs::read(&path) {
                    Ok(bytes) => bytes,
                    Err(error) => {
                        self.errors.push(format!("line {}: upic load: cannot read '{}': {}", self.line, path.display(), error));
                        return None;
                    }
                };
                return match upic::block(&bytes) {
                    Some(data) => Some(Stmt::Incbin { path: filename, data, address: Some(upic::BLOCK) }),
                    None => {
                        self.errors.push(format!("line {}: upic load: '{}' is not a UPIC picture (.upic, or the .bin of the Hi-Res editor)", self.line, filename));
                        None
                    }
                };
            }
            _ => upic::SHOW,
        };
        self.upic_used.get_or_insert(self.line);
        Some(Stmt::Sys { addr, arg: None })
    }

    /// The program has a UPIC picture. `upic` commands without one are an error.
    pub fn finish_upic(&mut self) -> bool {
        if let (false, Some(line)) = (self.upic_loaded, self.upic_used) {
            self.errors.push(format!("line {line}: upic needs a picture: upic load \"file.upic\""));
        }
        self.upic_loaded
    }

    /// `palette "f.vpl"` / `palette reset` / `palette i, $RRGGBB` / `palette i, r, g, b`
    /// (after the keyword).
    fn parse_palette(&mut self) -> Option<Stmt> {
        let at_end = |t: &Token| matches!(t, Token::Newline | Token::Colon | Token::Eof);
        match self.peek().clone() {
            Token::StringLit(filename) => {
                self.advance();
                let path = self
                    .base_dir
                    .as_ref()
                    .map(|base| base.join(&filename))
                    .unwrap_or_else(|| std::path::PathBuf::from(&filename));
                let bytes = match std::fs::read(&path) {
                    Ok(bytes) => bytes,
                    Err(error) => {
                        self.errors.push(format!(
                            "line {}: palette: cannot read '{}': {}",
                            self.line,
                            path.display(),
                            error
                        ));
                        return None;
                    }
                };
                match crate::compiler::u64pal::palette_colors(&bytes) {
                    Some(colors) => Some(Stmt::PaletteLoad { path: filename, colors }),
                    None => {
                        self.errors.push(format!(
                            "line {}: palette: '{}' has no 16 colours (VICE .vpl, GIMP .gpl, #RRGGBB list or .act)",
                            self.line, filename
                        ));
                        None
                    }
                }
            }
            Token::Ident(word) if word.eq_ignore_ascii_case("reset") => {
                self.advance();
                Some(Stmt::PaletteReset)
            }
            _ => {
                let index = self.parse_expr();
                if let Expr::Number(n) = index {
                    if !(0..=15).contains(&n) {
                        self.errors.push(format!("line {}: palette: colour index {} is not 0-15", self.line, n));
                    }
                }
                if self.peek() != &Token::Comma {
                    self.errors.push(format!(
                        "line {}: palette: use palette \"file.vpl\", palette index, $RRGGBB, palette index, r, g, b or palette reset",
                        self.line
                    ));
                    return None;
                }
                self.advance();
                // a lone literal is the whole colour, $RRGGBB
                let rgb = match self.peek().clone() {
                    Token::Number(n) if n >= 0 => Some(n as u32),
                    Token::Addr(a) => Some(a as u32),
                    Token::FixedLit(_, v, _) if v.fract() == 0.0 && (0.0..=16_777_215.0).contains(&v) => Some(v as u32),
                    Token::FixedLit(_, v, _) if v.fract() == 0.0 && v > 16_777_215.0 => {
                        self.errors.push(format!("line {}: palette: colour ${:X} is not $000000-$FFFFFF", self.line, v as u64));
                        Some(0)
                    }
                    _ => None,
                };
                if let Some(rgb) = rgb.filter(|_| self.tokens.get(self.pos + 1).is_none_or(at_end)) {
                    self.advance();
                    let byte = |shift: u32| Expr::Number(((rgb >> shift) & 0xFF) as i16);
                    return Some(Stmt::PaletteColor { index, r: byte(16), g: byte(8), b: byte(0) });
                }
                let r = self.parse_expr();
                if self.peek() != &Token::Comma {
                    self.errors.push(format!(
                        "line {}: palette: the colour is a $RRGGBB literal or three values r, g, b",
                        self.line
                    ));
                    return None;
                }
                self.advance();
                let g = self.parse_expr();
                self.expect_comma();
                let b = self.parse_expr();
                for (name, e) in [("red", &r), ("green", &g), ("blue", &b)] {
                    if let Expr::Number(n) = e {
                        if !(0..=255).contains(n) {
                            self.errors.push(format!("line {}: palette: {} {} is not 0-255", self.line, name, n));
                        }
                    }
                }
                Some(Stmt::PaletteColor { index, r, g, b })
            }
        }
    }

    /// Read and validate the compact UltimateBasic character-map format.
    fn parse_map_file(&mut self, filename: &str) -> Option<Stmt> {
        let path = self
            .base_dir
            .as_ref()
            .map(|base| base.join(filename))
            .unwrap_or_else(|| std::path::PathBuf::from(filename));
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.errors.push(format!(
                    "map load: cannot read '{}': {}",
                    path.display(),
                    error
                ));
                return None;
            }
        };
        if bytes.windows(17).any(|w| w == b"\"kind\":\"lv-level\"") {
            return self.parse_level_file(filename, &bytes);
        }
        if bytes.len() < 13 || &bytes[..4] != b"UBMP" {
            // VisualAssembler map exports contain the 1000 screen bytes and
            // 1000 color bytes first, followed by optional assets and a JSON
            // metadata trailer.  Accept that file directly so users do not
            // need a separate UBMP conversion step.
            if bytes.len() >= 2000 && bytes.windows(15).any(|w| w == b"\"kind\":\"me-map\"") {
                let metadata_start = bytes[2000..]
                    .windows(10)
                    .position(|w| w == b"{\"version\"")
                    .map(|offset| 2000 + offset);
                let metadata = metadata_start
                    .map(|offset| String::from_utf8_lossy(&bytes[offset..]).into_owned())
                    .unwrap_or_default();
                let number = |key: &str| -> u8 {
                    metadata
                        .find(key)
                        .and_then(|start| {
                            let tail = &metadata[start + key.len()..];
                            let digits: String = tail
                                .chars()
                                .skip_while(|c| !c.is_ascii_digit())
                                .take_while(|c| c.is_ascii_digit())
                                .collect();
                            digits.parse::<u8>().ok()
                        })
                        .unwrap_or(0)
                };
                let multicolor = metadata.contains("\"multicolor\":true");
                return Some(Stmt::MapLoad {
                    width: 40,
                    height: 25,
                    flags: 1 | if multicolor { 2 } else { 0 },
                    bg: [
                        number("\"bgColor\"") & 15,
                        number("\"mc1Color\"") & 15,
                        number("\"mc2Color\"") & 15,
                    ],
                    chars: bytes[..1000].to_vec(),
                    colors: Some(bytes[1000..2000].iter().map(|c| c & 15).collect()),
                    address: None,
                });
            }
            self.errors.push(format!(
                "map load: '{}' is neither UBMP nor a VisualAssembler map binary",
                filename
            ));
            return None;
        }
        if bytes[4] != 1 {
            self.errors.push(format!(
                "map load: '{}' uses unsupported UBMP version {}",
                filename, bytes[4]
            ));
            return None;
        }
        let flags = bytes[5];
        if flags & !0x03 != 0 {
            self.errors.push(format!(
                "map load: '{}' contains unsupported flags ${:02X}",
                filename, flags
            ));
            return None;
        }
        let width = u16::from_le_bytes([bytes[6], bytes[7]]);
        let height = u16::from_le_bytes([bytes[8], bytes[9]]);
        if width == 0 || height == 0 || width > 255 || height > 255 {
            self.errors.push(format!(
                "map load: '{}' dimensions must be 1-255 (got {}x{})",
                filename, width, height
            ));
            return None;
        }
        let cells = width as usize * height as usize;
        let expected = 13 + cells + if flags & 1 != 0 { cells } else { 0 };
        if bytes.len() != expected {
            self.errors.push(format!(
                "map load: '{}' has {} bytes, expected {} for {}x{}{}",
                filename,
                bytes.len(),
                expected,
                width,
                height,
                if flags & 1 != 0 { " with colors" } else { "" }
            ));
            return None;
        }
        let chars = bytes[13..13 + cells].to_vec();
        let colors = (flags & 1 != 0).then(|| bytes[13 + cells..].to_vec());
        Some(Stmt::MapLoad {
            width: width as u8,
            height: height as u8,
            flags,
            bg: [bytes[10] & 15, bytes[11] & 15, bytes[12] & 15],
            chars,
            colors,
            address: None,
        })
    }

    /// VisualAssembler Level Editor project (`lv-level`): library screens of 2000 bytes
    /// (1000 screen codes + 1000 colors) placed on a grid; composed into one map.
    fn parse_level_file(&mut self, filename: &str, bytes: &[u8]) -> Option<Stmt> {
        let magic = b"VA-BIN1!";
        let fail = |this: &mut Self, why: &str| {
            this.errors
                .push(format!("map load: '{}' is not a usable Level Editor file ({})", filename, why));
            None
        };
        if bytes.len() < magic.len() + 4 || &bytes[bytes.len() - magic.len()..] != magic {
            return fail(self, "no metadata");
        }
        let len_pos = bytes.len() - magic.len() - 4;
        let manifest_len = u32::from_le_bytes([
            bytes[len_pos],
            bytes[len_pos + 1],
            bytes[len_pos + 2],
            bytes[len_pos + 3],
        ]) as usize;
        if manifest_len > len_pos {
            return fail(self, "broken metadata");
        }
        let manifest = String::from_utf8_lossy(&bytes[len_pos - manifest_len..len_pos]).into_owned();
        let number = |key: &str| -> Option<u32> {
            let start = manifest.find(key)? + key.len();
            let digits: String = manifest[start..]
                .chars()
                .skip_while(|c| *c == ':' || c.is_whitespace())
                .take_while(|c| c.is_ascii_digit())
                .collect();
            digits.parse().ok()
        };
        let (Some(w), Some(h), Some(base_len)) =
            (number("\"w\""), number("\"h\""), number("\"baseLength\""))
        else {
            return fail(self, "missing size");
        };
        let cells: Vec<i64> = manifest
            .find("\"cells\":[")
            .and_then(|start| {
                let rest = &manifest[start + 9..];
                rest.find(']').map(|end| {
                    rest[..end]
                        .split(',')
                        .filter_map(|v| v.trim().parse::<i64>().ok())
                        .collect()
                })
            })
            .unwrap_or_default();
        let (cols, rows) = (w * 40, h * 25);
        if w == 0 || h == 0 || cols > 255 || rows > 255 {
            self.errors.push(format!(
                "map load: level '{}' is {}x{} cells; maps can be at most 255x255 (6 screens wide, 10 tall)",
                filename, cols, rows
            ));
            return None;
        }
        let screens = (base_len as usize).min(bytes.len()) / 2000;
        let (cols, rows) = (cols as usize, rows as usize);
        let mut chars = vec![0x20u8; cols * rows];
        let mut colors = vec![14u8; cols * rows];
        for slot in 0..(w * h) as usize {
            let Some(&screen) = cells.get(slot) else { continue };
            if screen < 0 || screen as usize >= screens {
                continue;
            }
            let src = screen as usize * 2000;
            let (ox, oy) = ((slot % w as usize) * 40, (slot / w as usize) * 25);
            for r in 0..25 {
                for c in 0..40 {
                    chars[(oy + r) * cols + ox + c] = bytes[src + r * 40 + c];
                    colors[(oy + r) * cols + ox + c] = bytes[src + 1000 + r * 40 + c] & 15;
                }
            }
        }
        let multicolor = manifest.contains("\"multicolor\":true");
        let color = |key: &str, default: u32| number(key).unwrap_or(default) as u8 & 15;
        Some(Stmt::MapLoad {
            width: cols as u8,
            height: rows as u8,
            flags: 1 | if multicolor { 2 } else { 0 },
            bg: [color("\"bgColor\"", 6), color("\"mc1Color\"", 5), color("\"mc2Color\"", 13)],
            chars,
            colors: Some(colors),
            address: None,
        })
    }

    fn parse_koala_file(&mut self, filename: &str) -> Option<Stmt> {
        let path = self
            .base_dir
            .as_ref()
            .map(|base| base.join(filename))
            .unwrap_or_else(|| std::path::PathBuf::from(filename));
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.errors.push(format!(
                    "koala load: cannot read '{}': {}",
                    path.display(),
                    error
                ));
                return None;
            }
        };
        let payload = match bytes.len() {
            10001 => bytes.as_slice(),
            10003 => {
                let load_addr = u16::from_le_bytes([bytes[0], bytes[1]]);
                if load_addr != 0x6000 {
                    self.errors.push(format!(
                        "koala load: '{}' has load address ${:04X}, expected $6000",
                        filename, load_addr
                    ));
                    return None;
                }
                &bytes[2..]
            }
            size => {
                self.errors.push(format!(
                    "koala load: '{}' has {} bytes, expected 10001 (raw) or 10003 (with load address)",
                    filename, size
                ));
                return None;
            }
        };
        Some(Stmt::KoalaLoad {
            bitmap: payload[..8000].to_vec(),
            screen: payload[8000..9000].to_vec(),
            colors: payload[9000..10000]
                .iter()
                .map(|value| value & 0x0F)
                .collect(),
            background: payload[10000] & 0x0F,
        })
    }

    fn peek(&self) -> &Token {
        self.token_at(self.pos)
    }

    fn peek2(&self) -> &Token {
        self.token_at(self.pos + 1)
    }

    /// The token at `i` as the grammar sees it: the closers `end sub|function`,
    /// `end if|select` and `wend` are `End`; in a QBasic routine a bare `end`
    /// alone on its line is `EndProgramMark`.
    fn token_at(&self, i: usize) -> &Token {
        match self.tokens.get(i) {
            Some(Token::EndRoutine | Token::EndBlock) => &Token::End,
            Some(Token::End)
                if self.qb_routine
                    && (i == 0 || self.tokens[i - 1] == Token::Newline)
                    && matches!(self.tokens.get(i + 1), None | Some(Token::Newline | Token::Eof)) =>
            {
                &Token::EndProgramMark
            }
            t => t.unwrap_or(&Token::Eof),
        }
    }

    fn advance(&mut self) -> Token {
        let t = self.token_at(self.pos).clone();
        self.pos += 1;
        if matches!(t, Token::Newline) {
            self.line += 1;
        } else if let Token::AsmSource(_, n) = &t {
            self.line += n; // count newlines inside asm { } blocks
        }
        t
    }

    fn skip_newlines(&mut self) {
        loop {
            match self.peek() {
                Token::Newline | Token::Colon | Token::Semicolon => {
                    self.advance();
                }
                _ => break,
            }
        }
    }

    fn expect_newline(&mut self) {
        loop {
            match self.peek() {
                Token::Newline => {
                    self.advance();
                }
                _ => break,
            }
        }
    }

    fn parse_param_list(&mut self) -> Vec<(String, Option<VarType>)> {
        let mut params = vec![];
        if self.peek() == &Token::LParen {
            self.advance(); // (
            while !matches!(self.peek(), Token::RParen | Token::Eof) {
                if let Token::Ident(p) = self.peek().clone() {
                    self.advance();
                    // `p: TName` / `p AS TName`: a struct parameter — a word with
                    // the address of the element passed (`hit(enemies[i])`)
                    let struct_type = match (self.peek(), self.peek2()) {
                        (Token::Colon, Token::Ident(t)) if self.struct_layouts.contains_key(t) => Some(t.clone()),
                        (Token::Ident(a), Token::Ident(t)) if a == "as" && self.struct_layouts.contains_key(t) => {
                            Some(t.clone())
                        }
                        _ => None,
                    };
                    if let Some(t) = struct_type {
                        self.advance();
                        self.advance();
                        self.pending_struct_params.push((p.clone(), t));
                        params.push((p, Some(VarType::Word)));
                        if self.peek() == &Token::Comma {
                            self.advance();
                        }
                        continue;
                    }
                    let ptype = self.parse_type_annotation(&format!("parameter '{p}'"));
                    if self.explicit_types && ptype.is_none() && !p.ends_with('$') {
                        self.errors.push(format!(
                            "line {}: 'explicit' mode: parameter '{}' has no type — use '{}: int|word|float|string'",
                            self.line, p, p
                        ));
                    }
                    let ptype = ptype
                        .or_else(|| p.ends_with('$').then_some(VarType::Str))
                        .or_else(|| self.wide_default.then_some(VarType::Int16));
                    if let Some(t) = &ptype {
                        self.var_types.insert(p.clone(), t.clone());
                    }
                    params.push((p, ptype));
                } else {
                    if self.peek() != &Token::Newline {
                        self.syntax_error(format!("expected a parameter name, got {}", self.found()));
                    }
                    self.advance();
                }
                if self.peek() == &Token::Comma {
                    self.advance();
                }
            }
            if self.peek() == &Token::RParen {
                self.advance();
            } else {
                self.syntax_error("missing ')'");
            }
        }
        params
    }

    /// Next token is the context word `as` (`dim x as …`, `(p as …)`, `) as …`).
    fn peek_is_as(&self) -> bool {
        matches!(self.peek(), Token::Ident(a) if a == "as")
    }

    /// Is the `:` here followed by a type (`var x: byte`), not by a statement (`var x : print x`)?
    fn colon_starts_type(&self) -> bool {
        if self.peek() != &Token::Colon {
            return false;
        }
        let after = self.token_at(self.pos + 2);
        match self.peek2() {
            Token::Int | Token::Float | Token::Str | Token::Word => after != &Token::LParen,
            Token::Ident(n) => {
                is_type_name(n)
                    || self.types.contains_key(n)
                    || (matches!(after, Token::Newline | Token::Eof | Token::Assign | Token::Comma)
                        && !self.is_declared(n)
                        && !self.sub_names.contains(n)
                        && !self.fn_names.contains(n)
                        && !self.fn_result.as_ref().is_some_and(|(f, ..)| f == n)
                        && !is_plain_statement(n))
            }
            _ => false,
        }
    }

    /// Optional `: type` / `as type` after a variable, parameter or `fn` head;
    /// `what` names it in the error message.
    fn parse_type_annotation(&mut self, what: &str) -> Option<VarType> {
        if self.peek() != &Token::Colon && !self.peek_is_as() {
            return None;
        }
        self.advance(); // ':' or 'as'
        match self.parse_type_name() {
            Ok(vt) => {
                if !what.starts_with("variable") && self.str_len.take().is_some() {
                    self.syntax_error(format!("{what}: only variables and arrays have a length (string * n)"));
                }
                Some(vt)
            }
            Err(msg) => {
                self.syntax_error(format!("{what}: {msg}"));
                if matches!(self.peek(), Token::Ident(_)) {
                    self.advance();
                }
                None
            }
        }
    }

    /// Type name after `:` / `as`: byte/int → int, integer → signed 16-bit, word → word,
    /// single/double → 5-byte real, float → Q8.8, string → string. Consumes it on success.
    fn parse_type_name(&mut self) -> Result<VarType, String> {
        let vt = match self.peek().clone() {
            Token::Int => VarType::Int,
            Token::Word => VarType::Word,
            Token::Float => VarType::Float,
            Token::Str => VarType::Str,
            Token::Ident(tn) => match tn.as_str() {
                "byte" | "bool" | "boolean" => VarType::Int,
                "integer" => VarType::Int16, // signed 16-bit (QBasic INTEGER)
                "single" | "double" => VarType::Real,
                "long" => {
                    return Err(
                        "'as long' (32-bit) is not supported — use 'as integer' (16-bit word)".into(),
                    )
                }
                _ if self.types.contains_key(&tn) => {
                    return Err(format!("'{tn}' is a struct type: only variables, arrays and parameters can have it"))
                }
                _ => {
                    return Err(format!(
                        "unknown type '{}' — use byte|bool|integer|word|single|double|string",
                        tn
                    ))
                }
            },
            _ => return Err("expected a type name".into()),
        };
        self.advance();
        self.str_len = None;
        if vt == VarType::Str && self.peek() == &Token::Star {
            self.advance();
            match fold_int_const(self.parse_primary()) {
                Expr::Number(n @ 1..=254) => self.str_len = Some(n as u8),
                _ => return Err("'string * n' needs a constant length of 1 to 254".into()),
            }
        }
        Ok(vt)
    }

    /// `print using "fmt"; a, b; …` — the format is split at compile time and
    /// lowered to plain prints (text, string fields) and `PrintUsingNum`.
    /// Values cycle through the fields; after the last one the text up to the
    /// next field is printed. A trailing `;` / `,` keeps the cursor on the line.
    fn parse_print_using(&mut self) -> Option<Stmt> {
        self.advance(); // 'using'
        let fmt = match self.advance() {
            Token::StringLit(s) => s,
            _ => {
                self.errors.push(format!("line {}: PRINT USING needs a literal format string", self.line));
                return None;
            }
        };
        let pieces = match parse_using_format(&fmt) {
            Ok(p) => p,
            Err(e) => {
                self.errors.push(format!("line {}: {e}", self.line));
                return None;
            }
        };
        if matches!(self.peek(), Token::Semicolon | Token::Comma) {
            self.advance();
        }
        let end = |t: &Token| matches!(t, Token::Newline | Token::Eof | Token::Colon);
        let mut values = vec![];
        let mut no_newline = false;
        while !end(self.peek()) {
            values.push(self.parse_expr());
            let sep = self.peek() == &Token::Comma
                || (self.peek() == &Token::Semicolon && self.semicolon_continues_print());
            if sep || self.peek() == &Token::Semicolon {
                self.advance();
                if sep && !end(self.peek()) {
                    continue;
                }
                no_newline = true;
            }
            break;
        }
        self.expect_newline();
        let n = pieces.len();
        if !values.is_empty() && pieces.iter().all(|p| matches!(p, UsingPiece::Text(_))) {
            self.errors.push(format!("line {}: PRINT USING: the format has no field", self.line));
            return None;
        }
        let text = |t: &str| Stmt::Print { args: vec![Expr::StringLit(t.to_string())], no_newline: true };
        let mut stmts = vec![];
        let mut k = 0;
        for v in values {
            while let UsingPiece::Text(t) = &pieces[k % n] {
                stmts.push(text(t));
                k += 1;
            }
            stmts.push(match pieces[k % n] {
                UsingPiece::Num(width, decimals, flags) => Stmt::PrintUsingNum { expr: v, width, decimals, flags },
                UsingPiece::Str(0) => Stmt::Print { args: vec![v], no_newline: true },
                UsingPiece::Str(w) => {
                    // left$(v + "<w spaces>", w): cut or padded to the field
                    let padded = Expr::BinOp(Box::new(v), BinOp::Add, Box::new(Expr::StringLit(" ".repeat(w as usize))));
                    Stmt::Print {
                        args: vec![Expr::FnCall("left$".into(), vec![padded, Expr::Number(w as i16)])],
                        no_newline: true,
                    }
                }
                UsingPiece::Text(_) => unreachable!(),
            });
            k += 1;
        }
        if k == 0 || k % n != 0 {
            let mut j = k % n;
            while j < n {
                let UsingPiece::Text(t) = &pieces[j] else { break };
                stmts.push(text(t));
                j += 1;
            }
        }
        if !no_newline || stmts.is_empty() {
            stmts.push(Stmt::Print { args: vec![], no_newline });
        }
        // one line-map entry per statement (parse_stmt pushed one)
        for _ in 1..stmts.len() {
            self.statement_lines.push(self.line);
        }
        Some(Stmt::Block(stmts))
    }

    /// Inside `print`: does the `;` at the current position separate two print
    /// items (`print "A"; x; "B"`) rather than end the statement (`print x; y = 1`)?
    /// A trailing `;` (end of line) is the no-newline modifier, not a separator.
    fn semicolon_continues_print(&self) -> bool {
        let at = |k: usize| self.tokens.get(self.pos + k).cloned().unwrap_or(Token::Eof);
        let next = at(1);
        let after = at(2);
        match next {
            Token::StringLit(_)
            | Token::Number(_)
            | Token::Addr(_)
            | Token::FixedLit(..)
            | Token::LParen
            | Token::Minus
            | Token::Not => true,
            Token::Ident(n) => {
                if (self.sub_names.contains(&n) || is_plain_statement(&n)) && !self.is_declared(&n) {
                    false // `print "x"; koszont "y"` — a sub call statement
                } else {
                    !matches!(
                        after,
                        Token::Assign
                            | Token::PlusEq
                            | Token::MinusEq
                            | Token::MulEq
                            | Token::DivEq
                    )
                }
            }
            // builtin functions: chr$(…), peek(…), dec(…), getch() …
            _ => after == Token::LParen,
        }
    }

    /// `dim name(u1 [, u2 …]) [as byte|integer]` — BASIC array: every bound is
    /// the **highest index**, so `dim t(2, 3)` is 3 × 4 elements (0..2, 0..3).
    /// Lowered to `var name = array(…)` / `array_word(…)`. Called with the name
    /// consumed and the current token on `(`.
    fn parse_dim_array(&mut self, name: String) -> Option<Stmt> {
        self.advance(); // (
        let mut dims: Vec<u16> = vec![];
        loop {
            match fold_int_const(self.parse_expr()) {
                Expr::Number(n) if n >= 0 => dims.push(n as u16 + 1),
                _ => {
                    return self.reject_stmt(&format!(
                        "'dim {}(…)': array bounds must be non-negative compile-time constants",
                        name
                    ))
                }
            }
            if self.peek() == &Token::Comma {
                self.advance();
                continue;
            }
            break;
        }
        if self.peek() != &Token::RParen {
            return self.reject_stmt(&format!("'dim {}(…)': expected ')'", name));
        }
        self.advance(); // )
        if let Some(tn) = self.take_struct_type() {
            if dims.len() > 1 {
                self.syntax_error(format!("'{name}': an array of structs has one dimension"));
            }
            let stmts = self.declare_struct(&name, &tn, Some(dims[0]));
            self.array_names.insert(name);
            if self.peek() == &Token::Comma {
                self.tokens[self.pos] = self.next_dim_keyword();
            }
            self.expect_newline();
            return Some(Stmt::Block(stmts));
        }
        self.str_len = None;
        let vtype = if self.peek_is_as() || self.colon_starts_type() {
            self.advance(); // as
            match self.parse_type_name() {
                Ok(VarType::Int) => VarType::Array,
                Ok(VarType::Word) => VarType::WordArray,
                Ok(VarType::Int16) => VarType::Int16Array,
                Ok(VarType::Float) => VarType::FloatArray,
                Ok(VarType::Real) => VarType::RealArray,
                Ok(VarType::Str) => VarType::StrArray,
                Ok(_) => VarType::Array,
                Err(msg) => return self.reject_stmt(&msg),
            }
        } else if name.ends_with('$') {
            VarType::StrArray
        } else {
            if self.explicit_types {
                self.errors.push(format!(
                    "line {}: 'explicit' mode: 'dim {}(…)' has no type — use 'as byte|integer'",
                    self.line, name
                ));
            }
            if self.wide_default { VarType::Int16Array } else { VarType::Array }
        };
        if let Some(n) = self.str_len.take() {
            self.str_lens.insert(name.clone(), n);
        }
        if self.peek() == &Token::Assign {
            return self.reject_stmt(&format!(
                "'dim {}(…)': arrays cannot have an initializer — use 'data {}: …'",
                name, name
            ));
        }
        let total: u32 = dims.iter().map(|&d| d as u32).product();
        let bytes = match vtype {
            VarType::Array => total,
            VarType::RealArray => total * 5,
            _ => total * 2, // all others: 2 bytes
        };
        if bytes > 0x3000 {
            return self.reject_stmt(&format!(
                "'dim {}(…)': {} bytes — all arrays together can use at most 12288 bytes ($A000-$CFFF)",
                name, bytes
            ));
        }
        if dims.len() > 1 {
            self.array_dims.insert(name.clone(), dims);
        }
        self.declared_vars.insert(name.clone());
        self.array_names.insert(name.clone());
        let elem = match vtype {
            VarType::WordArray => VarType::Word,
            VarType::Int16Array => VarType::Int16,
            VarType::FloatArray => VarType::Float,
            VarType::RealArray => VarType::Real,
            VarType::StrArray => VarType::Str,
            _ => VarType::Int,
        };
        self.array_elem_types.insert(name.clone(), elem);
        // `dim a(3) as byte, b as integer` — next declaration follows
        if self.peek() == &Token::Comma {
            self.tokens[self.pos] = self.next_dim_keyword();
        }
        self.expect_newline();
        Some(Stmt::VarDecl {
            name,
            vtype: Some(vtype),
            expr: Expr::Number(total as i16),
        })
    }

    /// QBasic-style array access `name(i, j)`: if `name` is an array and the
    /// current token is `(`, turn that `(` and its matching `)` into `[` `]`
    /// so the normal `name[i, j]` code path handles it.
    fn paren_index_to_brackets(&mut self, name: &str) {
        if self.peek() != &Token::LParen || !self.array_names.contains(name) {
            return;
        }
        let start = self.pos;
        let mut depth = 0i32;
        let mut k = start;
        while k < self.tokens.len() {
            match self.tokens[k] {
                Token::LParen => depth += 1,
                Token::RParen => {
                    depth -= 1;
                    if depth == 0 {
                        self.tokens[start] = Token::LBracket;
                        self.tokens[k] = Token::RBracket;
                        return;
                    }
                }
                Token::Newline | Token::Eof => return,
                _ => {}
            }
            k += 1;
        }
    }

    /// Record which subs/fns are called between token positions `from..to`
    /// (the body of `name`). An identifier counts as a call when it names a
    /// sub/fn, except `f = …` inside `f` itself (QBasic return-by-name) and the
    /// handler operand of `irq` / `nmi` / `cia_timer` (not a call).
    fn record_calls(&mut self, name: &str, from: usize, to: usize) {
        let mut callees = std::collections::BTreeSet::new();
        let to = to.min(self.tokens.len());
        for k in from..to {
            let Token::Ident(n) = &self.tokens[k] else { continue };
            if !(self.sub_names.contains(n) || self.fn_names.contains(n)) {
                continue;
            }
            if n == name && matches!(self.tokens.get(k + 1), Some(Token::Assign)) {
                continue;
            }
            if k > 0 && matches!(self.tokens[k - 1], Token::Irq | Token::Nmi | Token::CiaTimer) {
                continue;
            }
            callees.insert(n.clone());
        }
        self.call_graph.insert(name.to_string(), callees);
    }

    /// Which subs/fns each sub/fn may call (identifiers naming one in its body).
    pub fn call_graph(&self) -> std::collections::HashMap<String, std::collections::BTreeSet<String>> {
        self.call_graph.clone()
    }

    /// Routines installed as `irq` / `nmi` / `cia_timer` handlers.
    pub fn interrupt_handlers(&self) -> std::collections::BTreeSet<String> {
        let mut out = std::collections::BTreeSet::new();
        for k in 1..self.tokens.len() {
            if let (Token::Irq | Token::Nmi | Token::CiaTimer, Token::Ident(n)) = (&self.tokens[k - 1], &self.tokens[k]) {
                out.insert(n.clone());
            }
        }
        out
    }

    /// Subs/fns keep parameters and locals in fixed zero-page slots, so a
    /// (direct or indirect) recursive call overwrites the caller's values and
    /// returns wrong results. Report every call cycle as a compile error.
    pub fn check_recursion(&mut self) {
        if self.allow_recursion {
            return;
        }
        let mut reported: std::collections::BTreeSet<Vec<String>> = Default::default();
        let mut names: Vec<&String> = self.call_graph.keys().collect();
        names.sort();
        let mut errors = vec![];
        for start in names {
            // DFS for a path start → … → start
            let mut stack: Vec<(String, Vec<String>)> = vec![(start.clone(), vec![start.clone()])];
            let mut seen = std::collections::HashSet::new();
            while let Some((cur, path)) = stack.pop() {
                let Some(next) = self.call_graph.get(&cur) else { continue };
                for n in next {
                    if n == start {
                        let mut cycle = path.clone();
                        // canonical form: rotate so the smallest name is first
                        let min = cycle.iter().enumerate().min_by_key(|(_, s)| (*s).clone()).map(|(i, _)| i).unwrap_or(0);
                        cycle.rotate_left(min);
                        if reported.insert(cycle.clone()) {
                            let mut shown = cycle.clone();
                            shown.push(cycle[0].clone());
                            errors.push(format!(
                                "recursion is not supported: {} (parameters and local variables live in fixed zero-page slots — rewrite it as a loop)",
                                shown.join(" → ")
                            ));
                        }
                    } else if seen.insert(n.clone()) {
                        let mut p = path.clone();
                        p.push(n.clone());
                        stack.push((n.clone(), p));
                    }
                }
            }
        }
        self.errors.extend(errors);
    }

    /// Skip `:` / `;` statement separators (not newlines).
    fn skip_separators(&mut self) {
        while matches!(self.peek(), Token::Colon | Token::Semicolon) {
            self.advance();
        }
    }

    /// The condition of `if` / `while` / `until`.
    fn parse_condition(&mut self) -> Expr {
        self.parse_expr()
    }

    /// After `if <cond>`: `[then] body [elseif <cond> [then] body]… [else body] end`.
    /// Each `elseif` becomes a nested `if` in the else branch; the single
    /// closing `end` (`end if`) is consumed by the innermost one.
    fn parse_if_rest(&mut self, cond: Expr, line: usize) -> Stmt {
        if self.peek() == &Token::Then {
            self.advance();
        }
        self.skip_separators();
        // Statement on the THEN line: single-line IF (QBasic). It ends with the
        // line, or with an `end` on the same line (`if c then x = 1 end`), and
        // may have a same-line `else`.
        if !matches!(self.peek(), Token::Newline | Token::Eof) {
            let start_line = self.line;
            let same_line = |this: &mut Self| {
                let mut body = vec![];
                loop {
                    this.skip_separators();
                    if this.line != start_line
                        || matches!(this.peek(), Token::End | Token::Else | Token::ElseIf | Token::Eof | Token::Newline)
                    {
                        break;
                    }
                    if let Some(s) = this.parse_stmt() {
                        body.push(s);
                    }
                }
                body
            };
            let then_body = same_line(self);
            if self.line != start_line || matches!(self.peek(), Token::Newline | Token::Eof) {
                self.expect_newline();
                return Stmt::If(cond, then_body, None);
            }
            match self.peek() {
                Token::End => {
                    self.advance();
                    self.expect_newline();
                    return Stmt::If(cond, then_body, None);
                }
                Token::Else => {
                    self.advance();
                    let else_body = same_line(self);
                    if self.line == start_line && self.peek() == &Token::End {
                        self.advance();
                    }
                    self.expect_newline();
                    return Stmt::If(cond, then_body, Some(else_body));
                }
                _ => {
                    // `elseif` after a same-line statement: continue as a block if
                    let c = {
                        self.advance();
                        self.statement_lines.push(self.line);
                        self.parse_condition()
                    };
                    let nested = self.parse_if_rest(c, line);
                    return Stmt::If(cond, then_body, Some(vec![nested]));
                }
            }
        }
        self.expect_newline();
        let mut then_body = vec![];
        loop {
            self.skip_newlines();
            if matches!(self.peek(), Token::End | Token::Else | Token::ElseIf | Token::Eof) {
                break;
            }
            if let Some(s) = self.parse_stmt() {
                then_body.push(s);
            }
        }
        if self.peek() == &Token::ElseIf {
            self.advance();
            // the nested `if` is one more statement for codegen's line map
            self.statement_lines.push(self.line);
            let c = self.parse_condition();
            let nested = self.parse_if_rest(c, line);
            return Stmt::If(cond, then_body, Some(vec![nested]));
        }
        let mut else_body = None;
        if self.peek() == &Token::Else {
            self.advance();
            self.expect_newline();
            let mut eb = vec![];
            loop {
                self.skip_newlines();
                if matches!(self.peek(), Token::End | Token::Eof) {
                    break;
                }
                if let Some(s) = self.parse_stmt() {
                    eb.push(s);
                }
            }
            else_body = Some(eb);
        }
        self.check_closed("if", "end", line);
        if self.peek() == &Token::End {
            self.advance();
        }
        self.expect_newline();
        Stmt::If(cond, then_body, else_body)
    }

    /// `do [while|until c] … loop [while|until c]` (QBasic). Inside a `do`
    /// body a `loop` that ends the line (or is followed by while/until)
    /// closes the `do`; `loop N … end` / `loop i = …` still start loops.
    fn parse_do_loop(&mut self) -> Option<Stmt> {
        let pre = match self.peek() {
            Token::While | Token::Until => {
                let is_while = self.peek() == &Token::While;
                self.advance();
                Some((is_while, self.parse_condition()))
            }
            _ => None,
        };
        self.expect_newline();
        self.loop_depth += 1;
        let mut body = vec![];
        loop {
            self.skip_newlines();
            if self.peek() == &Token::Eof {
                self.errors.push(format!("line {}: 'do' without 'loop'", self.line));
                break;
            }
            if self.peek() == &Token::Loop
                && matches!(
                    self.peek2(),
                    Token::Newline
                        | Token::Eof
                        | Token::While
                        | Token::Until
                        | Token::Colon
                        | Token::Semicolon
                )
            {
                break;
            }
            if let Some(s) = self.parse_stmt() {
                body.push(s);
            }
        }
        self.loop_depth -= 1;
        if self.peek() == &Token::Loop {
            self.advance();
        }
        let post = match self.peek() {
            Token::While | Token::Until => {
                let is_while = self.peek() == &Token::While;
                self.advance();
                Some((is_while, self.parse_condition()))
            }
            _ => None,
        };
        self.expect_newline();
        let not = |e: Expr| Expr::Not(Box::new(e));
        Some(match (pre, post) {
            (Some(_), Some(_)) => {
                self.errors.push(format!(
                    "line {}: 'do' loop with a condition at both ends",
                    self.line
                ));
                Stmt::Loop(0, body)
            }
            (Some((true, c)), None) => Stmt::WhileLoop(c, body),
            (Some((false, c)), None) => Stmt::WhileLoop(not(c), body),
            (None, Some((false, c))) => Stmt::RepeatLoop(body, c),
            (None, Some((true, c))) => Stmt::RepeatLoop(body, not(c)),
            (None, None) => Stmt::Loop(0, body),
        })
    }

    /// `select [case] <expr>` with `case a, b`, `case lo to hi`, `case is > n` and
    /// `case else` / `else`. Plain `select` with one value per case is a
    /// `Stmt::Select`; everything else is lowered to a hidden selector variable plus an
    /// `if` / `elseif` chain.
    fn parse_select(&mut self, qbasic: bool, line: usize) -> Option<Stmt> {
        let sel_expr = self.parse_expr();
        self.expect_newline();
        self.select_depth += 1;
        let sel = format!("select__{}", self.select_depth);
        let sel_var = || Box::new(Expr::Var(sel.clone()));
        // (condition over the hidden variable, the value of a plain `case v`, body)
        let mut arms: Vec<(Expr, Option<Expr>, Vec<Stmt>)> = vec![];
        let mut else_body: Option<Vec<Stmt>> = None;
        // where each arm's `if` goes in the line map
        let mut arm_lines: Vec<(usize, usize)> = vec![];
        loop {
            self.skip_newlines();
            let is_else = self.peek() == &Token::Else || (self.peek() == &Token::Case && self.peek2() == &Token::Else);
            match self.peek().clone() {
                _ if is_else => {
                    if self.advance() == Token::Case {
                        self.advance();
                    }
                    else_body = Some(self.parse_select_body());
                }
                Token::Case => {
                    self.advance();
                    let mut cond: Option<Expr> = None;
                    let mut plain: Option<Expr> = None;
                    loop {
                        let test = if matches!(self.peek(), Token::Ident(w) if w == "is") {
                            self.advance();
                            let op = match self.advance() {
                                Token::Eq | Token::Assign => BinOp::Eq,
                                Token::NotEq => BinOp::NotEq,
                                Token::Lt => BinOp::Lt,
                                Token::Gt => BinOp::Gt,
                                Token::LtEq => BinOp::LtEq,
                                Token::GtEq => BinOp::GtEq,
                                t => {
                                    self.errors.push(format!(
                                        "line {}: 'case is' needs a comparison, got {}",
                                        self.line,
                                        token_label(&t)
                                    ));
                                    BinOp::Eq
                                }
                            };
                            let v = self.parse_expr();
                            Expr::BinOp(sel_var(), op, Box::new(v))
                        } else {
                            let lo = self.parse_expr();
                            if self.peek() == &Token::To {
                                self.advance();
                                let hi = self.parse_expr();
                                Expr::BinOp(
                                    Box::new(Expr::BinOp(sel_var(), BinOp::GtEq, Box::new(lo))),
                                    BinOp::And,
                                    Box::new(Expr::BinOp(sel_var(), BinOp::LtEq, Box::new(hi))),
                                )
                            } else {
                                if cond.is_none() {
                                    plain = Some(lo.clone());
                                }
                                Expr::BinOp(sel_var(), BinOp::Eq, Box::new(lo))
                            }
                        };
                        cond = Some(match cond {
                            None => test,
                            Some(c) => {
                                plain = None;
                                Expr::BinOp(Box::new(c), BinOp::Or, Box::new(test))
                            }
                        });
                        if self.peek() == &Token::Comma {
                            self.advance();
                            continue;
                        }
                        break;
                    }
                    arm_lines.push((self.statement_lines.len(), self.line));
                    let body = self.parse_select_body();
                    arms.push((cond.unwrap_or(Expr::Number(0)), plain, body));
                }
                Token::End => {
                    self.advance();
                    break;
                }
                Token::Eof => {
                    let (what, closer) = if qbasic { ("select case", "end select") } else { ("select", "end") };
                    self.check_closed(what, closer, line);
                    break;
                }
                _ => {
                    self.syntax_error(format!("select: expected 'case', 'else' or 'end', got {}", self.found()));
                    self.skip_line();
                }
            }
        }
        self.expect_newline();
        self.select_depth -= 1;
        // `Stmt::Select` compares bytes: strings and 16-bit values take the chain, too
        let bytes_only = |e: &Expr| !self.is_string_value(e) && !matches!(e, Expr::Number(n) if !(0..=255).contains(n));
        if !qbasic && bytes_only(&sel_expr) && arms.iter().all(|(_, plain, _)| plain.as_ref().is_some_and(bytes_only)) {
            let cases = arms.into_iter().map(|(_, v, body)| (v.unwrap(), body)).collect();
            return Some(Stmt::Select { expr: sel_expr, cases, else_body });
        }
        self.declared_vars.insert(sel.clone());
        // each arm becomes an `if` statement (line map entry)
        for (at, line) in arm_lines.into_iter().rev() {
            self.statement_lines.insert(at, line);
        }
        // build the chain from the last arm backwards
        let mut tail = else_body;
        for (cond, _, body) in arms.into_iter().rev() {
            tail = Some(vec![Stmt::If(cond, body, tail)]);
        }
        let mut stmts = vec![Stmt::VarDecl { name: sel, vtype: None, expr: sel_expr }];
        if let Some(t) = tail {
            stmts.extend(t);
        }
        Some(Stmt::Block(stmts))
    }

    /// What a `,` between two declarations stands for: `t = array(4)` is a `var` form.
    fn next_dim_keyword(&self) -> Token {
        let array = matches!(self.token_at(self.pos + 3), Token::Array | Token::ArrayWord);
        if array { Token::Var } else { Token::Dim }
    }

    /// An item of `print`. A constant above 32767 on its own is printed as it was written:
    /// integer constants are 16-bit patterns, and `50000` came out as -15536.
    fn parse_print_item(&mut self) -> Expr {
        let alone = matches!(
            self.peek2(),
            Token::Semicolon | Token::Comma | Token::Newline | Token::Colon | Token::Eof | Token::End | Token::Else
        );
        let wide = match self.peek() {
            Token::Addr(v) if alone => Some(*v),
            Token::Ident(n) if alone && self.value_consts.contains_key(n) => self.consts.get(n).map(|v| *v as u16),
            _ => None,
        };
        let Some(v) = wide else { return self.parse_expr() };
        self.advance();
        Expr::StringLit(if self.basic_print { format!(" {v} ") } else { v.to_string() })
    }

    /// `dim name [, name …] [as type] [= expr] [, name as type …]`
    ///
    /// BASIC-style typed declaration, lowered to the same `Stmt::VarDecl` as
    /// `var name: type = expr`. Type names (`as` is a context keyword, so it
    /// stays usable as an identifier elsewhere):
    ///
    /// | `as …`                     | UB type  |
    /// |----------------------------|----------|
    /// | `byte`, `int`              | `int`    (8-bit)  |
    /// | `integer`, `word`          | `word`   (16-bit) |
    /// | `single`, `double`, `float`| `float`  (Q8.8)   |
    /// | `string`                   | `string` |
    ///
    /// Without an initializer numbers start at 0 and strings at `""`.
    /// `dim a, b as integer` gives both names the type (VB.NET semantics).
    /// One `dim` yields one statement; extra names are handled by splicing
    /// synthetic `dim` tokens back into the stream, so every enclosing block
    /// parser sees them as ordinary follow-up statements.
    fn parse_dim(&mut self) -> Option<Stmt> {
        self.advance(); // 'dim'
        let mut names: Vec<String> = vec![];
        loop {
            match self.peek().clone() {
                Token::Ident(n) if n != "as" => {
                    self.advance();
                    if self.peek() == &Token::LParen {
                        if !names.is_empty() {
                            return self.reject_stmt(&format!(
                                "'dim …, {}(…)': give an array its own 'as' — 'dim a as integer, {}(…) as integer'",
                                n, n
                            ));
                        }
                        return self.parse_dim_array(n);
                    }
                    self.declared_vars.insert(n.clone());
                    names.push(n);
                }
                _ => return self.reject_stmt("expected variable name after 'dim'"),
            }
            if self.peek() == &Token::Comma {
                // `name$` has its own type: it does not share an `as` with a plain name
                let own_type = |n: &str| n.ends_with('$');
                let last = names.last().is_some_and(|n| own_type(n));
                let next = matches!(self.peek2(), Token::Ident(n) if own_type(n));
                let after = self.token_at(self.pos + 2);
                // `dim a, b = 5`: the value is b's
                if last != next || (last && after == &Token::LParen) || after == &Token::Assign {
                    break;
                }
                self.advance();
                continue;
            }
            break;
        }

        // `dim p as TName` / `dim p, q as TName`
        if let Some(tn) = self.take_struct_type() {
            let mut stmts = vec![];
            for (k, n) in names.iter().enumerate() {
                if k > 0 {
                    self.statement_lines.push(self.line);
                }
                stmts.extend(self.declare_struct(n, &tn, None));
            }
            if names.len() == 1 && self.peek() == &Token::Assign {
                self.advance();
                let dst = self.whole_struct(&Target::Var(names[0].clone()))?;
                self.statement_lines.push(self.line);
                stmts.extend(self.parse_struct_copy(dst));
            }
            if self.peek() == &Token::Comma {
                self.tokens[self.pos] = self.next_dim_keyword();
            }
            self.expect_newline();
            return Some(Stmt::Block(stmts));
        }

        // Optional `as <type>`
        let mut type_tok: Option<Token> = None;
        let vtype = if self.peek_is_as() || self.colon_starts_type() {
            self.advance(); // 'as' or ':'
            let t = self.peek().clone();
            match self.parse_type_name() {
                Ok(vt) => {
                    type_tok = Some(t);
                    Some(vt)
                }
                Err(msg) => return self.reject_stmt(&msg),
            }
        } else if names[0].ends_with('$') {
            Some(VarType::Str)
        } else {
            None
        };
        let str_len = self.str_len.take();
        for n in &names {
            if let Some(t) = &vtype {
                self.var_types.insert(n.clone(), t.clone());
            }
            if let Some(len) = str_len {
                self.str_lens.insert(n.clone(), len);
            }
        }
        let value_at = self.pos;

        // Optional `= expr` (only for a single name)
        let expr = if self.peek() == &Token::Assign {
            if names.len() > 1 {
                return self.reject_stmt(&format!(
                    "'dim {}': only a single variable can be initialized in a 'dim' list",
                    names.join(", ")
                ));
            }
            self.advance();
            self.parse_expr()
        } else if vtype == Some(VarType::Str) {
            Expr::StringLit(String::new())
        } else {
            Expr::Number(0)
        };

        if self.explicit_types && vtype.is_none() {
            self.errors.push(format!(
                "line {}: 'explicit' mode: 'dim {}' has no type — use 'dim {} as byte|integer|single|double|string'",
                self.line, names[0], names[0]
            ));
        }

        let vtype = vtype.or_else(|| self.default_type(&expr, value_at));
        if let Some(t) = &vtype {
            self.var_types.insert(names[0].clone(), t.clone());
        }
        // `dim a as integer, b as string` — turn the trailing comma into a
        // `dim` so the rest parses as the next statement.
        if self.peek() == &Token::Comma {
            self.tokens[self.pos] = self.next_dim_keyword();
        }
        // `dim a, b, c as integer` — re-emit `dim b as integer dim c as integer`.
        let mut extra: Vec<Token> = vec![];
        for n in names.iter().skip(1) {
            extra.push(Token::Dim);
            extra.push(Token::Ident(n.clone()));
            if let Some(t) = &type_tok {
                extra.push(Token::Ident("as".into()));
                extra.push(t.clone());
                if let Some(len) = str_len {
                    extra.extend([Token::Star, Token::Number(len as i16)]);
                }
            }
        }
        if !extra.is_empty() {
            let at = self.pos.min(self.tokens.len());
            self.tokens.splice(at..at, extra);
        }

        self.expect_newline();
        Some(Stmt::VarDecl {
            name: names.swap_remove(0),
            vtype,
            expr,
        })
    }

    /// The struct type after `:` / `as`, consumed.
    fn take_struct_type(&mut self) -> Option<String> {
        let tn = match (self.peek(), self.peek2()) {
            (Token::Colon, Token::Ident(t)) => t,
            (Token::Ident(a), Token::Ident(t)) if a == "as" => t,
            _ => return None,
        };
        if !self.types.contains_key(tn) {
            return None;
        }
        let tn = tn.clone();
        self.advance();
        self.advance();
        Some(tn)
    }

    /// `name` is a struct variable (not hidden by a parameter).
    fn is_struct_scalar(&self, name: &str) -> bool {
        self.struct_scalars.contains(name) && !self.params.contains(name)
    }

    /// The statements of a struct variable (`count` = `None`) or array: `count` elements
    /// of type `tn` with the defaults of the type.
    fn declare_struct(&mut self, name: &str, tn: &str, count: Option<u16>) -> Vec<Stmt> {
        let elem_size = self.struct_elem_size(tn);
        let image: Vec<u8> = self
            .struct_layouts
            .get(tn)
            .map(|fs| fs.iter().flat_map(|f| f.image.clone()).collect())
            .unwrap_or_default();
        self.array_types.insert(name.to_string(), tn.to_string());
        if count.is_none() {
            self.struct_scalars.insert(name.to_string());
        } else {
            self.struct_scalars.remove(name);
        }
        let n = count.unwrap_or(1);
        let total = n as u32 * elem_size as u32;
        if total > 0x3000 {
            self.syntax_error(format!(
                "'{name}': {total} bytes — all arrays together can use at most 12288 bytes ($A000-$CFFF)"
            ));
        }
        let mut stmts = vec![Stmt::VarDecl {
            name: name.to_string(),
            vtype: Some(VarType::Array),
            expr: Expr::Number(total as i16),
        }];
        if count.is_none() && (self.in_routine || self.loop_depth > 0) {
            // starts afresh each time, like any other variable
            let addr = Expr::StructAddr { arr: name.to_string(), idx: Box::new(Expr::Number(0)), elem_size };
            stmts.push(Stmt::Fill { addr: addr.clone(), len: Expr::Number(elem_size as i16), val: Expr::Number(0) });
            for (k, &b) in image.iter().enumerate().filter(|(_, b)| **b != 0) {
                let at = Expr::BinOp(Box::new(addr.clone()), BinOp::Add, Box::new(Expr::Number(k as i16)));
                stmts.push(Stmt::Poke(at, Expr::Number(b as i16)));
            }
        } else if image.iter().any(|&b| b != 0) {
            // field defaults: the array's initial contents (`data name:`)
            let values = (0..n).flat_map(|_| image.iter().map(|&b| Expr::Number(b as i16))).collect();
            stmts.push(Stmt::ArrayData(name.to_string(), values));
        }
        for _ in 1..stmts.len() {
            self.statement_lines.push(self.line);
        }
        stmts
    }

    fn struct_word(&self, name: &str) -> &'static str {
        if self.struct_vars.contains_key(name) {
            "struct parameter"
        } else if self.is_struct_scalar(name) {
            "struct"
        } else {
            "struct-array"
        }
    }

    /// The struct type of a whole struct value: `p`, `t[i]`, a struct parameter.
    fn struct_type_of(&self, e: &Expr) -> Option<String> {
        match e {
            Expr::StructAddr { arr, .. } => self.array_types.get(arr).cloned(),
            Expr::Var(n) => self.struct_vars.get(n).cloned(),
            _ => None,
        }
    }

    /// `p = q`, `t[i] = p`: copy all fields (current token on the value).
    fn parse_struct_copy(&mut self, dst: Expr) -> Option<Stmt> {
        let tn = self.struct_type_of(&dst)?;
        let src = self.parse_expr();
        match self.struct_type_of(&src) {
            Some(t) if t == tn => {}
            Some(t) => self.syntax_error(format!("a '{t}' cannot be stored in a '{tn}'")),
            None => self.syntax_error(format!("expected a '{tn}' to copy (single fields: name.field = …)")),
        }
        Some(Stmt::Memcopy { src, dst, len: Expr::Number(self.struct_elem_size(&tn) as i16) })
    }

    /// `name` as the destination of a struct copy.
    fn whole_struct(&self, target: &Target) -> Option<Expr> {
        let (arr, idx) = match target {
            Target::Var(n) if self.struct_vars.contains_key(n) => return Some(Expr::Var(n.clone())),
            Target::Var(n) if self.is_struct_scalar(n) => (n, Expr::Number(0)),
            Target::Element(a, i) if !self.params.contains(a) => (a, i.clone()),
            _ => return None,
        };
        let elem_size = self.struct_elem_size(self.array_types.get(arr)?);
        Some(Expr::StructAddr { arr: arr.clone(), idx: Box::new(idx), elem_size })
    }

    /// Everything in `e` is a whole number of at most 16 bits with a sign, as far as the
    /// types tell (`option integer`).
    fn is_integer_value(&self, e: &Expr) -> bool {
        match e {
            Expr::Number(_) | Expr::Getch | Expr::Inkey | Expr::Waitkey | Expr::Joy(_) | Expr::Rnd | Expr::RndN(_)
            | Expr::Peek(_) | Expr::Asc(_) | Expr::StrLen(_) | Expr::Val(_) | Expr::FixedToInt(_) | Expr::Sin(_)
            | Expr::Cos(_) | Expr::Turbo | Expr::ReuPresent | Expr::MouseY | Expr::MouseBtn | Expr::SpriteHit
            | Expr::SpriteBgHit | Expr::MapTile(..) | Expr::MapColor(..) | Expr::BoxHit(_) => true,
            Expr::Var(n) => matches!(self.var_types.get(n), Some(VarType::Int | VarType::Int16)),
            Expr::ArrayGet(n, _) => {
                matches!(self.array_elem_types.get(n), Some(VarType::Int | VarType::Int16))
                    || self.var_types.get(n) == Some(&VarType::Str)
            }
            Expr::StructGet { field_kind, .. } => {
                matches!(field_kind, super::ast::FieldKind::Int | super::ast::FieldKind::Integer)
            }
            Expr::BinOp(_, BinOp::Pow, _) => false,
            Expr::BinOp(l, _, r) | Expr::Min(l, r) | Expr::Max(l, r) => {
                self.is_integer_value(l) && self.is_integer_value(r)
            }
            Expr::Not(a) | Expr::Abs(a) | Expr::Sgn(a) => self.is_integer_value(a),
            Expr::Clamp(a, b, c) => [a, b, c].iter().all(|e| self.is_integer_value(e)),
            Expr::FnCall(n, _) => self.fn_gives_integer(n),
            _ => false,
        }
    }

    /// `fn name(…)` has no result type, or a byte / integer one, and gives no string.
    fn fn_gives_integer(&self, name: &str) -> bool {
        if self.str_fns.contains(name) {
            return false;
        }
        let Some(at) = self.tokens.windows(2).position(|w| w[0] == Token::Fn && matches!(&w[1], Token::Ident(n) if n == name)) else {
            return name == "instr";
        };
        let line = self.tokens[at..].iter().position(|t| t == &Token::Newline).map_or(&self.tokens[at..], |n| &self.tokens[at..at + n]);
        let after = line.iter().rposition(|t| t == &Token::RParen).map_or(&line[2..], |k| &line[k + 1..]);
        match after {
            [Token::Colon, t, ..] => t == &Token::Int || matches!(t, Token::Ident(n) if matches!(n.as_str(), "byte" | "bool" | "boolean" | "integer")),
            [Token::Ident(a), t, ..] if a == "as" => {
                t == &Token::Int || matches!(t, Token::Ident(n) if matches!(n.as_str(), "byte" | "bool" | "boolean" | "integer"))
            }
            _ => true,
        }
    }

    /// The type of `var name = expr` without one: 16 bits under `option integer`.
    /// `from`: first token of the value (`$D020` stays an address: a `word`).
    fn default_type(&self, expr: &Expr, from: usize) -> Option<VarType> {
        let address = self.tokens[from.min(self.pos)..self.pos].iter().any(|t| matches!(t, Token::Addr(_)));
        (self.wide_default && !address && self.is_integer_value(expr)).then_some(VarType::Int16)
    }

    /// Report a syntax error, once per source line.
    fn syntax_error(&mut self, message: impl std::fmt::Display) {
        if self.syntax_error_line != Some(self.line) {
            self.syntax_error_line = Some(self.line);
            self.errors.push(format!("line {}: {}", self.line, message));
        }
    }

    /// The `,` between two operands.
    fn expect_comma(&mut self) {
        if self.peek() == &Token::Comma {
            self.advance();
        } else if !self.at_stmt_end() {
            // (a missing operand is reported by the expression parser)
            self.syntax_error(format!("expected ',', got {}", self.found()));
        }
    }

    /// The next token as an error message names it.
    fn found(&self) -> String {
        match self.peek() {
            Token::Newline => "the end of the line".into(),
            Token::Eof => "the end of the file".into(),
            t => token_label(t),
        }
    }

    /// No operand can follow: the statement ends here.
    fn at_stmt_end(&self) -> bool {
        matches!(
            self.peek(),
            Token::Newline
                | Token::Eof
                | Token::Colon
                | Token::Semicolon
                | Token::End
                | Token::Else
                | Token::ElseIf
        )
    }

    /// End of a declaration: `, name …` starts the next one of the same kind.
    fn end_declaration(&mut self, keyword: Token) {
        if self.peek() == &Token::Comma {
            self.tokens[self.pos] = keyword;
        } else {
            self.expect_newline();
        }
    }

    /// A variable a statement stores into has to be declared.
    fn check_declared(&mut self, name: &str) {
        if !self.is_declared(name) {
            self.errors.push(format!(
                "line {}: variable '{}' is not declared (use 'var {}' first)",
                self.line, name, name
            ));
        }
    }

    /// The rest of a store target after its name: `[i]`, `(i)`, `[i].field`, `.field`.
    fn parse_target(&mut self, name: String) -> Option<Target> {
        self.paren_index_to_brackets(&name);
        let idx = if self.peek() == &Token::Dot && self.struct_vars.contains_key(&name) {
            Expr::Var(name.clone())
        } else if self.peek() == &Token::Dot && self.is_struct_scalar(&name) {
            Expr::Number(0)
        } else if self.peek() == &LBracket {
            self.advance();
            let indices = self.parse_index_exprs();
            if self.peek() != &Token::Dot || !self.array_types.contains_key(&name) {
                self.note_index(&name);
                let idx = self.fold_flat_index(&name, indices);
                return Some(Target::Element(name, idx));
            }
            // struct arrays have one subscript
            indices.into_iter().next().unwrap_or(Expr::Number(0))
        } else {
            return Some(Target::Var(name));
        };
        self.advance(); // .
        let Token::Ident(first) = self.advance() else {
            self.reject_stmt("expected field name after '.'");
            return None;
        };
        let field = self.read_field_chain(first);
        match self.resolve_struct_field(&name, &field) {
            Some((off, kind, elem_size)) => Some(Target::Field { arr: name, idx, off, kind, elem_size }),
            None => {
                let what = self.struct_word(&name);
                self.errors.push(format!("line {}: unknown field '{field}' on {what} '{name}'", self.line));
                None
            }
        }
    }

    /// The operand of `inc`, `read`, `swap`: a declared name and what follows it.
    fn expect_target(&mut self, after: &str) -> Option<Target> {
        let name = self.expect_name(after)?;
        self.check_declared(&name);
        self.parse_target(name)
    }

    /// Before `target` is read and written: an index that must be evaluated only once
    /// (`a[rnd(5)] += 1`) moves to a hidden variable, declared in `out`.
    fn settle_target(&mut self, target: Target, out: &mut Vec<Stmt>) -> Target {
        let idx = match &target {
            Target::Element(_, i) | Target::Field { idx: i, .. } if !is_repeatable(i) => i.clone(),
            _ => return target,
        };
        let hidden = format!("index__{}", target.name());
        self.declared_vars.insert(hidden.clone());
        self.statement_lines.push(self.line);
        out.push(Stmt::VarDecl { name: hidden.clone(), vtype: Some(VarType::Word), expr: idx });
        let idx = Expr::Var(hidden);
        match target {
            Target::Element(a, _) => Target::Element(a, idx),
            Target::Field { arr, off, kind, elem_size, .. } => Target::Field { arr, idx, off, kind, elem_size },
            t => t,
        }
    }

    /// `target = target op rhs`.
    fn update_target(&mut self, target: Target, op: BinOp, rhs: Expr) -> Stmt {
        let mut out = vec![];
        let target = self.settle_target(target, &mut out);
        let store = target.set(Expr::BinOp(Box::new(target.get()), op, Box::new(rhs)));
        if out.is_empty() {
            return store;
        }
        out.push(store);
        Stmt::Block(out)
    }

    /// `+=`, `-=` …, `and=`, `mod=` …: consume it.
    fn take_compound_op(&mut self) -> Option<BinOp> {
        let op = match self.peek() {
            Token::PlusEq => BinOp::Add,
            Token::MinusEq => BinOp::Sub,
            Token::MulEq => BinOp::Mul,
            Token::DivEq => BinOp::Div,
            t if self.peek2() == &Token::Assign => {
                let op = match t {
                    Token::And => BinOp::And,
                    Token::Or => BinOp::Or,
                    Token::Xor => BinOp::Xor,
                    Token::Shl => BinOp::Shl,
                    Token::Shr => BinOp::Shr,
                    Token::Mod => BinOp::Mod,
                    _ => return None,
                };
                self.advance();
                op
            }
            _ => return None,
        };
        self.advance();
        Some(op)
    }

    /// `inc x` / `dec a[i]`.
    fn parse_step(&mut self, what: &str, op: BinOp) -> Option<Stmt> {
        self.advance();
        if !matches!(self.peek(), Token::Ident(_)) {
            return self.reject_stmt(&format!("expected variable name after '{what}'"));
        }
        let target = self.expect_target(what)?;
        self.expect_newline();
        Some(match (target, op) {
            (Target::Var(n), BinOp::Add) => Stmt::Inc(n),
            (Target::Var(n), _) => Stmt::Dec(n),
            (t, op) => self.update_target(t, op, Expr::Number(1)),
        })
    }

    /// `swap a, b` (after the word).
    fn parse_swap(&mut self) -> Option<Stmt> {
        let a = self.expect_target("swap")?;
        self.expect_comma();
        let b = self.expect_target("swap")?;
        self.expect_newline();
        let mut out = vec![];
        let a = self.settle_target(a, &mut out);
        let b = self.settle_target(b, &mut out);
        let hidden = format!("swap__{}", a.name());
        self.declared_vars.insert(hidden.clone());
        self.statement_lines.push(self.line);
        self.statement_lines.push(self.line);
        out.push(Stmt::VarDecl { name: hidden.clone(), vtype: None, expr: a.get() });
        out.push(a.set(b.get()));
        out.push(b.set(Expr::Var(hidden)));
        Some(Stmt::Block(out))
    }

    /// `on x goto a, b, c` / `on x gosub a, b, c`: the x-th label, none when x is out of range.
    fn parse_on(&mut self) -> Option<Stmt> {
        self.advance(); // 'on'
        let expr = self.parse_expr();
        let gosub = match self.peek() {
            Token::Goto => false,
            Token::Gosub => true,
            _ => return self.reject_stmt(&format!("on: expected 'goto' or 'gosub', got {}", self.found())),
        };
        self.advance();
        let mut cases = vec![];
        loop {
            let label = self.expect_name(if gosub { "gosub" } else { "goto" })?;
            self.statement_lines.push(self.line);
            let jump = if gosub { Stmt::Gosub(label, self.line) } else { Stmt::Goto(label, self.line) };
            cases.push((Expr::Number(cases.len() as i16 + 1), vec![jump]));
            if self.peek() != &Token::Comma {
                break;
            }
            self.advance();
        }
        self.expect_newline();
        Some(Stmt::Select { expr, cases, else_body: None })
    }

    /// `name[…]` is used: only arrays and strings have elements (`check.rs`).
    fn note_index(&mut self, name: &str) {
        if !self.array_names.contains(name) {
            self.uses.indexed.push((self.line, name.to_string()));
        }
    }

    /// Certainly a string (`chr$` alone may be meant as a byte).
    fn is_string_value(&self, e: &Expr) -> bool {
        match e {
            Expr::StringLit(_) | Expr::StrN(_) => true,
            Expr::Var(n) => self.var_types.get(n) == Some(&VarType::Str),
            Expr::ArrayGet(n, _) => self.array_elem_types.get(n) == Some(&VarType::Str),
            Expr::StructGet { field_kind: super::ast::FieldKind::Str(_), .. } => true,
            Expr::FnCall(n, _) => matches!(n.as_str(), "left$" | "right$" | "mid$") || self.str_fns.contains(n),
            Expr::BinOp(l, BinOp::Add, r) => self.is_string_value(l) || self.is_string_value(r),
            _ => false,
        }
    }

    /// Does a `fn` without a result type `return` a string somewhere?
    fn returns_string(&self, body: &[Stmt]) -> bool {
        body.iter().any(|s| match s {
            Stmt::Return(Some(e)) => self.is_string_value(e),
            Stmt::If(_, a, b) => self.returns_string(a) || b.as_deref().is_some_and(|b| self.returns_string(b)),
            Stmt::Block(b)
            | Stmt::Loop(_, b)
            | Stmt::ForLoop { body: b, .. }
            | Stmt::WhileLoop(_, b)
            | Stmt::RepeatLoop(b, _) => self.returns_string(b),
            Stmt::Select { cases, else_body, .. } => {
                cases.iter().any(|(_, b)| self.returns_string(b))
                    || else_body.as_deref().is_some_and(|b| self.returns_string(b))
            }
            _ => false,
        })
    }

    fn note_call(&mut self, name: &str, args: usize) {
        self.uses.calls.push((self.line, name.to_string(), args));
    }

    /// Type of the counter of a `for` over an undeclared name: wide enough for every
    /// `for name = …` of the program.
    fn for_counter_type(&self, name: &str) -> VarType {
        let (mut wide, mut signed, mut real) = (false, false, false);
        for i in 0..self.tokens.len() {
            let at = if self.tokens.get(i + 1) == Some(&Token::Var) { i + 2 } else { i + 1 };
            if self.tokens[i] != Token::For || !matches!(self.tokens.get(at), Some(Token::Ident(n)) if n == name) {
                continue;
            }
            for t in self.tokens[at + 1..].iter().take_while(|t| !matches!(t, Token::Newline | Token::Colon | Token::Eof)) {
                match t {
                    Token::Minus => signed = true,
                    Token::Number(n) => wide |= *n > 255,
                    Token::Addr(_) => wide = true,
                    Token::FixedLit(..) => real = true,
                    Token::Ident(n) => match self.var_types.get(n).or_else(|| self.array_elem_types.get(n)) {
                        Some(VarType::Word) => wide = true,
                        Some(VarType::Int16) => signed = true,
                        Some(VarType::Real | VarType::Float) => real = true,
                        _ => match self.consts.get(n) {
                            Some(v) if *v < 0 => signed = true,
                            Some(v) => wide |= *v > 255,
                            None => {}
                        },
                    },
                    _ => {}
                }
            }
        }
        match (real, signed, wide) {
            (true, ..) => VarType::Real,
            (_, true, _) => VarType::Int16,
            (_, _, true) => VarType::Word,
            _ if self.wide_default => VarType::Int16,
            _ => VarType::Int,
        }
    }

    fn skip_line(&mut self) {
        while !matches!(self.peek(), Token::Newline | Token::Eof) {
            self.advance();
        }
    }

    /// The name a statement needs after its keyword; an error (and the line skipped) without one.
    fn expect_name(&mut self, after: &str) -> Option<String> {
        if let Token::Ident(n) = self.peek().clone() {
            self.advance();
            return Some(n);
        }
        self.syntax_error(format!("expected a name after '{after}', got {}", self.found()));
        self.skip_line();
        None
    }

    /// The quoted file name of `load` / `save`.
    fn expect_filename(&mut self, after: &str) -> Option<String> {
        if let Token::StringLit(s) = self.peek().clone() {
            self.advance();
            return Some(s);
        }
        self.syntax_error(format!("expected a quoted file name after '{after}', got {}", self.found()));
        self.skip_line();
        None
    }

    /// A compile-time constant operand.
    fn expect_const(&mut self, what: &str) -> i16 {
        match self.parse_expr() {
            Expr::Number(n) => n,
            _ => {
                self.syntax_error(format!("{what} must be a constant"));
                0
            }
        }
    }

    fn expect_on_off(&mut self, command: &str) -> bool {
        match self.peek() {
            Token::On => {
                self.advance();
                true
            }
            Token::Off => {
                self.advance();
                false
            }
            _ => {
                self.syntax_error(format!("{command}: expected 'on' or 'off', got {}", self.found()));
                false
            }
        }
    }

    /// The file ended inside a block that started on `line`.
    fn check_closed(&mut self, what: &str, closer: &str, line: usize) {
        if self.peek() == &Token::Eof {
            self.errors.push(format!("line {line}: '{what}' without '{closer}'"));
        }
    }

    fn expect_to(&mut self) {
        if self.peek() == &Token::To {
            self.advance();
        } else {
            self.syntax_error(format!("expected 'to', got {}", self.found()));
        }
    }

    /// `for i = 10 to 1` without a step would never run.
    fn check_for_range(&mut self, from: &Expr, to: &Expr, step: &Option<Expr>) {
        if let (Expr::Number(f), Expr::Number(t), None) = (from, to, step) {
            if f > t {
                self.syntax_error(format!(
                    "for-loop from {f} to {t} never runs with the default step of 1 (use 'step -1' to count down)"
                ));
            }
        }
    }

    /// Arguments after `(`, up to and including `)`.
    fn parse_call_args(&mut self) -> Vec<Expr> {
        let mut args = vec![];
        while !matches!(self.peek(), Token::RParen | Token::Eof | Token::Newline) {
            let before = self.pos;
            args.push(self.parse_expr());
            if self.peek() == &Token::Comma {
                self.advance();
            }
            if self.pos == before {
                break; // a token no expression starts with (already reported)
            }
        }
        if self.peek() == &Token::RParen {
            self.advance();
        } else {
            self.syntax_error("missing ')'");
        }
        args
    }

    /// Constant bytes of `chardef` / `sprdef`: comma or line separated, up to `end`.
    fn parse_byte_rows(&mut self, what: &str, line: usize) -> Vec<u8> {
        let mut bytes = vec![];
        loop {
            self.expect_newline();
            match self.peek() {
                Token::End => {
                    self.advance();
                    break;
                }
                Token::Eof => {
                    self.check_closed(what, "end", line);
                    break;
                }
                _ => {}
            }
            let before = self.pos;
            bytes.push(self.expect_const(&format!("{what}: a byte value")) as u8);
            if self.peek() == &Token::Comma {
                self.advance();
            }
            if self.pos == before {
                self.advance(); // a token no expression starts with (already reported)
            }
        }
        self.expect_newline();
        bytes
    }

    fn reject_stmt(&mut self, message: &str) -> Option<Stmt> {
        self.errors.push(format!("line {}: {}", self.line, message));
        while !matches!(self.peek(), Token::Newline | Token::Eof) {
            self.advance();
        }
        self.expect_newline();
        None
    }

    /// Pre-scan tokens to collect all `var name` declarations.
    /// Handles `include` recursively by spawning sub-parsers for included files.
    /// `name as single|double`, `name(…) as double` (arrays, function
    /// results) and `dim a, b as double`: collect the names into `real_names`.
    fn pre_scan_real_names(&mut self) {
        let t = &self.tokens;
        let is_real_type = |tok: &Token| matches!(tok, Token::Ident(n) if n == "single" || n == "double");
        for i in 1..t.len().saturating_sub(1) {
            let colon = t[i] == Token::Colon;
            if !((colon || matches!(&t[i], Token::Ident(a) if a == "as")) && is_real_type(&t[i + 1])) {
                continue;
            }
            let mut j = i - 1;
            if t[j] == Token::RParen {
                let mut depth = 0;
                loop {
                    match t[j] {
                        Token::RParen => depth += 1,
                        Token::LParen => depth -= 1,
                        _ => {}
                    }
                    if depth == 0 || j == 0 {
                        break;
                    }
                    j -= 1;
                }
                if j == 0 {
                    continue;
                }
                j -= 1;
            }
            if colon {
                // `var x: double`, a parameter or `fn f(…): double`; elsewhere `:` separates statements
                let before = t[..j].iter().rev().find(|t| !matches!(t, Token::Ident(_) | Token::Comma));
                if !matches!(before, Some(Token::Var | Token::Dim | Token::LParen | Token::Fn | Token::For)) && !t[..j].ends_with(&[Token::Comma]) {
                    continue;
                }
            }
            // the name, and the names before it in a `dim a, b as …` list
            while let Token::Ident(n) = &t[j] {
                self.real_names.insert(n.clone());
                if j < 2 || t[j - 1] != Token::Comma {
                    break;
                }
                j -= 2;
            }
        }
    }

    /// Does the statement around the current token compute in floating
    /// point? It mentions a SINGLE / DOUBLE name, `^`, a literal only floating
    /// point can hold, or a floating-point builtin.
    fn stmt_is_real(&self) -> bool {
        if self.real_names.is_empty() && !self.tokens.iter().any(|t| matches!(t, Token::Caret | Token::FixedLit(_, _, true))) {
            return false;
        }
        let end_of_stmt = |t: &Token| matches!(t, Token::Newline | Token::Colon | Token::Eof);
        let mut start = self.tokens[..self.pos].iter().rposition(end_of_stmt).map_or(0, |i| i + 1);
        // the `:` of `var x: double = …` belongs to the statement
        if start >= 3 && self.tokens[start - 1] == Token::Colon && matches!(self.tokens[start - 3], Token::Var | Token::Dim | Token::For) {
            start -= 3;
        }
        let end = self.tokens[self.pos..].iter().position(end_of_stmt).map_or(self.tokens.len(), |i| self.pos + i);
        self.tokens[start..end].iter().any(|t| match t {
            Token::Ident(n) => {
                self.real_names.contains(n)
                    || matches!(n.as_str(), "sqr" | "exp" | "log" | "atn" | "tan" | "fix" | "cint" | "csng" | "cdbl")
            }
            Token::Caret | Token::FixedLit(_, _, true) => true,
            _ => false,
        })
    }

    fn pre_scan_var_decls(&mut self) {
        self.pre_scan_real_names();
        let saved_pos = self.pos;
        let saved_line = self.line;
        self.pos = 0;
        self.line = 1;
        self.skip_newlines();
        while self.peek() != &Token::Eof {
            if self.peek() == &Token::Include {
                self.advance(); // 'include'
                if let Token::StringLit(path) = self.peek().clone() {
                    self.advance();
                    let resolved = if let Some(ref base) = self.base_dir {
                        base.join(&path)
                    } else {
                        std::path::PathBuf::from(&path)
                    };
                    let sub_base = resolved.parent().map(|p| p.to_path_buf());
                    if let Ok(src) = std::fs::read_to_string(&resolved) {
                        let mut lex = super::lexer::Lexer::new(&src);
                        let toks = lex.tokenize();
                        let mut sub = Parser::new_with_consts_and_base(
                            toks,
                            std::collections::HashMap::new(),
                            sub_base,
                        );
                        sub.pre_scan_var_decls();
                        self.declared_vars.extend(sub.declared_vars);
                        self.sub_names.extend(sub.sub_names);
                        self.fn_names.extend(sub.fn_names);
                        self.array_names.extend(sub.array_names);
                        self.array_elem_types.extend(sub.array_elem_types);
                        self.real_names.extend(sub.real_names);
                    }
                }
            } else if matches!(self.peek(), Token::Sub | Token::Fn) {
                let is_sub = self.peek() == &Token::Sub;
                self.advance();
                if let Token::Ident(n) = self.peek().clone() {
                    self.advance();
                    if is_sub {
                        self.sub_names.insert(n);
                    } else {
                        self.fn_names.insert(n);
                    }
                }
            } else if matches!(self.peek(), Token::Dim | Token::Var) {
                // `dim a, b as integer, c as string = "x"` — every name that
                // starts the statement or follows a top-level comma is declared.
                // Stops at a following `dim`/`var` so several declarations on
                // one line are all registered.
                self.advance(); // 'dim' / 'var'
                let mut depth = 0i32;
                let mut current: Option<String> = None;
                let mut expect_name = true;
                while !matches!(
                    self.peek(),
                    Token::Newline | Token::Eof | Token::Dim | Token::Var
                ) {
                    if self.peek() == &Token::Colon && !self.colon_starts_type() {
                        break;
                    }
                    match self.advance() {
                        Token::Ident(n) if expect_name && depth == 0 => {
                            if self.peek() == &Token::LParen {
                                self.array_names.insert(n.clone());
                            }
                            self.declared_vars.insert(n.clone());
                            current = Some(n);
                            expect_name = false;
                        }
                        // `var a = array(…)` / `var a: T = array(…)` — allow `a(i)` indexing too
                        Token::Array | Token::ArrayWord if depth == 0 => {
                            self.array_names.extend(current.clone());
                        }
                        Token::LParen | LBracket => depth += 1,
                        Token::RParen | RBracket => depth -= 1,
                        Token::Comma if depth == 0 => expect_name = true,
                        _ => expect_name = false,
                    }
                }
            } else if self.peek() == &Token::Newline {
                self.advance();
            } else {
                self.advance();
            }
        }
        // restore position
        self.pos = saved_pos;
        self.line = saved_line;
    }

    /// Check whether a name refers to a declared variable or a compile-time constant.
    fn is_declared(&self, name: &str) -> bool {
        self.declared_vars.contains(name) || self.consts.contains_key(name) || self.value_consts.contains_key(name)
    }

    /// For `arr[i].field` / `param.field` — resolve the (possibly dotted,
    /// nested) field to (offset in bytes, kind, element size). `arr` is a
    /// struct array or a struct-typed parameter.
    fn resolve_struct_field(
        &self,
        arr: &str,
        field: &str,
    ) -> Option<(u16, super::ast::FieldKind, u16)> {
        let tname = self.struct_vars.get(arr).or_else(|| self.array_types.get(arr))?;
        let fields = self.struct_layouts.get(tname)?;
        let mut offset: u16 = 0;
        let mut found = None;
        for f in fields {
            if f.name == field && found.is_none() {
                found = Some((offset, f.kind));
            }
            offset += f.kind.width() as u16;
        }
        let (off, kind) = found?;
        Some((off, kind, offset))
    }

    /// Bytes of one element of struct type `tname`.
    fn struct_elem_size(&self, tname: &str) -> u16 {
        self.struct_layouts
            .get(tname)
            .map(|fs| fs.iter().map(|f| f.kind.width() as u16).sum())
            .unwrap_or(1)
    }

    /// `.a.b` after a first field name: the dotted name of a nested field.
    fn read_field_chain(&mut self, first: String) -> String {
        let mut name = first;
        while self.peek() == &Token::Dot {
            let Token::Ident(next) = self.peek2().clone() else { break };
            self.advance();
            self.advance();
            name = format!("{name}.{next}");
        }
        name
    }

    /// Field type after `:` / `as` in a `type` block, its optional `* n`
    /// (string length) and `= default`: the flattened fields it adds.
    fn parse_struct_field(&mut self, tname: &str, fname: &str) -> Result<Vec<StructField>, String> {
        use super::ast::FieldKind;
        let kind = match self.peek().clone() {
            Token::Int => FieldKind::Int,
            Token::Word => FieldKind::Word,
            Token::Float => FieldKind::Float,
            Token::Str => FieldKind::Str(15),
            Token::Ident(t) => match t.as_str() {
                "byte" | "int" => FieldKind::Int,
                "word" => FieldKind::Word,
                "integer" => FieldKind::Integer,
                "string" => FieldKind::Str(15),
                _ => {
                    // a nested struct type: its fields, prefixed
                    let Some(inner) = self.struct_layouts.get(&t).cloned() else {
                        return Err(format!(
                            "type '{tname}': field '{fname}' has unknown type '{t}' — use int, word, float, string or a struct type"
                        ));
                    };
                    self.advance();
                    if self.peek() == &Token::Assign {
                        return Err(format!(
                            "type '{tname}': field '{fname}' is a struct; its defaults come from type '{t}'"
                        ));
                    }
                    return Ok(inner
                        .into_iter()
                        .map(|f| StructField { name: format!("{fname}.{}", f.name), ..f })
                        .collect());
                }
            },
            other => {
                return Err(format!(
                    "type '{tname}': field '{fname}' has unsupported type {other:?} — use int, word, float, string or a struct type"
                ))
            }
        };
        self.advance();
        let mut kind = kind;
        if matches!(kind, FieldKind::Str(_)) && self.peek() == &Token::Star {
            self.advance();
            match self.advance() {
                Token::Number(n) if (1..=254).contains(&n) => kind = FieldKind::Str(n as u8),
                _ => return Err(format!("type '{tname}': 'string * n' needs a length 1-254 (field '{fname}')")),
            }
        }
        let mut image = vec![0u8; kind.width() as usize];
        if self.peek() == &Token::Assign {
            self.advance();
            let bad = || format!("type '{tname}': the default of field '{fname}' must be a constant");
            match (kind, fold_int_const(self.parse_expr())) {
                (FieldKind::Int, Expr::Number(n)) => image[0] = n as u8,
                (FieldKind::Word | FieldKind::Integer, Expr::Number(n)) => image.copy_from_slice(&(n as u16).to_le_bytes()),
                (FieldKind::Float, Expr::Number(n)) => image.copy_from_slice(&((n as u16) << 8).to_le_bytes()),
                (FieldKind::Float, Expr::FixedLit(q, _, false)) => image.copy_from_slice(&q.to_le_bytes()),
                (FieldKind::Str(n), Expr::StringLit(text)) => {
                    for (k, c) in text.chars().take(n as usize).enumerate() {
                        image[k] = super::codegen::ascii_to_petscii(c, false);
                    }
                }
                _ => return Err(bad()),
            }
        }
        Ok(vec![StructField { name: fname.to_string(), kind, image }])
    }

    /// Parse the dimension list of an `array(...)` / `array_word(...)` initializer.
    /// Consumes the surrounding parentheses. Every dimension must fold to a
    /// compile-time constant. Returns `(total_elements_expr, dims)` where
    /// `total_elements_expr` is the product of all dimensions (element count),
    /// suitable as the `VarDecl` size expression, and `dims` are the individual
    /// dimension sizes (row-major order) for later index folding.
    fn parse_array_dims(&mut self) -> (Expr, Vec<u16>) {
        if self.peek() == &Token::LParen {
            self.advance();
        }
        let mut dims: Vec<u16> = Vec::new();
        loop {
            let dim_expr = fold_int_const(self.parse_expr());
            match dim_expr {
                Expr::Number(n) => dims.push(n as u16),
                _ => {
                    self.errors.push(format!(
                        "line {}: array dimension must be a compile-time constant",
                        self.line
                    ));
                    dims.push(0);
                }
            }
            if self.peek() == &Token::Comma {
                self.advance();
            } else {
                break;
            }
        }
        if self.peek() == &Token::RParen {
            self.advance();
        }
        let total: u16 = dims.iter().copied().fold(1u16, |a, b| a.wrapping_mul(b));
        (Expr::Number(total as i16), dims)
    }

    /// Parse a (possibly multi-dimensional) index list after the opening `[`
    /// has already been consumed. Reads comma-separated expressions until `]`.
    fn parse_index_exprs(&mut self) -> Vec<Expr> {
        let mut idxs = vec![self.parse_expr()];
        while self.peek() == &Token::Comma {
            self.advance();
            idxs.push(self.parse_expr());
        }
        if self.peek() == &RBracket {
            self.advance();
        } else {
            self.syntax_error("missing ']'");
        }
        idxs
    }

    /// Collapse a multi-dimensional index list into a single flat (row-major)
    /// index expression using the array's declared dimensions.
    ///
    /// For dims `[d0, d1, ..., dn-1]` and indices `[i0, i1, ..., in-1]`:
    ///   flat = i0*(d1*...*dn-1) + i1*(d2*...*dn-1) + ... + i(n-1)
    ///
    /// A single index is returned unchanged (linear access always allowed).
    /// The result is constant-folded, so all-constant indices collapse to a
    /// single `Expr::Number`, preserving codegen's fast direct-address path.
    fn fold_flat_index(&mut self, name: &str, indices: Vec<Expr>) -> Expr {
        if indices.len() <= 1 {
            return indices.into_iter().next().unwrap_or(Expr::Number(0));
        }
        let dims = match self.array_dims.get(name) {
            Some(d) if d.len() == indices.len() => d.clone(),
            other => {
                self.errors.push(format!(
                    "line {}: array '{}' indexed with {} dimensions but declared with {}",
                    self.line,
                    name,
                    indices.len(),
                    other.map(|d| d.len()).unwrap_or(1)
                ));
                return indices.into_iter().next().unwrap();
            }
        };
        // strides[k] = product of dims after k (dims[k+1..])
        let n = dims.len();
        let mut strides = vec![1u16; n];
        for k in (0..n).rev() {
            if k + 1 < n {
                strides[k] = strides[k + 1].wrapping_mul(dims[k + 1]);
            }
        }
        let mut acc: Option<Expr> = None;
        for (idx, stride) in indices.into_iter().zip(strides.into_iter()) {
            let term = if stride == 1 {
                idx
            } else {
                Expr::BinOp(
                    Box::new(idx),
                    BinOp::Mul,
                    Box::new(Expr::Number(stride as i16)),
                )
            };
            acc = Some(match acc {
                None => term,
                Some(a) => Expr::BinOp(Box::new(a), BinOp::Add, Box::new(term)),
            });
        }
        fold_const_expr(acc.unwrap())
    }

    /// The names of locals in messages are the ones of the source.
    pub fn scopes(&self) -> std::rc::Rc<super::scopes::Scopes> {
        self.scopes.clone()
    }

    pub fn parse(&mut self) -> Vec<Stmt> {
        self.take_option_directives();
        drop_shared(&mut self.tokens);
        if self.tokens.iter().any(|t| matches!(t, Token::Sub | Token::Fn | Token::Include | Token::Dot)) && !self.included {
            // a first pass finds where each routine ends, in every file
            let mut first = self.clone();
            first.trial = Some(vec![]);
            first.parse_program();
            self.scopes = std::rc::Rc::new(super::scopes::Scopes::new(&first.trial.unwrap_or_default()));
            self.str_fns.extend(first.str_fns);
        }
        self.parse_program()
    }

    fn parse_program(&mut self) -> Vec<Stmt> {
        if let Some(files) = &mut self.trial {
            files.push(super::scopes::File { path: self.file.clone(), tokens: self.tokens.clone(), routines: vec![] });
        } else {
            self.tokens = self.scopes.apply(&self.file, std::mem::take(&mut self.tokens));
        }
        for t in &mut self.tokens {
            if *t == Token::Let {
                *t = Token::Var;
            }
        }
        // Pre-scan: collect all var declarations (including from included files)
        self.pre_scan_var_decls();

        let mut stmts = vec![];
        self.skip_newlines();
        while self.peek() != &Token::Eof {
            if self.peek() == &Token::Include {
                self.advance(); // consume 'include'
                if let Token::StringLit(path) = self.peek().clone() {
                    self.advance();
                    // Resolve relative to the source file's directory if available,
                    // otherwise fall back to CWD.
                    let resolved = if let Some(ref base) = self.base_dir {
                        base.join(&path)
                    } else {
                        std::path::PathBuf::from(&path)
                    };
                    // Sub-parser inherits the same base_dir so nested includes work.
                    let sub_base = resolved.parent().map(|p| p.to_path_buf());
                    match std::fs::read_to_string(&resolved) {
                        Ok(src) => {
                            let mut lex = super::lexer::Lexer::new(&src);
                            let toks = lex.tokenize();
                            let consts = self.consts.clone();
                            let decl_vars = self.declared_vars.clone();
                            let mut sub = Parser::new_with_consts_and_base(toks, consts, sub_base);
                            sub.declared_vars = decl_vars;
                            sub.array_dims = self.array_dims.clone();
                            sub.sub_names = self.sub_names.clone();
                            sub.fn_names = self.fn_names.clone();
                            sub.array_names = self.array_names.clone();
                            sub.array_elem_types = self.array_elem_types.clone();
                            sub.real_names = self.real_names.clone();
                            sub.value_consts = self.value_consts.clone();
                            sub.var_types = self.var_types.clone();
                            sub.str_fns = self.str_fns.clone();
                            sub.included = true;
                            sub.wide_default = self.wide_default;
                            sub.types = self.types.clone();
                            sub.struct_layouts = self.struct_layouts.clone();
                            sub.array_types = self.array_types.clone();
                            sub.struct_scalars = self.struct_scalars.clone();
                            sub.file = Some(resolved.clone());
                            sub.trial = self.trial.take();
                            sub.scopes = self.scopes.clone();
                            let sub_stmts = sub.parse();
                            self.trial = std::mem::take(&mut sub.trial);
                            self.types = std::mem::take(&mut sub.types);
                            self.struct_layouts = std::mem::take(&mut sub.struct_layouts);
                            self.array_types = std::mem::take(&mut sub.array_types);
                            self.struct_scalars = std::mem::take(&mut sub.struct_scalars);
                            self.str_lens.extend(std::mem::take(&mut sub.str_lens));
                            self.statement_lines.extend(sub.take_statement_lines());
                            self.consts.extend(sub.consts.into_iter());
                            self.declared_vars.extend(sub.declared_vars);
                            self.array_dims.extend(sub.array_dims);
                            self.call_graph.extend(sub.call_graph);
                            self.value_consts.extend(sub.value_consts);
                            self.var_types.extend(sub.var_types);
                            self.uses.extend(sub.uses);
                            self.str_fns.extend(sub.str_fns);
                            self.prelude.extend(sub.prelude);
                            self.errors.extend(sub.errors);
                            stmts.extend(sub_stmts);
                        }
                        Err(e) => self.errors.push(format!(
                            "line {}: include: cannot read '{}': {}",
                            self.line,
                            resolved.display(),
                            e
                        )),
                    }
                } else {
                    self.syntax_error(format!("expected a quoted file name after 'include', got {}", self.found()));
                }
                self.expect_newline();
            } else if let Some(s) = self.parse_stmt() {
                stmts.push(s);
            }
            self.skip_newlines();
        }
        if !self.included {
            stmts.extend(self.parse_prelude());
        }
        stmts
    }

    pub fn take_statement_lines(&mut self) -> Vec<usize> {
        std::mem::take(&mut self.statement_lines)
    }

    fn parse_addr(&mut self) -> u16 {
        match self.peek().clone() {
            Token::Addr(a) => {
                self.advance();
                a
            }
            Token::Number(n) => {
                self.advance();
                n as u16
            }
            Token::Ident(name) => {
                if let Some(&val) = self.consts.get(&name) {
                    self.advance();
                    val as u16
                } else {
                    // Unknown identifier: consume it anyway so callers that loop
                    // until Newline/Eof (e.g. the tune-block operand list) always
                    // make progress instead of spinning forever on the same token.
                    self.syntax_error(format!("'{name}' is not a constant (a constant address or number is needed here)"));
                    self.advance();
                    0
                }
            }
            Token::Newline | Token::Eof => {
                self.syntax_error(format!("expected a constant address or number, got {}", self.found()));
                0
            }
            _ => {
                // Any other unexpected token must still be consumed here, for the
                // same reason as above.
                self.syntax_error(format!("expected a constant address or number, got {}", self.found()));
                self.advance();
                0
            }
        }
    }

    fn parse_asm_line(&mut self) -> Vec<u8> {
        let mut bytes = vec![];
        loop {
            match self.peek().clone() {
                Token::Addr(v) => {
                    self.advance();
                    bytes.push(v as u8);
                    bytes.push((v >> 8) as u8);
                }
                Token::Number(n) => {
                    self.advance();
                    bytes.push(n as u8);
                }
                Token::Comma => {
                    self.advance();
                }
                Token::Newline | Token::Eof => {
                    self.advance();
                    break;
                }
                _ => break,
            }
        }
        bytes
    }

    fn parse_asm_block(&mut self) -> Vec<u8> {
        let mut bytes = vec![];
        loop {
            match self.peek().clone() {
                Token::RBrace | Token::Eof => {
                    self.advance();
                    break;
                }
                Token::Newline => {
                    self.advance();
                }
                Token::Addr(v) => {
                    self.advance();
                    bytes.push(v as u8);
                    bytes.push((v >> 8) as u8);
                }
                Token::Number(n) => {
                    self.advance();
                    bytes.push(n as u8);
                }
                Token::Comma => {
                    self.advance();
                }
                _ => {
                    self.advance();
                }
            }
        }
        bytes
    }

    /// Statements of a sub / function body, up to (not including) its `end`.
    /// A routine closed by `end sub` / `end function` (QBasic style) knows its
    /// end: a bare `end` at its top level ends the program there.
    fn parse_routine_body(&mut self, name: &str, head: usize, params: &[(String, Option<VarType>)]) -> Vec<Stmt> {
        // token positions counted from the end: the parser only adds tokens before `pos`
        let body_at = self.tokens.len() - self.pos;
        let outer_params =
            std::mem::replace(&mut self.params, params.iter().map(|(p, _)| p.clone()).collect());
        let outer_routine = std::mem::replace(&mut self.in_routine, true);
        let qbasic = self.tokens[self.pos..]
            .iter()
            .find(|t| matches!(t, Token::EndRoutine | Token::Sub | Token::Fn | Token::Eof))
            == Some(&Token::EndRoutine);
        let outer = std::mem::replace(&mut self.qb_routine, qbasic);
        let structs = std::mem::take(&mut self.pending_struct_params).into_iter().collect();
        let outer_structs = std::mem::replace(&mut self.struct_vars, structs);
        let outer_loops = std::mem::replace(&mut self.loop_depth, 0);
        let mut body = vec![];
        loop {
            self.skip_newlines();
            if matches!(self.peek(), Token::End | Token::Eof) {
                break;
            }
            if let Some(s) = self.parse_stmt() {
                body.push(s);
            }
        }
        self.loop_depth = outer_loops;
        self.qb_routine = outer;
        self.struct_vars = outer_structs;
        self.params = outer_params;
        self.in_routine = outer_routine;
        let end_at = self.tokens.len().saturating_sub(self.pos);
        if let Some(f) = self.trial.as_mut().and_then(|t| t.iter_mut().rfind(|f| f.path == self.file)) {
            let n = f.tokens.len();
            f.routines.push(super::scopes::Routine {
                name: name.to_string(),
                head: n - head,
                body: n - body_at,
                end: n - end_at,
            });
        }
        body
    }

    /// Body of a `loop` / `while` / `times`, with its `end`.
    fn parse_body(&mut self, what: &str, line: usize) -> Vec<Stmt> {
        self.loop_depth += 1;
        let mut body = vec![];
        loop {
            self.skip_newlines();
            if matches!(self.peek(), Token::End | Token::Eof) {
                break;
            }
            if let Some(s) = self.parse_stmt() {
                body.push(s);
            }
        }
        self.loop_depth -= 1;
        self.check_closed(what, "end", line);
        if self.peek() == &Token::End {
            self.advance();
        }
        self.expect_newline();
        body
    }

    /// Body of a `case` or `else` arm — stops at `case`, `else`, or `end` (does not consume the stopper).
    fn parse_select_body(&mut self) -> Vec<Stmt> {
        let mut body = vec![];
        loop {
            self.skip_newlines();
            if matches!(
                self.peek(),
                Token::Case | Token::Else | Token::End | Token::Eof
            ) {
                break;
            }
            if let Some(s) = self.parse_stmt() {
                body.push(s);
            }
        }
        body
    }

    /// For loop body: stops at `next` (or `end` for backward compat).
    /// Optionally consumes the loop variable name after `next` (e.g. `next i`).
    fn parse_for_body(&mut self, var: &str, line: usize) -> Vec<Stmt> {
        self.loop_depth += 1;
        let mut body = vec![];
        loop {
            self.skip_newlines();
            if matches!(self.peek(), Token::Next | Token::End | Token::Eof) {
                break;
            }
            if let Some(s) = self.parse_stmt() {
                body.push(s);
            }
        }
        self.loop_depth -= 1;
        self.check_closed("for", "next", line);
        if matches!(self.peek(), Token::Next | Token::End) {
            self.advance();
        }
        // consume optional loop var after 'next': `next i`
        if let Token::Ident(n) = self.peek().clone() {
            if n != var {
                self.syntax_error(format!("'next {n}' closes 'for {var}' (line {line}): use 'next {var}'"));
            }
            self.advance();
            // `next j, i` closes the outer loop, too
            if self.peek() == &Token::Comma {
                self.tokens[self.pos] = Token::Next;
            }
        }
        self.expect_newline();
        body
    }

    fn parse_stmt(&mut self) -> Option<Stmt> {
        let line = self.line;
        let line_pos = self.statement_lines.len();
        self.statement_lines.push(line);
        let stmt = self.parse_stmt_inner();
        if stmt.is_none() {
            self.statement_lines.remove(line_pos);
        }
        stmt
    }

    fn parse_stmt_inner(&mut self) -> Option<Stmt> {
        self.skip_newlines();
        let start_line = self.line;
        match self.peek().clone() {
            Token::Inc => self.parse_step("inc", BinOp::Add),
            Token::Dec => self.parse_step("dec", BinOp::Sub),
            Token::On => self.parse_on(),
            Token::Screen => {
                self.advance();
                let col = self.parse_expr();
                self.expect_comma();
                let row = self.parse_expr();
                self.expect_comma();
                let char_expr = self.parse_expr();
                let color_expr = if self.peek() == &Token::Comma {
                    self.advance();
                    Some(self.parse_expr())
                } else {
                    None
                };
                self.expect_newline();
                Some(Stmt::Screen {
                    col,
                    row,
                    char_expr,
                    color_expr,
                })
            }
            Token::Dim => self.parse_dim(),
            // `var a, b: word` declares like `dim a, b as word`
            Token::Var if self.token_at(self.pos + 2) == &Token::Comma => self.parse_dim(),
            Token::Var => {
                self.advance();
                let name = self.expect_name("var")?;
                self.declared_vars.insert(name.clone());
                // `var arr: TName = array(N)`, `var p: TName`, `var p: TName = q`
                if let Some(tn) = self.take_struct_type() {
                    let assigned = self.peek() == &Token::Assign;
                    if assigned {
                        self.advance();
                    }
                    if assigned && self.peek() == &Token::Array {
                        self.advance();
                        let (count, dims) = self.parse_array_dims();
                        if dims.len() > 1 {
                            self.syntax_error(format!("'{name}': an array of structs has one dimension"));
                        }
                        let count = if let Expr::Number(n) = count { n as u16 } else { 0 };
                        self.end_declaration(Token::Var);
                        return Some(Stmt::Block(self.declare_struct(&name, &tn, Some(count))));
                    }
                    let mut stmts = self.declare_struct(&name, &tn, None);
                    if assigned {
                        let dst = self.whole_struct(&Target::Var(name.clone()))?;
                        self.statement_lines.push(self.line);
                        stmts.extend(self.parse_struct_copy(dst));
                    }
                    self.end_declaration(Token::Var);
                    return Some(Stmt::Block(stmts));
                }
                let vtype = if self.peek_is_as() || self.colon_starts_type() {
                    self.parse_type_annotation(&format!("variable '{name}'"))
                } else {
                    None
                };
                if let Some(n) = self.str_len.take() {
                    self.str_lens.insert(name.clone(), n);
                }
                let vtype = vtype.or_else(|| name.ends_with('$').then_some(VarType::Str));
                if let Some(t) = &vtype {
                    self.var_types.insert(name.clone(), t.clone());
                }
                if self.peek() == &Token::Assign {
                    self.advance();
                }
                // array(N) or array(R, C, ...) initializer
                if matches!(self.peek(), Token::Array) {
                    self.array_elem_types.insert(name.clone(), VarType::Int);
                    self.advance(); // consume 'array'
                    let (size, dims) = self.parse_array_dims();
                    if dims.len() > 1 {
                        self.array_dims.insert(name.clone(), dims);
                    }
                    self.end_declaration(Token::Var);
                    return Some(Stmt::VarDecl {
                        name,
                        vtype: Some(VarType::Array),
                        expr: size,
                    });
                }
                // array_word(N) or array_word(R, C, ...) — word (16-bit) element array
                if matches!(self.peek(), Token::ArrayWord) {
                    self.array_elem_types.insert(name.clone(), VarType::Word);
                    self.advance(); // consume 'array_word'
                    let (size, dims) = self.parse_array_dims();
                    if dims.len() > 1 {
                        self.array_dims.insert(name.clone(), dims);
                    }
                    self.end_declaration(Token::Var);
                    return Some(Stmt::VarDecl {
                        name,
                        vtype: Some(VarType::WordArray),
                        expr: size,
                    });
                }
                // `var x` alone starts at 0, a string at ""
                let value_at = self.pos;
                let expr = if self.tokens[self.pos - 1] != Token::Assign && self.at_stmt_end() {
                    if vtype == Some(VarType::Str) {
                        Expr::StringLit(String::new())
                    } else {
                        Expr::Number(0)
                    }
                } else {
                    self.parse_expr()
                };
                let given = vtype.is_some();
                let vtype = vtype.or_else(|| self.default_type(&expr, value_at));
                if let (false, Some(t)) = (given, &vtype) {
                    self.var_types.insert(name.clone(), t.clone());
                }
                self.end_declaration(Token::Var);
                if vtype.is_none() && self.is_string_value(&expr) {
                    self.var_types.insert(name.clone(), VarType::Str);
                }
                if self.explicit_types && !given {
                    self.errors.push(format!(
                        "line {}: 'explicit' mode: 'var {}' has no type — use 'var {}: int|word|float|string'",
                        self.line, name, name
                    ));
                }
                Some(Stmt::VarDecl { name, vtype, expr })
            }
            Token::Ident(_) if self.at_upic() => {
                let stmt = self.parse_upic();
                self.expect_newline();
                stmt
            }
            Token::Ident(name)
                if is_plain_statement(&name)
                    && !self.is_declared(&name)
                    && !self.sub_names.contains(&name)
                    && !self.fn_names.contains(&name) =>
            {
                self.advance();
                match name.as_str() {
                    "restore" => {
                        self.expect_newline();
                        Some(Stmt::Restore)
                    }
                    "swap" => self.parse_swap(),
                    "locate" => {
                        // QBasic: row, column, both from 1
                        let from_one = |e: Expr| {
                            fold_const_expr(Expr::BinOp(Box::new(e), BinOp::Sub, Box::new(Expr::Number(1))))
                        };
                        let row = self.parse_expr();
                        self.expect_comma();
                        let col = self.parse_expr();
                        self.expect_newline();
                        Some(Stmt::Cursor { x: from_one(col), y: from_one(row) })
                    }
                    _ => self.reject_stmt(&format!(
                        "unknown option {} (option explicit, option integer, option recursion, option basic print, option strings n)",
                        self.found()
                    )),
                }
            }
            Token::Ident(name) => {
                self.advance();
                self.paren_index_to_brackets(&name);
                // QBasic return-by-name: `negyzet = szam * szam` inside fn negyzet
                let next_is_assign = self.peek() == &Token::Assign;
                let name = match &mut self.fn_result {
                    Some((f, hidden, used)) if *f == name && next_is_assign => {
                        *used = true;
                        hidden.clone()
                    }
                    _ => name,
                };
                // QBasic-style call without parentheses: `koszont "zsolt"`, `rajzol x, y`
                if (self.sub_names.contains(&name) || self.fn_names.contains(&name))
                    && !self.is_declared(&name)
                    && !matches!(
                        self.peek(),
                        Token::LParen
                            | Token::Assign
                            | Token::LBracket
                            | Token::Newline
                            | Token::Eof
                            | Token::Colon
                            | Token::Semicolon
                    )
                {
                    let mut args = vec![self.parse_expr()];
                    while self.peek() == &Token::Comma {
                        self.advance();
                        args.push(self.parse_expr());
                    }
                    self.note_call(&name, args.len());
                    let line = self.line;
                    self.expect_newline();
                    return Some(Stmt::Call(name, args, line));
                }
                // Skip var-decl check for sub/fn calls: name(...) or bare `name`
                if self.peek() != &Token::LParen
                    && !self.is_declared(&name)
                    && !self.sub_names.contains(&name)
                    && !self.fn_names.contains(&name)
                {
                    self.errors.push(format!(
                        "line {}: variable '{}' is not declared (use 'var {}' first)",
                        self.line, name, name
                    ));
                }
                if matches!(self.peek(), Token::Dot | LBracket) {
                    // arr[idx] = val, arr[idx].field = val, param.field = val (or `op=`)
                    let target = self.parse_target(name)?;
                    let op = self.take_compound_op();
                    if op.is_none() {
                        if self.peek() == &Token::Assign {
                            self.advance();
                        } else {
                            self.syntax_error(format!("expected '=', got {}", self.found()));
                        }
                        if let Some(dst) = self.whole_struct(&target) {
                            let copy = self.parse_struct_copy(dst);
                            self.expect_newline();
                            return copy;
                        }
                    }
                    let val = self.parse_expr();
                    self.expect_newline();
                    Some(match op {
                        Some(op) => self.update_target(target, op, val),
                        None => target.set(val),
                    })
                } else if let Some(op) = self.take_compound_op() {
                    let rhs = self.parse_expr();
                    self.expect_newline();
                    Some(self.update_target(Target::Var(name), op, rhs))
                } else if self.peek() == &Token::Assign {
                    self.advance();
                    if let Some(dst) = self.whole_struct(&Target::Var(name.clone())) {
                        let copy = self.parse_struct_copy(dst);
                        self.expect_newline();
                        return copy;
                    }
                    let expr = self.parse_expr();
                    self.expect_newline();
                    Some(Stmt::Assign(name, expr))
                } else if self.peek() == &Token::LParen {
                    // name(arg1, arg2, ...) → Call with args
                    self.advance(); // (
                    let args = self.parse_call_args();
                    self.note_call(&name, args.len());
                    let line = self.line;
                    self.expect_newline();
                    Some(Stmt::Call(name, args, line))
                } else {
                    self.note_call(&name, 0);
                    let line = self.line;
                    self.expect_newline();
                    Some(Stmt::Call(name, vec![], line))
                }
            }
            Token::Print => {
                self.advance();
                if matches!(self.peek(), Token::Ident(u) if u == "using") {
                    return self.parse_print_using();
                }
                // `print at col, row, expr...` — position cursor then print
                if self.peek() == &Token::At {
                    self.advance(); // consume 'at'
                    let col = self.parse_expr();
                    self.expect_comma();
                    let row = self.parse_expr();
                    let mut args = vec![];
                    // `,` or `;` between items, as in a plain print
                    while self.peek() == &Token::Comma
                        || (self.peek() == &Token::Semicolon && self.semicolon_continues_print())
                    {
                        self.advance();
                        if !self.at_stmt_end() {
                            args.push(self.parse_print_item());
                        }
                    }
                    // A trailing `;` changes nothing: print at never ends the line
                    if self.peek() == &Token::Semicolon {
                        self.advance();
                    }
                    self.expect_newline();
                    return Some(Stmt::PrintAt { col, row, args });
                }
                let mut args = vec![];
                // Collect comma-separated exprs until end of line, colon, or semicolon
                if !self.at_stmt_end() {
                    args.push(self.parse_print_item());
                    // `,` or a QBasic-style `;` between items (`print "A"; x; "B"`)
                    while self.peek() == &Token::Comma
                        || (self.peek() == &Token::Semicolon && self.semicolon_continues_print())
                    {
                        let comma = self.advance() == Token::Comma;
                        if comma && self.basic_print {
                            args.push(Expr::PrintZone);
                        }
                        if !self.at_stmt_end() {
                            args.push(self.parse_print_item());
                        }
                    }
                }
                // Consume optional trailing ';' (C64 BASIC print-modifier: suppress newline);
                // with BASIC spacing a trailing `,` does the same
                let no_newline = if self.peek() == &Token::Semicolon {
                    self.advance();
                    true
                } else {
                    matches!(args.last(), Some(Expr::PrintZone))
                };
                self.expect_newline();
                Some(Stmt::Print { args, no_newline })
            }
            Token::If => {
                self.advance();
                let cond = self.parse_condition();
                Some(self.parse_if_rest(cond, start_line))
            }
            Token::For => {
                // for i = expr to expr [step expr]
                //   body
                // next [i]
                self.advance();
                if self.peek() == &Token::Var {
                    self.advance(); // `for var i = …`
                }
                let var = self.expect_name("for")?;
                let mut vtype = if self.peek_is_as() || self.colon_starts_type() {
                    self.parse_type_annotation(&format!("variable '{var}'"))
                } else {
                    None
                };
                if !self.is_declared(&var) {
                    if self.explicit_types && vtype.is_none() {
                        self.errors.push(format!(
                            "line {}: 'explicit' mode: for-loop variable '{var}' has no type — use 'for {var}: byte = …'",
                            self.line
                        ));
                    }
                    vtype = vtype.or_else(|| Some(self.for_counter_type(&var)));
                }
                if let Some(t) = &vtype {
                    // the loop declares its counter: one more statement for the line map
                    self.declared_vars.insert(var.clone());
                    self.var_types.insert(var.clone(), t.clone());
                    if *t == VarType::Real {
                        self.real_names.insert(var.clone());
                    }
                    self.statement_lines.push(self.line);
                }
                if self.peek() == &Token::Assign {
                    self.advance();
                }
                let from = self.parse_expr();
                self.expect_to();
                let to = self.parse_expr();
                let step = if self.peek() == &Token::Step {
                    self.advance();
                    Some(self.parse_expr())
                } else {
                    None
                };
                self.check_for_range(&from, &to, &step);
                self.expect_newline();
                let body = self.parse_for_body(&var, start_line);
                let decl = vtype.map(|t| Stmt::VarDecl { name: var.clone(), vtype: Some(t), expr: Expr::Number(0) });
                let for_loop = Stmt::ForLoop { var, from, to, step, body };
                Some(match decl {
                    Some(decl) => Stmt::Block(vec![decl, for_loop]),
                    None => for_loop,
                })
            }
            Token::Loop => {
                self.advance();
                // loop i = expr to expr [step expr]
                if let Token::Ident(var) = self.peek().clone() {
                    self.advance();
                    if self.peek() == &Token::Assign {
                        if !self.is_declared(&var) {
                            self.errors.push(format!(
                                "line {}: loop variable '{}' is not declared (use 'var {}' first)",
                                self.line, var, var
                            ));
                        }
                        self.advance();
                        let from = self.parse_expr();
                        self.expect_to();
                        let to = self.parse_expr();
                        let step = if self.peek() == &Token::Step {
                            self.advance();
                            Some(self.parse_expr())
                        } else {
                            None
                        };
                        self.check_for_range(&from, &to, &step);
                        self.expect_newline();
                        let body = self.parse_body("loop", start_line);
                        return Some(Stmt::ForLoop {
                            var,
                            from,
                            to,
                            step,
                            body,
                        });
                    }
                    // fallthrough: treat ident as a statement inside loop 1
                    self.pos -= 1;
                }
                let count = if let Token::Number(n) = self.peek().clone() {
                    self.advance();
                    n.clamp(0, 255) as u8
                } else {
                    0
                }; // 0 = infinite loop
                self.expect_newline();
                let body = self.parse_body("loop", start_line);
                Some(Stmt::Loop(count, body))
            }
            Token::While => {
                self.advance();
                let cond = self.parse_condition();
                self.expect_newline();
                let body = self.parse_body("while", start_line);
                Some(Stmt::WhileLoop(cond, body))
            }
            Token::Times => {
                // times N ... end — counted loop (alias for loop N ... end)
                self.advance();
                let count = if let Token::Number(n) = self.peek().clone() {
                    self.advance();
                    n.clamp(0, 255) as u8
                } else {
                    self.syntax_error(format!("times: expected a number, got {}", self.found()));
                    0
                };
                self.expect_newline();
                let body = self.parse_body("times", start_line);
                Some(Stmt::Loop(count, body))
            }
            Token::Break => {
                if self.loop_depth == 0 {
                    self.syntax_error("'break' outside a loop");
                }
                self.advance();
                self.expect_newline();
                Some(Stmt::Break)
            }
            Token::Do => {
                self.advance();
                self.parse_do_loop()
            }
            // An `end` no block is waiting for, or a bare `end` in a QBasic
            // routine: QBasic program end.
            Token::End | Token::EndProgramMark => {
                self.advance();
                self.expect_newline();
                Some(Stmt::EndProgram)
            }
            Token::Continue => {
                if self.loop_depth == 0 {
                    self.syntax_error("'continue' outside a loop");
                }
                self.advance();
                self.expect_newline();
                Some(Stmt::Continue)
            }
            Token::Select => {
                self.advance();
                let qbasic = self.peek() == &Token::Case;
                if qbasic {
                    self.advance();
                }
                self.parse_select(qbasic, start_line)
            }
            Token::Cls => {
                self.advance();
                let fast = self.peek() == &Token::Fast;
                if fast {
                    self.advance();
                }
                self.expect_newline();
                Some(Stmt::Cls { fast })
            }
            Token::Graphics => {
                self.advance();
                let on = match self.peek() {
                    Token::On => {
                        self.advance();
                        true
                    }
                    Token::Off => {
                        self.advance();
                        false
                    }
                    _ => true,
                };
                let multi = if on && self.peek() == &Token::Multi {
                    self.advance();
                    true
                } else {
                    false
                };
                let block = if on && !multi && self.peek() == &Token::Block {
                    self.advance();
                    true
                } else {
                    false
                };
                // `double` is detected as a plain identifier (not a reserved keyword)
                // so it stays usable as a normal name elsewhere (e.g. fn double()).
                let dbuf = if on && !multi && !block {
                    if let Token::Ident(s) = self.peek() {
                        if s == "double" {
                            self.advance();
                            true
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                } else {
                    false
                };
                self.expect_newline();
                Some(Stmt::Graphics {
                    on,
                    multi,
                    block,
                    dbuf,
                })
            }
            Token::Flip => {
                self.advance();
                self.expect_newline();
                Some(Stmt::Flip)
            }
            Token::Display => {
                self.advance();
                let on = match self.peek() {
                    Token::On => {
                        self.advance();
                        true
                    }
                    Token::Off => {
                        self.advance();
                        false
                    }
                    _ => true,
                };
                self.expect_newline();
                Some(Stmt::Display { on })
            }
            Token::Sys => {
                self.advance();
                let addr = self.parse_addr();
                let arg = if self.peek() == &Token::Comma {
                    self.advance(); // consume ','
                    Some(self.parse_expr())
                } else {
                    None
                };
                self.expect_newline();
                Some(Stmt::Sys { addr, arg })
            }
            Token::IrqExit => {
                self.advance();
                self.expect_newline();
                Some(Stmt::IrqExit)
            }
            Token::Asm => {
                self.advance();
                let bytes = if self.peek() == &Token::LBrace {
                    self.advance(); // consume '{'
                    self.parse_asm_block()
                } else {
                    let bytes = self.parse_asm_line();
                    if bytes.is_empty() {
                        self.errors.push(format!("line {start_line}: asm: expected bytes or {{ … }}"));
                    }
                    bytes
                };
                Some(Stmt::AsmBytes(bytes))
            }
            Token::AsmSource(src, _) => {
                // asm { ... } block: raw source captured by the lexer, assembled at codegen time.
                // The constants it names (`const` so far) go in front of it as equates.
                let lower = src.to_lowercase();
                let words: std::collections::HashSet<&str> = lower
                    .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .filter(|w| !w.is_empty())
                    .collect();
                let mut head: Vec<String> = self
                    .consts
                    .iter()
                    .filter(|(name, _)| words.contains(name.as_str()))
                    .map(|(name, v)| format!("{} = ${:04X}", name, *v as u16))
                    .collect();
                head.sort();
                let src = if head.is_empty() { src.clone() } else { head.join("\n") + "\n" + src.as_str() };
                self.advance();
                Some(Stmt::AsmSource(src))
            }
            Token::NumStr => {
                self.advance();
                let var = self.expect_name("numstr")?;
                self.expect_comma();
                let addr = self.parse_addr();
                self.expect_newline();
                Some(Stmt::IntToStr { var, addr })
            }
            Token::Color => {
                self.advance();
                // color screen col, row, c — write color byte to $D800 + row*40 + col
                if self.peek() == &Token::Screen {
                    self.advance(); // consume 'screen'
                    let col = self.parse_expr();
                    self.expect_comma();
                    let row = self.parse_expr();
                    self.expect_comma();
                    let color = self.parse_expr();
                    self.expect_newline();
                    return Some(Stmt::ColorScreen { col, row, color });
                }
                let target = match self.peek() {
                    Token::Text => {
                        self.advance();
                        ColorTarget::Text
                    }
                    Token::Border => {
                        self.advance();
                        ColorTarget::Border
                    }
                    Token::Bg => {
                        self.advance();
                        ColorTarget::Bg
                    }
                    // `color pen N` — set the persistent hires draw color. Matched as
                    // a plain identifier so `pen` stays usable as a normal name elsewhere.
                    Token::Ident(name) if name.eq_ignore_ascii_case("pen") => {
                        self.advance();
                        ColorTarget::Pen
                    }
                    _ => ColorTarget::Text,
                };
                let expr = self.parse_expr();
                self.expect_newline();
                Some(Stmt::Color { target, expr })
            }
            Token::Sub => {
                let head = self.tokens.len() - self.pos;
                self.advance();
                let name = self.expect_name("sub")?;
                // parse optional parameter list: (p1, p2, ...)
                let params = self.parse_param_list();
                // Add sub parameters to declared_vars so they can be used in the body
                for (p, _) in &params {
                    self.declared_vars.insert(p.clone());
                }
                self.expect_newline();
                let body_start = self.pos;
                let body = self.parse_routine_body(&name, head, &params);
                self.record_calls(&name, body_start, self.pos);
                self.check_closed("sub", "end", start_line);
                if self.peek() == &Token::End {
                    self.advance();
                }
                self.expect_newline();
                Some(Stmt::SubDef(name, params, body))
            }
            Token::Fn => {
                let head = self.tokens.len() - self.pos;
                self.advance();
                let name = self.expect_name("fn")?;
                // parse optional parameter list: (p1, p2, ...)
                let params = self.parse_param_list();
                // Add fn parameters to declared_vars so they can be used in the body
                for (p, _) in &params {
                    self.declared_vars.insert(p.clone());
                }
                // parse optional return type: : type
                // (`fn f(a) : statement` — not a type — keeps the `:` a separator)
                let ret_type = if self.peek_is_as() || self.colon_starts_type() {
                    self.parse_type_annotation(&format!("function '{name}'"))
                } else {
                    if self.peek() == &Token::Colon {
                        self.advance();
                    }
                    None
                };
                let mut ret_type = ret_type.or_else(|| name.ends_with('$').then_some(VarType::Str));
                if ret_type == Some(VarType::Str) {
                    self.str_fns.insert(name.clone());
                }
                self.expect_newline();
                // QBasic return-by-name: `f = expr` inside the body stores into a
                // hidden result variable; `exit function` / falling off the end
                // returns it.
                let hidden = format!("{}__result", name);
                self.declared_vars.insert(hidden.clone());
                let outer_fn = self.fn_result.replace((name.clone(), hidden.clone(), false));
                let body_start = self.pos;
                let body_lines = self.statement_lines.len();
                let mut body = self.parse_routine_body(&name, head, &params);
                self.record_calls(&name, body_start, self.pos);
                if ret_type.is_none() && self.returns_string(&body) {
                    self.str_fns.insert(name.clone());
                    ret_type = Some(VarType::Str);
                }
                if self.wide_default && ret_type.is_none() && self.fn_gives_integer(&name) {
                    ret_type = Some(VarType::Int16);
                }
                let (_, _, used) = std::mem::replace(&mut self.fn_result, outer_fn).unwrap();
                if used {
                    let init = if ret_type == Some(VarType::Str) {
                        Expr::StringLit(String::new())
                    } else {
                        Expr::Number(0)
                    };
                    body.insert(
                        0,
                        Stmt::VarDecl {
                            name: hidden.clone(),
                            vtype: ret_type.clone(),
                            expr: init,
                        },
                    );
                    body.push(Stmt::Return(Some(Expr::Var(hidden))));
                    self.statement_lines.insert(body_lines, start_line);
                    self.statement_lines.push(self.line);
                }
                self.check_closed("fn", "end", start_line);
                if self.peek() == &Token::End {
                    self.advance();
                }
                self.expect_newline();
                Some(Stmt::FnDef(name, params, ret_type, body))
            }
            Token::Return => {
                self.advance();
                let expr = if self.at_stmt_end() {
                    None
                } else {
                    Some(self.parse_expr())
                };
                self.expect_newline();
                // `exit function` (→ bare return) inside a fn returns its result var
                let expr = match (expr, &mut self.fn_result) {
                    (None, Some((_, hidden, used))) => {
                        *used = true;
                        Some(Expr::Var(hidden.clone()))
                    }
                    (e, _) => e,
                };
                Some(Stmt::Return(expr))
            }
            Token::Const => {
                self.advance();
                let name = self.expect_name("const")?;
                if self.peek_is_as() || self.colon_starts_type() {
                    self.parse_type_annotation(&format!("constant '{name}'"));
                }
                if self.peek() == &Token::Assign {
                    self.advance();
                } else {
                    self.syntax_error(format!("const {name}: expected '=', got {}", self.found()));
                }
                let above_i16 = matches!(self.peek(), Token::Addr(_)) && matches!(self.peek2(), Token::Newline | Token::Eof | Token::Colon | Token::Comma);
                let val = fold_int_const(self.parse_expr());
                match &val {
                    Expr::Number(v) => {
                        self.consts.insert(name.clone(), *v);
                        if above_i16 {
                            // `print NAME` shows it unsigned (`parse_print_item`)
                            self.value_consts.insert(name.clone(), val.clone());
                        }
                    }
                    Expr::StringLit(_) => {
                        self.value_consts.insert(name.clone(), val.clone());
                    }
                    e => match fold_real_const(e) {
                        Some(v) => {
                            let q88 = (v * 256.0).round().clamp(0.0, 65535.0) as u16;
                            let real_only = !(0.0..256.0).contains(&v) || matches!(e, Expr::FixedLit(_, _, true));
                            self.value_consts.insert(name.clone(), Expr::FixedLit(q88, v, real_only));
                        }
                        None => self.syntax_error(format!("const {name}: the value must be a constant")),
                    },
                }
                self.end_declaration(Token::Const);
                Some(Stmt::Const(name, val))
            }
            Token::TypeKw => {
                // type TName                       (QBasic: TYPE TName … END TYPE)
                //   var x: int                     1 byte
                //   var hp: word = 100             2 bytes, default value
                //   var name: string * 12          13 bytes (fixed-length string)
                //   var pos: TPoint                a nested struct: pos.x, pos.y …
                //   speed AS INTEGER               QBasic field form
                // endtype | end type
                self.advance();
                let type_name = if let Token::Ident(n) = self.advance() {
                    n
                } else {
                    return self.reject_stmt("expected type name after 'type'");
                };
                self.expect_newline();
                let mut layout: Vec<StructField> = vec![];
                loop {
                    self.skip_newlines();
                    match self.peek().clone() {
                        Token::EndType | Token::Eof => break,
                        Token::Var | Token::Ident(_) => {
                            if self.peek() == &Token::Var {
                                self.advance();
                            }
                            let Token::Ident(fname) = self.advance() else {
                                self.errors.push(format!(
                                    "line {}: type '{}': expected a field name",
                                    self.line, type_name
                                ));
                                continue;
                            };
                            if self.peek() == &Token::Colon || self.peek_is_as() {
                                self.advance();
                            } else {
                                self.errors.push(format!(
                                    "line {}: type '{}': field '{}' needs a type (': int' or 'AS INTEGER')",
                                    self.line, type_name, fname
                                ));
                                self.expect_newline();
                                continue;
                            }
                            match self.parse_struct_field(&type_name, &fname) {
                                Ok(fs) => layout.extend(fs),
                                Err(e) => self.errors.push(format!("line {}: {e}", self.line)),
                            }
                            while !matches!(self.peek(), Token::Newline | Token::Eof | Token::EndType) {
                                self.advance();
                            }
                        }
                        _ => {
                            // Skip stray tokens inside the block.
                            self.advance();
                        }
                    }
                }
                if self.peek() == &Token::EndType {
                    self.advance();
                    self.expect_newline();
                } else {
                    self.check_closed("type", "endtype", start_line);
                }
                let fields: Vec<(String, VarType)> = layout
                    .iter()
                    .map(|f| {
                        let t = match f.kind {
                            super::ast::FieldKind::Int => VarType::Int,
                            super::ast::FieldKind::Word | super::ast::FieldKind::Integer => VarType::Word,
                            super::ast::FieldKind::Float => VarType::Float,
                            super::ast::FieldKind::Str(_) => VarType::Str,
                        };
                        (f.name.clone(), t)
                    })
                    .collect();
                // fields are reached with an 8-bit Y offset from the element start
                let size: u32 = layout.iter().map(|f| f.kind.width() as u32).sum();
                if size > 256 {
                    self.errors.push(format!(
                        "line {}: type '{}' is {} bytes; an element can be at most 256 bytes (shorten its string fields)",
                        self.line, type_name, size
                    ));
                }
                self.types.insert(type_name.clone(), fields.clone());
                self.struct_layouts.insert(type_name.clone(), layout);
                Some(Stmt::TypeDef {
                    name: type_name,
                    fields,
                })
            }
            Token::Label => {
                self.advance();
                let name = self.expect_name("label")?;
                self.expect_newline();
                Some(Stmt::Label(name))
            }
            Token::Goto => {
                self.advance();
                let name = self.expect_name("goto")?;
                let line = self.line;
                self.expect_newline();
                Some(Stmt::Goto(name, line))
            }
            Token::Gosub => {
                self.advance();
                let name = self.expect_name("gosub")?;
                let line = self.line;
                self.expect_newline();
                Some(Stmt::Gosub(name, line))
            }
            Token::Chardef => {
                self.advance();
                let id = self.expect_const("chardef: the id") as u8;
                // constants, newline / comma separated, until 'end'
                let bytes = self.parse_byte_rows("chardef", start_line);
                Some(Stmt::Chardef { id, bytes })
            }
            Token::Charset if matches!(self.peek2(), Token::On | Token::Off) => {
                self.advance();
                let on = matches!(self.advance(), Token::On);
                self.expect_newline();
                Some(Stmt::CharsetSwitch { on })
            }
            Token::Charset => {
                self.advance();
                let addr = self.expect_const("charset: the address") as u16;
                self.expect_newline();
                Some(Stmt::CharsetBase(addr))
            }
            Token::SpriteFrame => {
                self.advance();
                let id = self.parse_expr();
                self.expect_comma();
                let addr = self.parse_expr();
                let frame = if self.peek() == &Token::Comma {
                    self.advance();
                    Some(self.parse_expr())
                } else {
                    None
                };
                self.expect_newline();
                Some(Stmt::SpriteFrame { id, addr, frame })
            }
            Token::Map => {
                self.advance();
                match self.peek().clone() {
                    Token::Load => {
                        self.advance();
                        let filename = match self.advance() {
                            Token::StringLit(path) => path,
                            other => {
                                self.errors.push(format!(
                                    "line {}: map load expects a filename, got {}",
                                    self.line,
                                    token_label(&other)
                                ));
                                self.expect_newline();
                                return None;
                            }
                        };
                        // optional `, address`: place the map data there instead of inline
                        let address = if self.peek() == &Token::Comma {
                            self.advance();
                            match self.parse_expr() {
                                Expr::Number(value) => Some(value as u16),
                                _ => {
                                    self.errors.push(format!(
                                        "line {}: map load address must be a 16-bit constant",
                                        self.line
                                    ));
                                    None
                                }
                            }
                        } else {
                            None
                        };
                        self.expect_newline();
                        let mut stmt = self.parse_map_file(&filename);
                        if let Some(Stmt::MapLoad { address: slot, .. }) = stmt.as_mut() {
                            *slot = address;
                        }
                        stmt
                    }
                    Token::Ident(command) if command == "view" => {
                        self.advance();
                        let x = self.parse_expr();
                        self.expect_comma();
                        let y = self.parse_expr();
                        self.expect_newline();
                        Some(Stmt::MapView { x, y })
                    }
                    Token::Ident(command) if command == "draw" => {
                        self.advance();
                        let x = self.parse_expr();
                        self.expect_comma();
                        let y = self.parse_expr();
                        self.expect_newline();
                        Some(Stmt::MapDraw { x, y })
                    }
                    Token::Ident(command) if command == "set" => {
                        self.advance();
                        let x = self.parse_expr();
                        self.expect_comma();
                        let y = self.parse_expr();
                        self.expect_comma();
                        let tile = self.parse_expr();
                        self.expect_newline();
                        Some(Stmt::MapSet { x, y, tile })
                    }
                    Token::Color => {
                        self.advance();
                        let x = self.parse_expr();
                        self.expect_comma();
                        let y = self.parse_expr();
                        self.expect_comma();
                        let color = self.parse_expr();
                        self.expect_newline();
                        Some(Stmt::MapSetColor { x, y, color })
                    }
                    other => {
                        self.errors.push(format!(
                            "line {}: expected map load/draw/view/set/color, got {}",
                            self.line,
                            token_label(&other)
                        ));
                        self.expect_newline();
                        None
                    }
                }
            }
            Token::Koala => {
                self.advance();
                match self.peek().clone() {
                    Token::Load => {
                        self.advance();
                        let filename = match self.advance() {
                            Token::StringLit(path) => path,
                            other => {
                                self.errors.push(format!(
                                    "line {}: koala load expects a filename, got {}",
                                    self.line,
                                    token_label(&other)
                                ));
                                self.expect_newline();
                                return None;
                            }
                        };
                        self.expect_newline();
                        self.parse_koala_file(&filename)
                    }
                    Token::Ident(command) if command == "show" => {
                        self.advance();
                        self.expect_newline();
                        Some(Stmt::KoalaShow)
                    }
                    Token::Ident(command) if command == "hide" => {
                        self.advance();
                        self.expect_newline();
                        Some(Stmt::KoalaHide)
                    }
                    other => {
                        self.errors.push(format!(
                            "line {}: expected koala load/show/hide, got {}",
                            self.line,
                            token_label(&other)
                        ));
                        self.expect_newline();
                        None
                    }
                }
            }
            Token::Mplot => {
                self.advance();
                let x = self.parse_expr();
                self.expect_comma();
                let y = self.parse_expr();
                self.expect_comma();
                let color = self.parse_expr();
                self.expect_newline();
                Some(Stmt::Mplot { x, y, color })
            }
            Token::MLine => {
                self.advance();
                let x1 = self.parse_expr();
                self.expect_comma();
                let y1 = self.parse_expr();
                self.expect_comma();
                let x2 = self.parse_expr();
                self.expect_comma();
                let y2 = self.parse_expr();
                self.expect_comma();
                let color = self.parse_expr();
                self.expect_newline();
                Some(Stmt::MLine { x1, y1, x2, y2, color })
            }
            Token::MRect => {
                self.advance();
                let x1 = self.parse_expr();
                self.expect_comma();
                let y1 = self.parse_expr();
                self.expect_comma();
                let x2 = self.parse_expr();
                self.expect_comma();
                let y2 = self.parse_expr();
                self.expect_comma();
                let color = self.parse_expr();
                self.expect_newline();
                Some(Stmt::MRect { x1, y1, x2, y2, color })
            }
            Token::MCircle => {
                self.advance();
                let x = self.parse_expr();
                self.expect_comma();
                let y = self.parse_expr();
                self.expect_comma();
                let radius = self.parse_expr();
                self.expect_comma();
                let color = self.parse_expr();
                self.expect_newline();
                Some(Stmt::MCircle { x, y, radius, color })
            }
            Token::Music => {
                self.advance();
                match self.peek().clone() {
                    Token::Play => {
                        self.advance();
                        let song = match self.peek() {
                            _ if self.at_stmt_end() => Expr::Number(0),
                            _ => self.parse_expr(),
                        };
                        self.expect_newline();
                        Some(Stmt::MusicPlay(song))
                    }
                    Token::Stop => {
                        self.advance();
                        self.expect_newline();
                        Some(Stmt::MusicStop)
                    }
                    Token::Pause => {
                        self.advance();
                        self.expect_newline();
                        Some(Stmt::MusicPause)
                    }
                    Token::Resume => {
                        self.advance();
                        self.expect_newline();
                        Some(Stmt::MusicResume)
                    }
                    _ => {
                        let message = format!("music: expected play, stop, pause or resume, got {}", self.found());
                        self.reject_stmt(&message)
                    }
                }
            }
            Token::OnErr => {
                self.advance();
                // Optional 'goto' keyword
                if self.peek() == &Token::Goto {
                    self.advance();
                }
                let name = self.expect_name("onerr goto")?;
                let line = self.line;
                self.expect_newline();
                Some(Stmt::OnErrGoto(name, line))
            }
            Token::Poke => {
                self.advance();
                let addr = self.parse_expr();
                self.expect_comma();
                let val = self.parse_expr();
                self.expect_newline();
                Some(Stmt::Poke(addr, val))
            }
            Token::Poke16 => {
                self.advance();
                let addr = self.parse_expr();
                self.expect_comma();
                let val = self.parse_expr();
                self.expect_newline();
                Some(Stmt::Poke16(addr, val))
            }
            Token::Open => {
                self.advance();
                let channel = self.parse_expr();
                self.expect_comma();
                let device = self.parse_expr();
                self.expect_comma();
                let secondary = self.parse_expr();
                let filename = if self.peek() == &Token::Comma {
                    self.advance();
                    if let Token::StringLit(s) = self.peek().clone() {
                        self.advance();
                        Some(s)
                    } else {
                        None
                    }
                } else {
                    None
                };
                self.expect_newline();
                Some(Stmt::Open {
                    channel,
                    device,
                    secondary,
                    filename,
                })
            }
            Token::Close => {
                self.advance();
                let channel = self.parse_expr();
                self.expect_newline();
                Some(Stmt::Close(channel))
            }
            Token::PrintHash => {
                self.advance();
                let channel = self.parse_expr();
                if self.peek() == &Token::Comma {
                    self.advance();
                }
                let mut args = vec![];
                if !matches!(self.peek(), Token::Newline | Token::Eof | Token::Colon) {
                    args.push(self.parse_expr());
                    while self.peek() == &Token::Comma {
                        self.advance();
                        if !matches!(self.peek(), Token::Newline | Token::Eof | Token::Colon) {
                            args.push(self.parse_expr());
                        }
                    }
                }
                self.expect_newline();
                Some(Stmt::PrintHash { channel, args })
            }
            Token::Rect => {
                self.advance();
                let mode = if matches!(self.peek(), Token::Erase) {
                    self.advance();
                    1u8
                } else if matches!(self.peek(), Token::Xor) {
                    self.advance();
                    2u8
                } else {
                    0u8
                };
                let x1 = self.parse_expr();
                self.expect_comma();
                let y1 = self.parse_expr();
                self.expect_comma();
                let x2 = self.parse_expr();
                self.expect_comma();
                let y2 = self.parse_expr();
                self.expect_newline();
                Some(match mode {
                    1 => Stmt::RectErase(x1, y1, x2, y2),
                    2 => Stmt::RectXor(x1, y1, x2, y2),
                    _ => Stmt::Rect(x1, y1, x2, y2),
                })
            }
            Token::Plot => {
                self.advance();
                if matches!(self.peek(), Token::Erase) {
                    self.advance();
                    let x = self.parse_expr();
                    self.expect_comma();
                    let y = self.parse_expr();
                    self.expect_newline();
                    Some(Stmt::PlotErase(x, y))
                } else if matches!(self.peek(), Token::Xor) {
                    self.advance();
                    let x = self.parse_expr();
                    self.expect_comma();
                    let y = self.parse_expr();
                    self.expect_newline();
                    Some(Stmt::PlotXor(x, y))
                } else {
                    let x = self.parse_expr();
                    self.expect_comma();
                    let y = self.parse_expr();
                    self.expect_newline();
                    Some(Stmt::Plot(x, y))
                }
            }
            Token::Plot4 => {
                self.advance();
                if matches!(self.peek(), Token::Erase) {
                    self.advance();
                    let x = self.parse_expr();
                    self.expect_comma();
                    let y = self.parse_expr();
                    self.expect_newline();
                    Some(Stmt::Plot4Erase(x, y))
                } else {
                    let x = self.parse_expr();
                    self.expect_comma();
                    let y = self.parse_expr();
                    self.expect_newline();
                    Some(Stmt::Plot4(x, y))
                }
            }
            Token::Paint => {
                self.advance();
                let x = self.parse_expr();
                self.expect_comma();
                let y = self.parse_expr();
                self.expect_newline();
                Some(Stmt::Paint(x, y))
            }
            Token::Circle => {
                self.advance();
                let x = self.parse_expr();
                self.expect_comma();
                let y = self.parse_expr();
                self.expect_comma();
                let radius = self.parse_expr();
                self.expect_newline();
                Some(Stmt::Circle { x, y, radius })
            }
            Token::Circle4 => {
                self.advance();
                let x = self.parse_expr();
                self.expect_comma();
                let y = self.parse_expr();
                self.expect_comma();
                let radius = self.parse_expr();
                self.expect_newline();
                Some(Stmt::Circle4 { x, y, radius })
            }
            Token::Line => {
                self.advance();
                let mode = if matches!(self.peek(), Token::Erase) {
                    self.advance();
                    1u8
                } else if matches!(self.peek(), Token::Xor) {
                    self.advance();
                    2u8
                } else {
                    0u8
                };
                let x1 = self.parse_expr();
                self.expect_comma();
                let y1 = self.parse_expr();
                self.expect_comma();
                let x2 = self.parse_expr();
                self.expect_comma();
                let y2 = self.parse_expr();
                self.expect_newline();
                Some(match mode {
                    1 => Stmt::LineErase { x1, y1, x2, y2 },
                    2 => Stmt::LineXor { x1, y1, x2, y2 },
                    _ => Stmt::Line { x1, y1, x2, y2 },
                })
            }
            Token::Gcls => {
                self.advance();
                self.expect_newline();
                Some(Stmt::Gcls)
            }
            Token::Bye => {
                self.advance();
                self.expect_newline();
                Some(Stmt::Bye)
            }
            Token::Incbin => {
                self.advance();
                if let Token::StringLit(path) = self.peek().clone() {
                    self.advance();
                    let address = if self.peek() == &Token::Comma {
                        self.advance();
                        match self.parse_expr() {
                            Expr::Number(value) => Some(value as u16),
                            _ => {
                                self.errors
                                    .push("incbin: address must be a 16-bit constant".to_string());
                                None
                            }
                        }
                    } else {
                        None
                    };
                    // optional `, skip [, len]`: drop a header / take only a slice of the file
                    let mut skip = 0usize;
                    let mut take: Option<usize> = None;
                    if address.is_some() && self.peek() == &Token::Comma {
                        self.advance();
                        match self.parse_expr() {
                            Expr::Number(value) if value >= 0 => skip = value as usize,
                            _ => self
                                .errors
                                .push("incbin: skip must be a constant".to_string()),
                        }
                        if self.peek() == &Token::Comma {
                            self.advance();
                            match self.parse_expr() {
                                Expr::Number(value) if value >= 0 => take = Some(value as usize),
                                _ => self
                                    .errors
                                    .push("incbin: length must be a constant".to_string()),
                            }
                        }
                    }
                    self.expect_newline();
                    let resolved = self
                        .base_dir
                        .as_ref()
                        .map(|base| base.join(&path))
                        .unwrap_or_else(|| std::path::PathBuf::from(&path));
                    match std::fs::read(&resolved) {
                        Ok(mut data) => {
                            if skip > data.len() {
                                self.errors.push(format!(
                                    "incbin '{}': skip {} is beyond the {} byte file",
                                    path,
                                    skip,
                                    data.len()
                                ));
                            }
                            data.drain(..skip.min(data.len()));
                            if let Some(len) = take {
                                data.truncate(len);
                            }
                            Some(Stmt::Incbin {
                                path,
                                data,
                                address,
                            })
                        }
                        Err(error) => {
                            self.errors.push(format!(
                                "incbin: cannot read '{}': {}",
                                resolved.display(),
                                error
                            ));
                            None
                        }
                    }
                } else {
                    self.errors
                        .push("incbin expects a quoted filename".to_string());
                    self.expect_newline();
                    None
                }
            }
            Token::Sid => {
                self.advance();
                match self.peek().clone() {
                    Token::Volume => {
                        self.advance();
                        let expr = self.parse_expr();
                        self.expect_newline();
                        Some(Stmt::SidVolume(expr))
                    }
                    Token::Ident(ref s) if s == "stop" => {
                        self.advance();
                        self.expect_newline();
                        Some(Stmt::SidStop)
                    }
                    Token::Stop => {
                        self.advance();
                        self.expect_newline();
                        Some(Stmt::SidStop)
                    }
                    _ => {
                        self.errors
                            .push("sid: expected 'volume N' or 'stop'".to_string());
                        self.expect_newline();
                        None
                    }
                }
            }
            Token::Load => {
                self.advance();
                // `load sid "filename.sid"` — embed SID music at native load address
                if self.peek() == &Token::Sid {
                    self.advance(); // consume 'sid'
                    let filename = if let Token::StringLit(s) = self.peek().clone() {
                        self.advance();
                        s
                    } else {
                        self.errors
                            .push("load sid: expected a filename string".to_string());
                        self.expect_newline();
                        return None;
                    };
                    // Optional: load sid "file.sid", $2000  — override the SID header's load address
                    let override_addr: Option<u16> = if self.peek() == &Token::Comma {
                        self.advance();
                        Some(self.parse_addr())
                    } else {
                        None
                    };
                    self.expect_newline();
                    return self.parse_load_sid(&filename, override_addr);
                }
                let filename = self.expect_filename("load")?;
                let addr = if self.peek() == &Token::Comma {
                    self.advance();
                    Some(self.parse_expr())
                } else {
                    None
                };
                self.expect_newline();
                Some(Stmt::Load { filename, addr })
            }
            Token::Chain => {
                // `chain "FILE" [, device]` — load another program over this one and RUN it
                self.advance();
                let filename = if let Token::StringLit(s) = self.peek().clone() {
                    self.advance();
                    s
                } else {
                    self.errors
                        .push("chain: expected a filename string, e.g. chain \"GAME\"".to_string());
                    self.expect_newline();
                    return None;
                };
                if filename.is_empty() || filename.chars().count() > 16 {
                    self.errors.push(format!(
                        "chain: the filename must be 1-16 characters, got {:?}",
                        filename
                    ));
                }
                let device = if self.peek() == &Token::Comma {
                    self.advance();
                    Some(self.parse_expr())
                } else {
                    None
                };
                self.expect_newline();
                Some(Stmt::Chain { filename, device })
            }
            Token::Save => {
                self.advance();
                let filename = self.expect_filename("save")?;
                let (addr, len) = if self.peek() == &Token::Comma {
                    self.advance();
                    let a = self.parse_expr();
                    self.expect_comma();
                    let l = self.parse_expr();
                    (Some(a), Some(l))
                } else {
                    self.syntax_error("save needs an address and a length: save \"NAME\", addr, len");
                    (None, None)
                };
                self.expect_newline();
                Some(Stmt::Save {
                    filename,
                    addr,
                    len,
                })
            }
            Token::Cursor => {
                self.advance();
                let x = self.parse_expr();
                self.expect_comma();
                let y = self.parse_expr();
                self.expect_newline();
                Some(Stmt::Cursor { x, y })
            }
            Token::Repeat => {
                self.advance();
                self.expect_newline();
                self.skip_newlines();
                let mut body = vec![];
                self.loop_depth += 1;
                while !matches!(self.peek(), Token::Until | Token::Eof) {
                    if let Some(s) = self.parse_stmt() {
                        body.push(s);
                    }
                    self.skip_newlines();
                }
                self.loop_depth -= 1;
                if self.peek() == &Token::Eof {
                    self.check_closed("repeat", "until", start_line);
                    return None;
                }
                self.advance(); // until
                let cond = self.parse_condition();
                self.expect_newline();
                Some(Stmt::RepeatLoop(body, cond))
            }
            Token::Input => {
                self.advance();
                // optional string prompt followed by comma
                let prompt = if let Token::StringLit(s) = self.peek().clone() {
                    self.advance();
                    // `input "prompt", x` or QBasic `input "prompt"; x`
                    if matches!(self.peek(), Token::Comma | Token::Semicolon) {
                        self.advance();
                    }
                    Some(s)
                } else {
                    None
                };
                let var = if let Token::Ident(name) = self.peek().clone() {
                    self.advance();
                    if !self.is_declared(&name) {
                        self.errors.push(format!(
                            "line {}: variable '{}' is not declared (use 'var {}' first)",
                            self.line, name, name
                        ));
                    }
                    name
                } else {
                    self.expect_name("input")? // reports the error
                };
                // `input t(i)` / `input t[i, j]`: read into a hidden variable of
                // the element type, then store it into the element
                self.paren_index_to_brackets(&var);
                if self.peek() == &LBracket {
                    self.advance();
                    let indices = self.parse_index_exprs();
                    let idx = self.fold_flat_index(&var, indices);
                    self.expect_newline();
                    let Some(elem) = self.array_elem_types.get(&var).cloned() else {
                        self.errors.push(format!(
                            "line {}: 'input {}(…)': not an array of numbers or strings",
                            self.line, var
                        ));
                        return None;
                    };
                    let hidden = format!("input__{}", var);
                    self.declared_vars.insert(hidden.clone());
                    let init = if elem == VarType::Str {
                        Expr::StringLit(String::new())
                    } else {
                        Expr::Number(0)
                    };
                    // three statements for codegen's line map (parse_stmt pushed one)
                    self.statement_lines.push(self.line);
                    self.statement_lines.push(self.line);
                    return Some(Stmt::Block(vec![
                        Stmt::VarDecl { name: hidden.clone(), vtype: Some(elem), expr: init },
                        Stmt::Input { prompt, var: hidden.clone() },
                        Stmt::ArraySet(var, idx, Expr::Var(hidden)),
                    ]));
                }
                self.expect_newline();
                Some(Stmt::Input { prompt, var })
            }
            Token::Fill => {
                self.advance();
                // fill screen val — fill screen RAM $0400-$07FF with val
                if self.peek() == &Token::Screen {
                    self.advance();
                    let val = self.parse_expr();
                    self.expect_newline();
                    return Some(Stmt::FillScreen(val));
                }
                // fill color val — fill color RAM $D800-$DBFF with val
                if self.peek() == &Token::Color {
                    self.advance();
                    let val = self.parse_expr();
                    self.expect_newline();
                    return Some(Stmt::FillColor(val));
                }
                let addr = self.parse_expr();
                self.expect_comma();
                let len = self.parse_expr();
                self.expect_comma();
                let val = self.parse_expr();
                self.expect_newline();
                Some(Stmt::Fill { addr, len, val })
            }
            Token::Memcopy => {
                self.advance();
                let src = self.parse_expr();
                self.expect_comma();
                let dst = self.parse_expr();
                self.expect_comma();
                let len = self.parse_expr();
                self.expect_newline();
                Some(Stmt::Memcopy { src, dst, len })
            }
            Token::DrawMem => {
                self.advance();
                let src = self.parse_expr();
                self.expect_comma();
                let dst = self.parse_expr();
                self.expect_comma();
                let width = self.parse_expr();
                self.expect_comma();
                let height = self.parse_expr();
                self.expect_comma();
                let stride = self.parse_expr();
                self.expect_newline();
                Some(Stmt::DrawMem {
                    src,
                    dst,
                    width,
                    height,
                    stride,
                })
            }
            Token::Irq => {
                self.advance();
                self.skip_var_check = true;
                let handler = self.parse_expr();
                self.skip_var_check = false;
                let line = if self.peek() == &Token::Comma {
                    self.advance();
                    Some(self.parse_expr())
                } else {
                    None
                };
                self.expect_newline();
                Some(Stmt::Irq { handler, line })
            }
            Token::Nmi => {
                self.advance();
                self.skip_var_check = true;
                let handler = self.parse_expr();
                self.skip_var_check = false;
                self.expect_newline();
                Some(Stmt::Nmi { handler })
            }
            Token::NmiExit => {
                self.advance();
                self.expect_newline();
                Some(Stmt::NmiExit)
            }
            Token::CiaTimer => {
                self.advance();
                let period = self.parse_expr();
                self.expect_comma();
                self.skip_var_check = true;
                let handler = self.parse_expr();
                self.skip_var_check = false;
                self.expect_newline();
                Some(Stmt::CiaTimer { period, handler })
            }
            Token::Scroll => {
                self.advance();
                if let Token::Ident(ref s) = self.peek().clone() {
                    if s == "row" {
                        self.advance();
                        let row = self.parse_expr();
                        let dir = match self.peek().clone() {
                            Token::Ident(ref d) if d == "left" => {
                                self.advance();
                                "left"
                            }
                            Token::Ident(ref d) if d == "right" => {
                                self.advance();
                                "right"
                            }
                            _ => "left",
                        };
                        self.expect_newline();
                        if dir == "left" {
                            return Some(Stmt::ScrollRowLeft(row));
                        }
                        return self.reject_stmt("scroll row currently supports only 'left'");
                    }
                }
                // next token is 'x' or 'y' as Ident
                let dir = match self.peek().clone() {
                    Token::Ident(ref s) if s == "x" => {
                        self.advance();
                        'x'
                    }
                    Token::Ident(ref s) if s == "y" => {
                        self.advance();
                        'y'
                    }
                    _ => 'x', // default
                };
                let val = self.parse_expr();
                let mode = match self.peek().clone() {
                    Token::Ident(ref s) if s == "narrow" => {
                        self.advance();
                        Some(false)
                    }
                    Token::Ident(ref s) if s == "wide" => {
                        self.advance();
                        Some(true)
                    }
                    _ => None,
                };
                self.expect_newline();
                if dir == 'x' {
                    if let Some(wide) = mode {
                        Some(Stmt::ScrollXMode { value: val, wide })
                    } else {
                        Some(Stmt::ScrollX(val))
                    }
                } else {
                    Some(Stmt::ScrollY(val))
                }
            }
            Token::Palette => {
                self.advance();
                let stmt = self.parse_palette();
                self.expect_newline();
                stmt
            }
            Token::Speed => {
                self.advance();
                // speed max  → index 15 (fastest)
                // speed off  → index 0 (1 MHz, = off turbo)
                // speed N    → N in MHz for constants; raw index for variables
                let expr = match self.peek() {
                    Token::Max => {
                        self.advance();
                        Expr::Number(48)
                    } // 48+ MHz → index 15
                    Token::Off => {
                        self.advance();
                        Expr::Number(0)
                    } // 0 MHz → index 0 (1 MHz)
                    _ => self.parse_expr(),
                };
                self.expect_newline();
                Some(Stmt::Speed(expr))
            }
            Token::Badlines => {
                self.advance();
                let on = match self.peek() {
                    Token::On => {
                        self.advance();
                        true
                    }
                    Token::Off => {
                        self.advance();
                        false
                    }
                    _ => true,
                };
                self.expect_newline();
                Some(Stmt::Badlines(on))
            }
            Token::Lowercase => {
                self.advance();
                self.expect_newline();
                Some(Stmt::Lowercase)
            }
            Token::Uppercase => {
                self.advance();
                self.expect_newline();
                Some(Stmt::Uppercase)
            }
            Token::Data => {
                self.advance();
                // `data arr: v, v, …` — initial contents of a declared array. A plain
                // `data` line only takes numbers, so an identifier + colon is unambiguous.
                let target = match (self.peek().clone(), self.peek2()) {
                    (Token::Ident(name), Token::Colon) => {
                        self.advance();
                        self.advance();
                        Some(name)
                    }
                    _ => None,
                };
                let mut items = vec![];
                loop {
                    match self.peek().clone() {
                        Token::Number(n) => {
                            self.advance();
                            items.push(Expr::Number(n));
                        }
                        Token::Minus if matches!(self.peek2(), Token::Number(_)) => {
                            self.advance();
                            if let Token::Number(n) = self.advance() {
                                items.push(Expr::Number(n.wrapping_neg()));
                            }
                        }
                        Token::Ident(c) if self.consts.contains_key(&c) => {
                            self.advance();
                            items.push(Expr::Number(self.consts[&c]));
                        }
                        Token::Addr(n) => {
                            self.advance();
                            items.push(Expr::Number(n as i16));
                        }
                        _ => {
                            self.syntax_error(format!("data: expected a number, got {}", self.found()));
                            break;
                        }
                    }
                    if self.peek() != &Token::Comma {
                        break;
                    }
                    self.advance();
                    // a list may go on after its last comma on the next `data` line
                    if self.at_stmt_end() {
                        break;
                    }
                }
                if items.is_empty() {
                    self.syntax_error(format!("data: expected a number, got {}", self.found()));
                }
                self.expect_newline();
                match target {
                    Some(name) => Some(Stmt::ArrayData(name, items)),
                    None => Some(Stmt::Data(items)),
                }
            }
            Token::Read => {
                self.advance();
                let target = self.expect_target("read")?;
                // `read a, b`: the next one is a statement of its own
                self.end_declaration(Token::Read);
                Some(match target {
                    Target::Var(name) => Stmt::Read(name),
                    target => {
                        let hidden = format!("read__{}", target.name());
                        self.declared_vars.insert(hidden.clone());
                        self.statement_lines.push(self.line);
                        self.statement_lines.push(self.line);
                        Stmt::Block(vec![
                            Stmt::VarDecl { name: hidden.clone(), vtype: Some(VarType::Int), expr: Expr::Number(0) },
                            Stmt::Read(hidden.clone()),
                            target.set(Expr::Var(hidden)),
                        ])
                    }
                })
            }
            Token::Wait => {
                self.advance();
                // wait key — blocking wait until a key is pressed (KERNAL $FFE4 loop)
                if let Token::Ident(k) = self.peek().clone() {
                    if k == "key" {
                        self.advance(); // consume 'key'
                        self.expect_newline();
                        return Some(Stmt::WaitGetch);
                    }
                }
                let raster_target = matches!(self.peek(), Token::Raster);
                if raster_target {
                    self.advance();
                } // consume 'raster'
                let value = self.parse_expr();
                self.expect_newline();
                Some(Stmt::Wait {
                    raster_target,
                    value,
                })
            }
            Token::Delay => {
                self.advance();
                let value = self.parse_expr();
                self.expect_newline();
                Some(Stmt::Delay(value))
            }
            Token::Sound => {
                self.advance();
                let channel = self.parse_expr();
                self.expect_comma();
                let freq = self.parse_expr();
                self.expect_comma();
                let duration = self.parse_expr();
                self.expect_newline();
                Some(Stmt::Sound {
                    channel,
                    freq,
                    duration,
                })
            }
            Token::Org => {
                self.advance();
                let addr = self.expect_const("org: the address") as u16;
                self.expect_newline();
                Some(Stmt::Org(addr))
            }
            Token::Tune => {
                self.advance();
                return self.parse_tune_block();
            }
            Token::Sfx => {
                self.advance();
                let channel = self.parse_expr();
                self.expect_comma();
                let freq = self.parse_expr();
                self.expect_comma();
                let frames = self.parse_expr();
                let wave = if self.peek() == &Token::Comma {
                    self.advance();
                    Some(self.parse_expr())
                } else {
                    None
                };
                self.expect_newline();
                Some(Stmt::Sfx {
                    channel,
                    freq,
                    frames,
                    wave,
                })
            }
            Token::Sprite => {
                self.advance();
                match self.peek() {
                    Token::On => {
                        self.advance();
                        let id = self.parse_expr();
                        self.expect_newline();
                        Some(Stmt::SpriteOn { id })
                    }
                    Token::Off => {
                        self.advance();
                        let id = self.parse_expr();
                        self.expect_newline();
                        Some(Stmt::SpriteOff { id })
                    }
                    Token::Color => {
                        self.advance();
                        let id = self.parse_expr();
                        self.expect_comma();
                        let color = self.parse_expr();
                        self.expect_newline();
                        Some(Stmt::SpriteColor { id, color })
                    }
                    // `sprite multi` and `sprite multicolor` (the manual's spelling)
                    Token::Multi => {
                        self.advance();
                        let id = self.parse_expr();
                        self.expect_comma();
                        let on = self.expect_on_off("sprite multicolor");
                        self.expect_newline();
                        Some(Stmt::SpriteMulticolor { id, on })
                    }
                    Token::Ident(word) if word == "multicolor" => {
                        self.advance();
                        let id = self.parse_expr();
                        self.expect_comma();
                        let on = self.expect_on_off("sprite multicolor");
                        self.expect_newline();
                        Some(Stmt::SpriteMulticolor { id, on })
                    }
                    Token::Expand => {
                        self.advance();
                        // next token: ident "x" or "y"
                        let axis_x = match self.peek().clone() {
                            Token::Ident(s) if s == "x" || s == "y" => {
                                self.advance();
                                s == "x"
                            }
                            _ => {
                                self.syntax_error(format!("sprite expand: expected 'x' or 'y', got {}", self.found()));
                                true
                            }
                        };
                        let id = self.parse_expr();
                        self.expect_comma();
                        let on = self.expect_on_off("sprite expand");
                        self.expect_newline();
                        if axis_x {
                            Some(Stmt::SpriteExpandX { id, on })
                        } else {
                            Some(Stmt::SpriteExpandY { id, on })
                        }
                    }
                    Token::Priority => {
                        self.advance();
                        let id = self.parse_expr();
                        self.expect_comma();
                        let on = self.expect_on_off("sprite priority");
                        self.expect_newline();
                        Some(Stmt::SpritePriority { id, on })
                    }
                    _ => {
                        let id = self.parse_expr();
                        self.expect_comma();
                        let x = self.parse_expr();
                        self.expect_comma();
                        let y = self.parse_expr();
                        let data_addr = if self.peek() == &Token::Comma {
                            self.advance();
                            Some(self.parse_expr())
                        } else {
                            None
                        };
                        self.expect_newline();
                        Some(Stmt::Sprite {
                            id,
                            x,
                            y,
                            data_addr,
                        })
                    }
                }
            }
            Token::Sprdef => {
                self.advance();
                let id = self.expect_const("sprdef: the id") as u8;
                // constants, newline / comma separated, until 'end'
                let bytes = self.parse_byte_rows("sprdef", start_line);
                Some(Stmt::SpriteDef { id, bytes })
            }
            Token::Reu => {
                self.advance();
                // parse op: stash / fetch / swap
                let op = match self.peek() {
                    Token::Stash => crate::compiler::ast::ReuOp::Stash,
                    Token::Fetch => crate::compiler::ast::ReuOp::Fetch,
                    Token::Ident(w) if w == "swap" => crate::compiler::ast::ReuOp::Swap,
                    _ => {
                        let message = format!("reu: expected 'stash', 'fetch' or 'swap', got {}", self.found());
                        return self.reject_stmt(&message);
                    }
                };
                self.advance();
                let c64_addr = self.parse_expr();
                self.expect_comma();
                let reu_bank = self.parse_expr();
                self.expect_comma();
                let reu_addr = self.parse_expr();
                self.expect_comma();
                let length = self.parse_expr();
                self.expect_newline();
                Some(Stmt::Reu {
                    op,
                    c64_addr,
                    reu_bank,
                    reu_addr,
                    length,
                })
            }
            Token::Waitkey => {
                self.advance();
                if self.peek() == &Token::LParen {
                    self.advance();
                } // skip (
                if self.peek() == &Token::RParen {
                    self.advance();
                } // skip )
                self.expect_newline();
                Some(Stmt::WaitKey)
            }
            Token::Call => {
                self.advance();
                let name = self.expect_name("call")?;
                let mut args = vec![];
                if self.peek() == &Token::LParen {
                    self.advance(); // (
                    args = self.parse_call_args();
                }
                self.note_call(&name, args.len());
                let line = self.line;
                self.expect_newline();
                Some(Stmt::Call(name, args, line))
            }
            _ => {
                self.syntax_error(format!("unexpected {}", token_label(self.peek())));
                self.advance();
                while !matches!(self.peek(), Token::Newline | Token::Eof) {
                    self.advance();
                }
                self.expect_newline();
                None
            }
        }
    }

    fn parse_expr(&mut self) -> Expr {
        let e = self.parse_or();
        fold_const_expr(e)
    }

    fn parse_or(&mut self) -> Expr {
        let mut left = self.parse_and();
        loop {
            let op = match self.peek() {
                Token::Or => BinOp::Or,
                Token::Xor => BinOp::Xor,
                _ => break,
            };
            self.advance();
            let right = self.parse_and();
            left = Expr::BinOp(Box::new(left), op, Box::new(right));
        }
        left
    }

    fn parse_and(&mut self) -> Expr {
        let mut left = self.parse_shift();
        loop {
            if matches!(self.peek(), Token::And) {
                self.advance();
                let right = self.parse_shift();
                left = Expr::BinOp(Box::new(left), BinOp::And, Box::new(right));
            } else {
                break;
            }
        }
        left
    }

    fn parse_shift(&mut self) -> Expr {
        let mut left = self.parse_unary();
        loop {
            let op = match self.peek() {
                Token::Shl => BinOp::Shl,
                Token::Shr => BinOp::Shr,
                _ => break,
            };
            self.advance();
            let right = self.parse_unary();
            left = Expr::BinOp(Box::new(left), op, Box::new(right));
        }
        left
    }

    fn parse_unary(&mut self) -> Expr {
        if matches!(self.peek(), Token::Not) {
            self.advance();
            return Expr::Not(Box::new(self.parse_unary()));
        }
        // A leading `-` binds to its operand (`parse_power`): `-5 - 3` is -8.
        // (Before 1.6.4 it negated the whole rest: -(5 - 3) = -2.)
        self.parse_comparison()
    }

    fn parse_comparison(&mut self) -> Expr {
        let mut left = self.parse_additive();
        loop {
            let op = match self.peek() {
                Token::Eq => BinOp::Eq,
                Token::Assign => BinOp::Eq, // BASIC: `if x = 3`, `print x = 3`
                Token::NotEq => BinOp::NotEq,
                Token::Lt => BinOp::Lt,
                Token::Gt => BinOp::Gt,
                Token::LtEq => BinOp::LtEq,
                Token::GtEq => BinOp::GtEq,
                _ => break,
            };
            self.advance();
            let right = self.parse_additive();
            left = Expr::BinOp(Box::new(left), op, Box::new(right));
        }
        left
    }

    fn parse_additive(&mut self) -> Expr {
        let mut left = self.parse_multiplicative();
        loop {
            let op = match self.peek() {
                Token::Plus => BinOp::Add,
                Token::Minus => BinOp::Sub,
                _ => break,
            };
            self.advance();
            let right = self.parse_multiplicative();
            // Compile-time string concatenation: "A" + "B" → "AB"
            if let (Expr::StringLit(a), BinOp::Add, Expr::StringLit(b)) = (&left, &op, &right) {
                left = Expr::StringLit(a.clone() + b);
            } else {
                left = Expr::BinOp(Box::new(left), op, Box::new(right));
            }
        }
        left
    }

    /// `a ^ b` (right associative, binds tighter than unary minus: `-2^2` = -4).
    fn parse_power(&mut self) -> Expr {
        if matches!(self.peek(), Token::Minus) {
            self.advance();
            return match self.parse_power() {
                Expr::Number(n) => Expr::Number(n.wrapping_neg()),
                inner => Expr::BinOp(Box::new(Expr::Number(0)), BinOp::Sub, Box::new(inner)),
            };
        }
        let base = self.parse_primary();
        if matches!(self.peek(), Token::Caret) {
            self.advance();
            let exp = self.parse_power();
            return Expr::BinOp(Box::new(base), BinOp::Pow, Box::new(exp));
        }
        base
    }

    fn parse_multiplicative(&mut self) -> Expr {
        let mut left = self.parse_power();
        loop {
            let op = match self.peek() {
                Token::Star => BinOp::Mul,
                Token::Slash => BinOp::Div,
                Token::Mod => BinOp::Mod,
                _ => break,
            };
            self.advance();
            let right = self.parse_power();
            left = Expr::BinOp(Box::new(left), op, Box::new(right));
        }
        left
    }

    fn parse_primary(&mut self) -> Expr {
        let is_name = matches!(self.peek(), Token::Ident(_));
        let opens = match self.peek() {
            Token::LParen => true,
            Token::Number(_) | Token::Addr(_) | Token::FixedLit(..) | Token::StringLit(_) => false,
            _ => self.peek2() == &Token::LParen,
        };
        let e = self.parse_primary_inner();
        // `name(…)` may also be an array element with a field after it
        if opens
            && (!is_name || matches!(e, Expr::FnCall(..)))
            && !matches!(self.tokens.get(self.pos.wrapping_sub(1)), Some(Token::RParen | Token::RBracket))
        {
            self.syntax_error("missing ')'");
        }
        e
    }

    /// `instr(a, b)`, `ucase$(s)`, `inkey$` …: a call of a `PRELUDE` function, unless the
    /// program has something of that name.
    fn prelude_call(&mut self, name: &str) -> Option<Expr> {
        let &(name, _) = PRELUDE.iter().find(|(n, _)| *n == name)?;
        if self.is_declared(name) || self.fn_names.contains(name) {
            return None;
        }
        let mut args = vec![];
        if self.peek() == &Token::LParen {
            self.advance();
            args = self.parse_call_args();
        } else if name != "inkey$" {
            self.syntax_error(format!("{name}: expected '(', got {}", self.found()));
        }
        self.note_call(name, args.len());
        self.prelude.insert(name);
        Some(Expr::FnCall(name.to_string(), args))
    }

    /// The `PRELUDE` functions the program calls, to go after it.
    fn parse_prelude(&mut self) -> Vec<Stmt> {
        let two_cases = self.tokens.contains(&Token::Lowercase);
        let mut out = vec![];
        for (name, source) in PRELUDE {
            if !self.prelude.contains(name) {
                continue;
            }
            let tokens = super::lexer::Lexer::new(&prelude_source(name, source, two_cases)).tokenize();
            let mut sub = Parser::new(tokens);
            out.extend(sub.parse());
            debug_assert!(sub.errors.is_empty(), "{:?}", sub.errors);
            let lines = sub.statement_lines.len();
            self.statement_lines.extend(std::iter::repeat_n(self.line, lines));
            self.uses.extend(sub.uses);
            self.call_graph.extend(sub.call_graph);
        }
        out
    }

    fn parse_primary_inner(&mut self) -> Expr {
        // not the start of a value: report it, and leave what ends the expression to the caller
        if matches!(
            self.peek(),
            Token::Newline
                | Token::Eof
                | Token::End
                | Token::Else
                | Token::ElseIf
                | Token::Then
                | Token::To
                | Token::Step
                | Token::Next
                | Token::Comma
                | Token::RParen
                | Token::RBracket
        ) {
            self.syntax_error(format!("expected a value, got {}", self.found()));
            return Expr::Number(0);
        }
        match self.advance() {
            // unary minus after an operator: `a < -10`, `x * -2`
            Token::Minus => match self.parse_primary() {
                Expr::Number(n) => Expr::Number(n.wrapping_neg()),
                inner => Expr::BinOp(Box::new(Expr::Number(0)), BinOp::Sub, Box::new(inner)),
            },
            Token::Number(n) => Expr::Number(n),
            // 32768-65535: a 16-bit pattern for integer code, the unsigned
            // value in a floating-point statement (`d = 40000`)
            Token::Addr(a) => {
                if self.stmt_is_real() {
                    Expr::FixedLit(a & 0xFF00, a as f64, true)
                } else {
                    Expr::Number(a as i16)
                }
            }
            Token::FixedLit(q, v, r) => Expr::FixedLit(q, v, r),
            Token::StringLit(s) => Expr::StringLit(s),
            Token::Int => {
                // int(expr) — extract integer part (hi byte) of a float variable
                if self.peek() == &Token::LParen {
                    self.advance(); // consume '('
                    let e = self.parse_expr();
                    if self.peek() == &Token::RParen {
                        self.advance();
                    }
                    Expr::FixedToInt(Box::new(e))
                } else {
                    Expr::Number(0) // 'int' without '(' in expression context is a no-op
                }
            }
            // upic(): 1 after a successful `upic on`
            Token::Ident(n)
                if n == "upic"
                    && matches!(self.peek(), Token::LParen | Token::LBracket)
                    && matches!(self.peek2(), Token::RParen | Token::RBracket)
                    && !self.is_declared(&n)
                    && !self.fn_names.contains(&n) =>
            {
                self.advance();
                self.advance();
                self.upic_used.get_or_insert(self.line);
                Expr::Peek(Box::new(Expr::Number(crate::compiler::upic::READY as i16)))
            }
            Token::Ident(n) => {
                self.paren_index_to_brackets(&n);
                if let Some(&v) = self.consts.get(&n) {
                    Expr::Number(v)
                } else if let Some(v) = self.value_consts.get(&n) {
                    v.clone()
                } else if matches!(n.as_str(), "true" | "false") && !self.is_declared(&n) {
                    Expr::Number((n == "true") as i16)
                } else if let Some(call) = self.prelude_call(&n) {
                    call
                } else if self.peek() == &Token::Dot
                    && (self.struct_vars.contains_key(&n) || self.is_struct_scalar(&n))
                {
                    // `param.field` with a struct parameter, `p.field` of a struct variable
                    self.advance(); // .
                    let Token::Ident(first) = self.advance() else {
                        self.errors.push(format!("line {}: expected field name after '.'", self.line));
                        return Expr::Number(0);
                    };
                    let field_name = self.read_field_chain(first);
                    match self.resolve_struct_field(&n, &field_name) {
                        Some((off, kind, elem_size)) => Expr::StructGet {
                            idx: Box::new(if self.struct_vars.contains_key(&n) { Expr::Var(n.clone()) } else { Expr::Number(0) }),
                            arr: n,
                            field_offset: off,
                            field_kind: kind,
                            elem_size,
                        },
                        None => {
                            self.errors.push(format!(
                                "line {}: unknown field '{}' on {} '{}'",
                                self.line, field_name, self.struct_word(&n), n
                            ));
                            Expr::Number(0)
                        }
                    }
                } else if self.peek() == &LBracket {
                    // arr[idx] expression
                    if !self.skip_var_check && !self.is_declared(&n) {
                        self.errors.push(format!(
                            "line {}: variable '{}' is not declared (use 'var {}' first)",
                            self.line, n, n
                        ));
                    }
                    self.advance(); // [
                    let indices = self.parse_index_exprs();
                    // Struct field read: arr[i].field
                    if self.peek() == &Token::Dot && self.array_types.contains_key(&n) {
                        self.advance(); // .
                        let field_name = if let Token::Ident(fname) = self.advance() {
                            self.read_field_chain(fname)
                        } else {
                            self.errors
                                .push(format!("line {}: expected field name after '.'", self.line));
                            return Expr::Number(0);
                        };
                        let (off, kind, elem_size) =
                            match self.resolve_struct_field(&n, &field_name) {
                                Some(x) => x,
                                None => {
                                    self.errors.push(format!(
                                        "line {}: unknown field '{}' on struct-array '{}'",
                                        self.line, field_name, n
                                    ));
                                    return Expr::Number(0);
                                }
                            };
                        let idx = indices.into_iter().next().unwrap_or(Expr::Number(0));
                        return Expr::StructGet {
                            arr: n,
                            idx: Box::new(idx),
                            field_offset: off,
                            field_kind: kind,
                            elem_size,
                        };
                    }
                    // a whole struct element: its address (for a struct parameter)
                    if let Some(t) = self.array_types.get(&n).cloned() {
                        let idx = indices.into_iter().next().unwrap_or(Expr::Number(0));
                        let elem_size = self.struct_elem_size(&t);
                        return Expr::StructAddr { arr: n, idx: Box::new(idx), elem_size };
                    }
                    self.note_index(&n);
                    let idx = self.fold_flat_index(&n, indices);
                    Expr::ArrayGet(n, Box::new(idx))
                } else if self.peek() == &Token::LParen {
                    // fn_call(args) expression — n is a function name, not a variable
                    self.advance(); // (
                    let args = self.parse_call_args();
                    self.note_call(&n, args.len());
                    Expr::FnCall(n, args)
                } else {
                    if !self.skip_var_check && !self.is_declared(&n) {
                        self.errors.push(format!(
                            "line {}: variable '{}' is not declared (use 'var {}' first)",
                            self.line, n, n
                        ));
                    }
                    if let Some(whole) = self.whole_struct(&Target::Var(n.clone())) {
                        return whole;
                    }
                    Expr::Var(n)
                }
            }
            Token::StrToInt => {
                // str_to_int("123") — compile-time conversion
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let val = if let Token::StringLit(s) = self.peek().clone() {
                    self.advance();
                    s.trim().parse::<i16>().unwrap_or_else(|_| {
                        self.syntax_error(format!("str_to_int: \"{s}\" is not a number from -32768 to 32767"));
                        0
                    })
                } else {
                    self.syntax_error("str_to_int converts a literal at compile time (use val() for a string variable)");
                    self.parse_expr();
                    0
                };
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::Number(val)
            }
            Token::LParen => {
                let e = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                e
            }
            Token::Getch => {
                if self.peek() == &Token::LParen {
                    self.advance();
                } // skip (
                if self.peek() == &Token::RParen {
                    self.advance();
                } // skip )
                Expr::Getch
            }
            Token::Inkey => {
                if self.peek() == &Token::LParen {
                    self.advance();
                } // skip (
                if self.peek() == &Token::RParen {
                    self.advance();
                } // skip )
                Expr::Inkey
            }
            Token::Waitkey => {
                if self.peek() == &Token::LParen {
                    self.advance();
                } // skip (
                if self.peek() == &Token::RParen {
                    self.advance();
                } // skip )
                Expr::Waitkey
            }
            Token::StrLen => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let arg = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::StrLen(Box::new(arg))
            }
            Token::Asc => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let arg = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::Asc(Box::new(arg))
            }
            Token::ReuDet => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::ReuPresent
            }
            Token::Turbo => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::Turbo
            }
            Token::SpriteHit => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::SpriteHit
            }
            Token::SpriteBgHit => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::SpriteBgHit
            }
            Token::SpriteX => {
                // sprite_x(id) — read sprite X position: $D000 + id*2
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let id = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::SpriteX(Box::new(id))
            }
            Token::SpriteY => {
                // sprite_y(id) — read sprite Y position: $D001 + id*2
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let id = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::SpriteY(Box::new(id))
            }
            Token::BoxHit => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let mut args = Vec::with_capacity(8);
                for index in 0..8 {
                    args.push(Box::new(self.parse_expr()));
                    if index < 7 && self.peek() == &Token::Comma {
                        self.advance();
                    }
                }
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::BoxHit(args.try_into().expect("box_hit requires eight arguments"))
            }
            Token::MapTile | Token::MapColor => {
                let color = matches!(self.tokens[self.pos - 1], Token::MapColor);
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let x = self.parse_expr();
                self.expect_comma();
                let y = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                if color {
                    Expr::MapColor(Box::new(x), Box::new(y))
                } else {
                    Expr::MapTile(Box::new(x), Box::new(y))
                }
            }
            Token::Joy => {
                if self.peek() == &Token::LParen {
                    self.advance();
                } // skip (
                let port = match self.peek() {
                    Token::RParen => 2u8, // `joy()`: port 2
                    _ => match self.parse_expr() {
                        Expr::Number(n @ 1..=2) => n as u8,
                        _ => {
                            self.syntax_error("joy: the port must be the constant 1 or 2");
                            2
                        }
                    },
                };
                if self.peek() == &Token::RParen {
                    self.advance();
                } // skip )
                Expr::Joy(port)
            }
            Token::MouseX => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::MouseX
            }
            Token::MouseXHi => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::MouseXHi
            }
            Token::MouseY => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::MouseY
            }
            Token::MouseBtn => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::MouseBtn
            }
            Token::Peek => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let arg = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::Peek(Box::new(arg))
            }
            Token::Peek16 => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let arg = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::Peek16(Box::new(arg))
            }
            Token::Rnd => {
                // in a floating-point statement `rnd` / `rnd()` is 0 <= x < 1
                let float_rnd = |p: &Self| {
                    if p.stmt_is_real() {
                        Expr::FnCall("rnd".into(), vec![])
                    } else {
                        Expr::Rnd
                    }
                };
                if self.peek() == &Token::LParen {
                    self.advance(); // consume '('
                    if self.peek() == &Token::RParen {
                        self.advance(); // consume ')' — empty rnd()
                        float_rnd(self)
                    } else {
                        let n = self.parse_expr();
                        if self.peek() == &Token::RParen {
                            self.advance();
                        }
                        Expr::RndN(Box::new(n))
                    }
                } else {
                    float_rnd(self)
                }
            }
            Token::Abs => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let arg = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::Abs(Box::new(arg))
            }
            Token::Min => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let a = self.parse_expr();
                self.expect_comma();
                let b = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::Min(Box::new(a), Box::new(b))
            }
            Token::Max => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let a = self.parse_expr();
                self.expect_comma();
                let b = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::Max(Box::new(a), Box::new(b))
            }
            Token::Bnot => {
                // bnot x — bitwise NOT: x XOR 255 (complement all 8 bits)
                let e = self.parse_primary();
                Expr::BinOp(Box::new(e), BinOp::Xor, Box::new(Expr::Number(255)))
            }
            Token::Clamp => {
                // clamp(val, lo, hi) — clamp val to [lo, hi] range (8-bit unsigned)
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let val = self.parse_expr();
                self.expect_comma();
                let lo = self.parse_expr();
                self.expect_comma();
                let hi = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::Clamp(Box::new(val), Box::new(lo), Box::new(hi))
            }
            Token::Sgn => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let arg = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::Sgn(Box::new(arg))
            }
            Token::Chr => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let arg = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::ChrStr(Box::new(arg))
            }
            Token::StrFn(f) => {
                // left$(s, n) / right$(s, n) / mid$(s, start [, len])
                let mut args = vec![];
                if self.peek() == &Token::LParen {
                    self.advance();
                    while !matches!(self.peek(), Token::RParen | Token::Eof | Token::Newline) {
                        args.push(self.parse_expr());
                        if self.peek() == &Token::Comma {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    if self.peek() == &Token::RParen {
                        self.advance();
                    }
                }
                let want = if f == "mid$" { 2..=3 } else { 2..=2 };
                if !want.contains(&args.len()) {
                    self.errors.push(format!(
                        "line {}: {}(…) takes {} arguments",
                        self.line,
                        f,
                        if f == "mid$" { "2 or 3" } else { "2" }
                    ));
                }
                Expr::FnCall(f, args)
            }
            Token::StrN => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let arg = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::StrN(Box::new(arg))
            }
            Token::Sin => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let arg = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::Sin(Box::new(arg))
            }
            Token::Cos => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let arg = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::Cos(Box::new(arg))
            }
            Token::Hex => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let arg = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::HexFmt(Box::new(arg))
            }
            Token::Bin => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let arg = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::BinFmt(Box::new(arg))
            }
            Token::Spc => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let n = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::Spc(Box::new(n))
            }
            Token::Tab => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let n = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::Tab(Box::new(n))
            }
            Token::Val => {
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let arg = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::Val(Box::new(arg))
            }
            Token::Dec => {
                // dec(n, width) — right-justified decimal in print context
                if self.peek() == &Token::LParen {
                    self.advance();
                }
                let n = self.parse_expr();
                self.expect_comma();
                let width = self.parse_expr();
                if self.peek() == &Token::RParen {
                    self.advance();
                }
                Expr::DecFmt(Box::new(n), Box::new(width))
            }
            other => {
                self.syntax_error(format!("expected a value, got {}", token_label(&other)));
                Expr::Number(0)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::lexer::Lexer;
    use super::*;

    fn parse(src: &str) -> Vec<Stmt> {
        let tokens = Lexer::new(src).tokenize();
        Parser::new(tokens).parse()
    }

    fn first_expr(src: &str) -> Expr {
        let tokens = Lexer::new(src).tokenize();
        let mut p = Parser::new(tokens);
        p.parse_expr()
    }

    // ── Variable declarations ────────────────────────────────────────────

    #[test]
    fn var_decl_simple() {
        let stmts = parse("var x = 5");
        assert!(matches!(&stmts[0], Stmt::VarDecl { name, vtype: None, .. } if name == "x"));
    }

    #[test]
    fn var_decl_with_type() {
        let stmts = parse("var x: int = 5");
        if let Stmt::VarDecl { name, vtype, .. } = &stmts[0] {
            assert_eq!(name, "x");
            assert!(matches!(vtype, Some(VarType::Int)));
        } else {
            panic!("Expected VarDecl");
        }
    }

    #[test]
    fn var_decl_string_type() {
        let stmts = parse("var s: string = \"hi\"");
        if let Stmt::VarDecl { name, vtype, .. } = &stmts[0] {
            assert_eq!(name, "s");
            assert!(matches!(vtype, Some(VarType::Str)));
        } else {
            panic!("Expected VarDecl");
        }
    }

    #[test]
    fn var_decl_float_type() {
        let stmts = parse("var f: float = 3");
        if let Stmt::VarDecl { name, vtype, .. } = &stmts[0] {
            assert_eq!(name, "f");
            assert!(matches!(vtype, Some(VarType::Float)));
        } else {
            panic!("Expected VarDecl");
        }
    }

    // ── Assignments ──────────────────────────────────────────────────────

    #[test]
    fn assign_statement() {
        let stmts = parse("x = 5");
        assert!(matches!(&stmts[0], Stmt::Assign(name, ..) if name == "x"));
    }

    // ── Expressions ──────────────────────────────────────────────────────

    #[test]
    fn expr_number() {
        assert!(matches!(first_expr("42"), Expr::Number(42)));
    }

    #[test]
    fn expr_var() {
        assert!(matches!(first_expr("myvar"), Expr::Var(n) if n == "myvar"));
    }

    #[test]
    fn expr_string() {
        assert!(matches!(first_expr("\"hello\""), Expr::StringLit(s) if s == "hello"));
    }

    #[test]
    fn expr_add() {
        // 1 + 2 is folded at parse time to Number(3)
        let e = first_expr("1 + 2");
        assert!(matches!(e, Expr::Number(3)));
    }

    #[test]
    fn string_concat_folds() {
        // "Hello " + "World" → single StringLit at parse time
        let e = first_expr("\"Hello \" + \"World\"");
        assert!(matches!(e, Expr::StringLit(s) if s == "Hello World"));
    }

    #[test]
    fn string_concat_triple() {
        let e = first_expr("\"A\" + \"B\" + \"C\"");
        assert!(matches!(e, Expr::StringLit(s) if s == "ABC"));
    }

    #[test]
    fn expr_mul() {
        // 3 * 4 is folded at parse time to Number(12)
        let e = first_expr("3 * 4");
        assert!(matches!(e, Expr::Number(12)));
    }

    #[test]
    fn expr_precedence() {
        // 1 + 2 * 3 = 1 + 6 = 7 (all constants, folded)
        let e = first_expr("1 + 2 * 3");
        assert!(matches!(e, Expr::Number(7)));
    }

    #[test]
    fn expr_eq() {
        let e = first_expr("a == b");
        assert!(matches!(e, Expr::BinOp(_, BinOp::Eq, _)));
    }

    #[test]
    fn expr_logic() {
        let e = first_expr("a == 1 and b == 2");
        assert!(matches!(e, Expr::BinOp(_, BinOp::And, _)));
    }

    #[test]
    fn expr_not() {
        let e = first_expr("not a");
        assert!(matches!(e, Expr::Not(_)));
    }

    #[test]
    fn expr_parens() {
        // (1 + 2) folded to Number(3)
        let e = first_expr("(1 + 2)");
        assert!(matches!(e, Expr::Number(3)));
    }

    #[test]
    fn expr_getch() {
        assert!(matches!(first_expr("getch()"), Expr::Getch));
    }

    // ── Print ────────────────────────────────────────────────────────────

    #[test]
    fn print_string() {
        let stmts = parse("print \"hello\"");
        assert!(matches!(&stmts[0], Stmt::Print { args, no_newline: false } if args.len() == 1));
    }

    #[test]
    fn print_multiple_args() {
        let stmts = parse("print \"X=\", x");
        assert!(matches!(&stmts[0], Stmt::Print { args, no_newline: false } if args.len() == 2));
    }

    #[test]
    fn print_empty() {
        // bare `print` = just newline
        let stmts = parse("print");
        assert!(matches!(&stmts[0], Stmt::Print { args, no_newline: false } if args.is_empty()));
    }

    #[test]
    fn print_var_var_string() {
        // print x, y, "text"  – all orders work
        let stmts = parse("print x, y, \"hello\"");
        assert!(matches!(&stmts[0], Stmt::Print { args, no_newline: false } if args.len() == 3));
    }

    #[test]
    fn print_string_var_string() {
        let stmts = parse("print \"A=\", a, \" B=\", b");
        assert!(matches!(&stmts[0], Stmt::Print { args, no_newline: false } if args.len() == 4));
    }

    // ── Control flow ─────────────────────────────────────────────────────

    #[test]
    fn if_then() {
        let stmts = parse("if x == 1 then\n  x = 2\nend");
        assert!(matches!(&stmts[0], Stmt::If(_, then_body, None) if then_body.len() == 1));
    }

    #[test]
    fn if_else() {
        let stmts = parse("if x == 1 then\n  x = 2\nelse\n  x = 3\nend");
        if let Stmt::If(_, _, else_body) = &stmts[0] {
            assert!(else_body.is_some());
            assert_eq!(else_body.as_ref().unwrap().len(), 1);
        } else {
            panic!("Expected If");
        }
    }

    // ── Loops ────────────────────────────────────────────────────────────

    #[test]
    fn loop_infinite() {
        let stmts = parse("loop\n  x = 1\nend");
        assert!(matches!(&stmts[0], Stmt::Loop(0, _))); // 0 = infinite
    }

    #[test]
    fn loop_counted() {
        let stmts = parse("loop 5\n  x = 1\nend");
        assert!(matches!(&stmts[0], Stmt::Loop(5, _)));
    }

    #[test]
    fn for_loop() {
        let stmts = parse("loop i = 1 to 5\n  print i\nend");
        assert!(matches!(&stmts[0], Stmt::ForLoop { var, .. } if var == "i"));
    }

    #[test]
    fn for_loop_with_step() {
        let stmts = parse("loop i = 0 to 10 step 2\n  print i\nend");
        if let Stmt::ForLoop { step, .. } = &stmts[0] {
            assert!(step.is_some());
        } else {
            panic!("Expected ForLoop");
        }
    }

    #[test]
    fn for_next_syntax() {
        let stmts = super::super::ast::flatten_blocks(parse("for i = 1 to 5\n  print i\nnext")).split_off(1);
        assert!(matches!(&stmts[0], Stmt::ForLoop { var, .. } if var == "i"));
    }

    #[test]
    fn for_next_with_var() {
        // `next i` — variable name after next is optional/cosmetic
        let stmts = super::super::ast::flatten_blocks(parse("for i = 1 to 10\n  print i\nnext i")).split_off(1);
        assert!(matches!(&stmts[0], Stmt::ForLoop { var, .. } if var == "i"));
    }

    #[test]
    fn for_next_with_step() {
        let stmts = super::super::ast::flatten_blocks(parse("for i = 0 to 20 step 2\n  print i\nnext")).split_off(1);
        if let Stmt::ForLoop { var, step, .. } = &stmts[0] {
            assert_eq!(var, "i");
            assert!(step.is_some());
        } else {
            panic!("Expected ForLoop");
        }
    }

    #[test]
    fn while_loop() {
        let stmts = parse("while x < 10\n  x = x + 1\nend");
        assert!(matches!(&stmts[0], Stmt::WhileLoop(_, _)));
    }

    #[test]
    fn break_stmt() {
        let stmts = parse("loop\n  break\nend");
        assert!(stmts.len() == 1);
    }

    // ── Subroutines ──────────────────────────────────────────────────────

    #[test]
    fn sub_def() {
        let stmts = parse("sub test()\n  print \"hi\"\nend");
        assert!(matches!(&stmts[0], Stmt::SubDef(name, _, _) if name == "test"));
    }

    #[test]
    fn sub_def_with_params() {
        let stmts = parse("sub draw(x, y:string)\n  print x\nend");
        if let Stmt::SubDef(name, params, _) = &stmts[0] {
            assert_eq!(name, "draw");
            assert_eq!(params.len(), 2);
            assert_eq!(params[0].0, "x");
            assert!(params[0].1.is_none());
            assert_eq!(params[1].0, "y");
            assert!(matches!(params[1].1, Some(VarType::Str)));
        } else {
            panic!("Expected SubDef");
        }
    }

    #[test]
    fn call_stmt() {
        let stmts = parse("test()");
        assert!(matches!(&stmts[0], Stmt::Call(name, _, _) if name == "test"));
    }

    #[test]
    fn call_with_args() {
        let stmts = parse("draw(10, 20)");
        if let Stmt::Call(name, args, _) = &stmts[0] {
            assert_eq!(name, "draw");
            assert_eq!(args.len(), 2);
        } else {
            panic!("Expected Call");
        }
    }

    #[test]
    fn return_stmt() {
        let stmts = parse("return");
        assert!(matches!(&stmts[0], Stmt::Return(_)));
    }

    // ── Graphics / Screen ────────────────────────────────────────────────

    #[test]
    fn cls() {
        let stmts = parse("cls");
        assert!(matches!(&stmts[0], Stmt::Cls { fast: false }));
    }
    #[test]
    fn cls_fast() {
        let stmts = parse("cls fast");
        assert!(matches!(&stmts[0], Stmt::Cls { fast: true }));
    }
    #[test]
    fn graphics_on() {
        let stmts = parse("graphics on");
        assert!(matches!(
            &stmts[0],
            Stmt::Graphics {
                on: true,
                multi: false,
                block: false,
                ..
            }
        ));
    }
    #[test]
    fn graphics_off() {
        let stmts = parse("graphics off");
        assert!(matches!(
            &stmts[0],
            Stmt::Graphics {
                on: false,
                multi: false,
                block: false,
                ..
            }
        ));
    }
    #[test]
    fn graphics_on_multi() {
        let stmts = parse("graphics on multi");
        assert!(matches!(
            &stmts[0],
            Stmt::Graphics {
                on: true,
                multi: true,
                block: false,
                ..
            }
        ));
    }
    #[test]
    fn graphics_on_double() {
        let stmts = parse("graphics on double");
        assert!(matches!(
            &stmts[0],
            Stmt::Graphics {
                on: true,
                multi: false,
                block: false,
                dbuf: true,
            }
        ));
    }
    #[test]
    fn flip_stmt() {
        let stmts = parse("flip");
        assert!(matches!(&stmts[0], Stmt::Flip));
    }

    // ── Colors ───────────────────────────────────────────────────────────

    #[test]
    fn color_num() {
        let stmts = parse("color 7");
        assert!(matches!(
            &stmts[0],
            Stmt::Color {
                target: ColorTarget::Text,
                ..
            }
        ));
    }
    #[test]
    fn color_text() {
        let stmts = parse("color text 7");
        assert!(matches!(
            &stmts[0],
            Stmt::Color {
                target: ColorTarget::Text,
                ..
            }
        ));
    }
    #[test]
    fn color_border() {
        let stmts = parse("color border 2");
        assert!(matches!(
            &stmts[0],
            Stmt::Color {
                target: ColorTarget::Border,
                ..
            }
        ));
    }
    #[test]
    fn color_bg() {
        let stmts = parse("color bg 0");
        assert!(matches!(
            &stmts[0],
            Stmt::Color {
                target: ColorTarget::Bg,
                ..
            }
        ));
    }

    // ── Sys / Asm ────────────────────────────────────────────────────────

    #[test]
    fn sys_stmt() {
        let stmts = parse("sys $FFD2");
        assert!(matches!(
            &stmts[0],
            Stmt::Sys {
                addr: 0xFFD2,
                arg: None
            }
        ));
    }
    #[test]
    fn sys_stmt_with_arg() {
        let stmts = parse("sys $1000, 0");
        assert!(matches!(
            &stmts[0],
            Stmt::Sys {
                addr: 0x1000,
                arg: Some(_)
            }
        ));
    }
    #[test]
    fn irq_exit_stmt() {
        let stmts = parse("irq_exit");
        assert!(matches!(&stmts[0], Stmt::IrqExit));
    }
    #[test]
    fn asm_inline() {
        let stmts = parse("asm $EA, $EA");
        assert!(matches!(&stmts[0], Stmt::AsmBytes(b) if b.len() == 2));
    }
    #[test]
    fn asm_block() {
        // asm { ... } now produces AsmSource; raw bytes are assembled at codegen time
        let stmts = parse("asm { $A9 $07 }");
        assert!(matches!(&stmts[0], Stmt::AsmSource(_)));
    }

    // ── IntToStr (numstr) ────────────────────────────────────────────────

    #[test]
    fn numstr_stmt() {
        let stmts = parse("numstr score, $0340");
        assert!(
            matches!(&stmts[0], Stmt::IntToStr { var, addr } if var == "score" && *addr == 0x0340)
        );
    }

    // ── New features: const, label, goto, poke, peek, rnd, abs, min, max, sgn ──

    #[test]
    fn const_stmt() {
        let stmts = parse("const SCRADDR = $0400");
        assert!(matches!(&stmts[0], Stmt::Const(name, Expr::Number(0x0400)) if name == "scraddr"));
    }

    #[test]
    fn const_stmt_decimal() {
        let stmts = parse("const SIZE = 100");
        assert!(matches!(&stmts[0], Stmt::Const(name, Expr::Number(100)) if name == "size"));
    }

    #[test]
    fn label_stmt() {
        let stmts = parse("label main_loop");
        assert!(matches!(&stmts[0], Stmt::Label(name) if name == "main_loop"));
    }

    #[test]
    fn goto_stmt() {
        let stmts = parse("goto main_loop");
        assert!(matches!(&stmts[0], Stmt::Goto(name, _) if name == "main_loop"));
    }

    #[test]
    fn poke_stmt() {
        let stmts = parse("poke $D020, 2");
        assert!(
            matches!(&stmts[0], Stmt::Poke(Expr::Number(addr), Expr::Number(2)) if *addr == 0xD020u16 as i16)
        );
    }

    #[test]
    fn poke_stmt_with_expr() {
        let stmts = parse("poke $0400 + 10, x");
        assert!(matches!(&stmts[0], Stmt::Poke(_, Expr::Var(name)) if name == "x"));
    }

    #[test]
    fn expr_peek() {
        let e = first_expr("peek($D012)");
        assert!(
            matches!(e, Expr::Peek(boxed) if matches!(*boxed, Expr::Number(addr) if addr == 0xD012u16 as i16))
        );
    }

    #[test]
    fn expr_peek_with_expr() {
        let e = first_expr("peek(addr)");
        assert!(matches!(e, Expr::Peek(boxed) if matches!(*boxed, Expr::Var(_))));
    }

    #[test]
    fn expr_rnd() {
        let e = first_expr("rnd()");
        assert!(matches!(e, Expr::Rnd));
    }

    #[test]
    fn expr_rnd_no_parens() {
        let e = first_expr("rnd");
        assert!(matches!(e, Expr::Rnd));
    }

    #[test]
    fn expr_abs() {
        let e = first_expr("abs(x)");
        assert!(matches!(e, Expr::Abs(boxed) if matches!(*boxed, Expr::Var(_))));
    }

    #[test]
    fn expr_abs_with_expr() {
        let e = first_expr("abs(x - 20)");
        assert!(matches!(e, Expr::Abs(boxed) if matches!(*boxed, Expr::BinOp(_, BinOp::Sub, _))));
    }

    #[test]
    fn expr_min() {
        let e = first_expr("min(x, 39)");
        assert!(
            matches!(e, Expr::Min(a, b) if matches!(*a, Expr::Var(_)) && matches!(*b, Expr::Number(39)))
        );
    }

    #[test]
    fn expr_max() {
        let e = first_expr("max(y, 0)");
        assert!(
            matches!(e, Expr::Max(a, b) if matches!(*a, Expr::Var(_)) && matches!(*b, Expr::Number(0)))
        );
    }

    #[test]
    fn expr_sgn() {
        let e = first_expr("sgn(x - 20)");
        assert!(matches!(e, Expr::Sgn(boxed) if matches!(*boxed, Expr::BinOp(_, BinOp::Sub, _))));
    }

    #[test]
    fn expr_sgn_simple() {
        let e = first_expr("sgn(dx)");
        assert!(matches!(e, Expr::Sgn(boxed) if matches!(*boxed, Expr::Var(_))));
    }

    // ── Arrays ───────────────────────────────────────────────────────────

    #[test]
    fn array_decl() {
        let stmts = parse("var scores = array(10)");
        if let Stmt::VarDecl {
            name,
            vtype,
            expr: Expr::Number(10),
        } = &stmts[0]
        {
            assert_eq!(name, "scores");
            assert!(matches!(vtype, Some(VarType::Array)));
        } else {
            panic!("Expected array VarDecl");
        }
    }

    #[test]
    fn array_set() {
        let stmts = parse("scores[0] = 100");
        assert!(
            matches!(&stmts[0], Stmt::ArraySet(name, Expr::Number(0), Expr::Number(100)) if name == "scores")
        );
    }

    #[test]
    fn array_get() {
        let e = first_expr("scores[i]");
        assert!(matches!(e, Expr::ArrayGet(name, _) if name == "scores"));
    }

    // ── Word (16-bit) vars ───────────────────────────────────────────────

    #[test]
    fn word_var_decl() {
        let stmts = parse("var ptr: word = $0400");
        if let Stmt::VarDecl { name, vtype, .. } = &stmts[0] {
            assert_eq!(name, "ptr");
            assert!(matches!(vtype, Some(VarType::Word)));
        } else {
            panic!("Expected VarDecl");
        }
    }

    #[test]
    fn const_substitution() {
        // const X = 10; var y = X + 5 → X substituted to 10, then 10+5 folded to 15
        let stmts = parse("const X = 10\nvar y = X + 5");
        assert!(
            matches!(&stmts[1], Stmt::VarDecl { name, expr: Expr::Number(15), .. }
            if name == "y")
        );
    }

    #[test]
    fn chr_str_expr() {
        let e = first_expr("chr$(65)");
        assert!(matches!(e, Expr::ChrStr(boxed) if matches!(*boxed, Expr::Number(65))));
    }

    #[test]
    fn plot_stmt() {
        let stmts = parse("plot 10, 20");
        assert!(matches!(
            &stmts[0],
            Stmt::Plot(Expr::Number(10), Expr::Number(20))
        ));
    }

    #[test]
    fn plot_stmt_vars() {
        let stmts = parse("plot x, y");
        assert!(
            matches!(&stmts[0], Stmt::Plot(Expr::Var(a), Expr::Var(b)) if a == "x" && b == "y")
        );
    }

    #[test]
    fn circle_stmt() {
        let stmts = parse("circle 160, 100, 32");
        assert!(matches!(
            &stmts[0],
            Stmt::Circle {
                x: Expr::Number(160),
                y: Expr::Number(100),
                radius: Expr::Number(32)
            }
        ));
    }

    #[test]
    fn gcls_stmt() {
        let stmts = parse("gcls");
        assert!(matches!(&stmts[0], Stmt::Gcls));
    }

    #[test]
    fn label_goto_sequence() {
        let stmts = parse("label start\nx = x + 1\ngoto start");
        assert_eq!(stmts.len(), 3);
        assert!(matches!(&stmts[0], Stmt::Label(_)));
        assert!(matches!(&stmts[1], Stmt::Assign(_, _)));
        assert!(matches!(&stmts[2], Stmt::Goto(_, _)));
    }
}
