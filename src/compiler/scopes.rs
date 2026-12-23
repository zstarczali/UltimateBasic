//! Local variables of a `sub` / `fn`.
//!
//! Every variable has one fixed place in memory, and the rest of the compiler knows a
//! variable by its name alone. A variable declared in a routine whose name is also declared
//! elsewhere therefore gets a name of its own (`draw@i`) before the program is parsed; a
//! name with a single declaration keeps it. `restore_names` takes the prefix out of
//! messages again.
//!
//! - `var` / `dim` / `for var` in a routine: a local, visible from there to the end of the
//!   routine. The initializer still sees the program's variable (`var x = x + 1`).
//! - `for i = …` without a declaration: a local, unless the program declares `i`.
//! - `let x = …` assigns to the program's `x` when there is one.
//! - `global.x` is the program's `x`, also where a local hides it.
//! - A name only routines declare but other code uses, too, stays shared (with a warning).

use super::lexer::Token;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

/// Between the routine's name and the variable's: no source name contains it.
const SEP: char = '@';

#[derive(Debug, Clone)]
pub struct Routine {
    pub name: String,
    /// token index of `sub` / `fn`
    pub head: usize,
    /// first token of the body
    pub body: usize,
    /// first token after the body
    pub end: usize,
}

/// One source file: the main program (`path` is `None`) or an include.
#[derive(Debug, Clone)]
pub struct File {
    pub path: Option<PathBuf>,
    pub tokens: Vec<Token>,
    pub routines: Vec<Routine>,
}

#[derive(Debug, Clone, Default)]
pub struct Scopes {
    /// per file: token index → new name (`None`: the token goes away)
    edits: HashMap<Option<PathBuf>, BTreeMap<usize, Option<String>>>,
    /// (new name, name in the source)
    renamed: Vec<(String, String)>,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Strength {
    /// `let x`, `for x =`: a declaration only when nothing else declares the name
    Weak,
    Strong,
}

struct Decl {
    at: usize,
    strength: Strength,
    /// tokens of the initializer
    init: std::ops::Range<usize>,
}

/// The names of one region: a routine, or the program outside of routines.
#[derive(Default)]
struct Region<'a> {
    params: HashSet<&'a str>,
    decls: HashMap<&'a str, Vec<Decl>>,
    uses: HashMap<&'a str, Vec<usize>>,
}

fn is_type(t: Option<&Token>, structs: &HashSet<&str>) -> bool {
    match t {
        Some(Token::Int | Token::Word | Token::Float | Token::Str) => true,
        Some(Token::Ident(n)) => {
            structs.contains(n.as_str())
                || matches!(n.as_str(), "byte" | "bool" | "boolean" | "integer" | "single" | "double")
        }
        _ => false,
    }
}

fn line_of(tokens: &[Token], at: usize) -> usize {
    1 + tokens[..at]
        .iter()
        .map(|t| match t {
            Token::Newline => 1,
            Token::AsmSource(_, n) => *n,
            _ => 0,
        })
        .sum::<usize>()
}

/// The names declared by the `var` / `dim` / `let` / `const` at `i`.
fn declared<'a>(t: &'a [Token], i: usize, structs: &HashSet<&str>, out: &mut Vec<(&'a str, usize, std::ops::Range<usize>)>) {
    let mut depth = 0;
    let mut at_name = true;
    let mut k = i + 1;
    let mut init_from = None;
    let close = |out: &mut Vec<(&'a str, usize, std::ops::Range<usize>)>, from: &mut Option<usize>, k: usize| {
        if let (Some(f), Some(last)) = (from.take(), out.last_mut()) {
            last.2 = f..k;
        }
    };
    while let Some(tok) = t.get(k) {
        match tok {
            Token::Ident(n) if at_name => {
                out.push((n, k, k..k));
                at_name = false;
            }
            Token::LParen | Token::LBracket => depth += 1,
            Token::RParen | Token::RBracket => depth -= 1,
            Token::Comma if depth == 0 => {
                close(out, &mut init_from, k);
                at_name = true;
            }
            Token::Assign if depth == 0 && init_from.is_none() => init_from = Some(k),
            Token::Colon if is_type(t.get(k + 1), structs) => {}
            Token::Newline | Token::Eof | Token::Colon | Token::Semicolon | Token::Else | Token::End => break,
            _ => at_name = false,
        }
        k += 1;
    }
    close(out, &mut init_from, k);
}

impl Scopes {
    pub fn new(files: &[File]) -> Self {
        let mut structs: HashSet<&str> = HashSet::new();
        let mut routine_names: HashSet<&str> = HashSet::new();
        for f in files {
            for w in f.tokens.windows(2) {
                if let [Token::TypeKw, Token::Ident(n)] = w {
                    structs.insert(n);
                }
            }
            routine_names.extend(f.routines.iter().map(|r| r.name.as_str()));
        }
        // regions[0]: the program outside of routines, over all files
        let mut regions: Vec<Region> = vec![Region::default()];
        let mut place: Vec<(usize, &str)> = vec![(0, "")]; // region → (file, routine)
        let mut globals: Vec<(usize, usize, &str)> = vec![]; // `global.x`: file, token, name
        for (fi, f) in files.iter().enumerate() {
            let t = &f.tokens;
            let first = regions.len();
            for r in &f.routines {
                let mut region = Region::default();
                let mut at_name = true;
                for tok in &t[r.head + 2..r.body] {
                    match tok {
                        Token::Ident(n) if at_name => {
                            region.params.insert(n);
                            at_name = false;
                        }
                        Token::LParen | Token::Comma => at_name = true,
                        Token::RParen => break,
                        _ => at_name = false,
                    }
                }
                regions.push(region);
                place.push((fi, &r.name));
            }
            let region_of = |i: usize| match f.routines.iter().position(|r| (r.head..r.end).contains(&i)) {
                Some(k) if i >= f.routines[k].body => Some(first + k),
                Some(_) => None, // the head
                None => Some(0),
            };
            let mut in_type = false;
            let mut after_jump = false;
            for (i, tok) in t.iter().enumerate() {
                let prev = if i == 0 { &Token::Newline } else { &t[i - 1] };
                let starts = matches!(prev, Token::Newline | Token::Colon | Token::Semicolon);
                match tok {
                    Token::TypeKw if starts => in_type = true,
                    Token::EndType => in_type = false,
                    Token::Goto | Token::Gosub | Token::Label => after_jump = true,
                    Token::Newline | Token::Colon | Token::Semicolon | Token::Else | Token::End => after_jump = false,
                    _ => {}
                }
                let Some(region) = region_of(i) else { continue };
                if in_type {
                    continue;
                }
                let mut found = vec![];
                match tok {
                    Token::Var | Token::Dim => {
                        declared(t, i, &structs, &mut found);
                        for (n, at, init) in found {
                            let d = Decl { at, strength: Strength::Strong, init };
                            regions[region].decls.entry(n).or_default().push(d);
                        }
                    }
                    Token::Let => {
                        declared(t, i, &structs, &mut found);
                        for (n, at, init) in found {
                            let d = Decl { at, strength: Strength::Weak, init };
                            regions[region].decls.entry(n).or_default().push(d);
                        }
                    }
                    // constants are visible everywhere
                    Token::Const => {
                        declared(t, i, &structs, &mut found);
                        for (n, at, init) in found {
                            let d = Decl { at, strength: Strength::Strong, init };
                            regions[0].decls.entry(n).or_default().push(d);
                        }
                    }
                    Token::For => {
                        if let Some(Token::Ident(n)) = t.get(i + 1) {
                            let typed = matches!(t.get(i + 2), Some(Token::Colon))
                                || matches!(t.get(i + 2), Some(Token::Ident(a)) if a == "as");
                            let strength = if typed { Strength::Strong } else { Strength::Weak };
                            let end = t[i..].iter().position(|t| matches!(t, Token::Newline)).map_or(t.len(), |k| i + k);
                            let to = t[i..end].iter().position(|t| matches!(t, Token::To)).map_or(i + 2, |k| i + k);
                            regions[region].decls.entry(n).or_default().push(Decl { at: i + 1, strength, init: i + 2..to });
                        }
                    }
                    Token::Ident(n) if !after_jump && prev != &Token::Dot => {
                        if n == "global" && t.get(i + 1) == Some(&Token::Dot) {
                            if let Some(Token::Ident(x)) = t.get(i + 2) {
                                globals.push((fi, i, x));
                                continue;
                            }
                        }
                        regions[region].uses.entry(n).or_default().push(i);
                    }
                    _ => {}
                }
            }
        }
        // a program with a variable of its own called `global` (a struct) keeps it
        if regions.iter().any(|r| r.decls.contains_key("global") || r.params.contains("global")) {
            globals.clear();
        }

        let mut s = Scopes::default();
        for &(fi, i, name) in &globals {
            let f = &files[fi];
            if !regions[0].decls.contains_key(name) && !routine_names.contains(name) {
                let line = line_of(&f.tokens, i);
                s.warnings.push(format!("line {line}: 'global.{name}': the program declares no '{name}' outside of a sub or fn"));
            }
            let edits = s.edits.entry(f.path.clone()).or_default();
            edits.insert(i, None);
            edits.insert(i + 1, None);
        }
        let global_names: HashSet<&str> = globals.iter().map(|g| g.2).collect();
        let mut shared_reported: HashSet<&str> = HashSet::new();
        for k in 1..regions.len() {
            let (fi, routine) = place[k];
            let f = &files[fi];
            let mut names: Vec<_> = regions[k].decls.keys().copied().collect();
            names.sort_unstable();
            for name in names {
                let decls = &regions[k].decls[name];
                if regions[k].params.contains(name) || routine_names.contains(name) {
                    continue;
                }
                let strong = decls.iter().any(|d| d.strength == Strength::Strong);
                let top = regions[0].decls.get(name);
                let in_program = top.is_some() || global_names.contains(name);
                if !strong {
                    // `for i` / `let x` without a type: the program's variable, if it has one
                    let is_let = decls.iter().any(|d| d.at > 0 && f.tokens[d.at - 1] == Token::Let);
                    let top_strong = top.is_some_and(|d| d.iter().any(|d| d.strength == Strength::Strong));
                    if in_program && (is_let || top_strong) {
                        continue;
                    }
                }
                if !in_program {
                    // used by code that does not declare it: the old, shared variable
                    let foreign = regions.iter().enumerate().any(|(q, r)| {
                        q != k && r.uses.contains_key(name) && !r.decls.contains_key(name) && !r.params.contains(name)
                    });
                    if foreign && strong && regions[0].uses.contains_key(name) {
                        // the main program is compiled first: it never saw this variable
                        if shared_reported.insert(name) {
                            let line = line_of(&f.tokens, decls[0].at);
                            s.errors.push(format!(
                                "line {line}: '{name}' is declared in '{routine}', but the main program uses it, too: declare it there"
                            ));
                        }
                        continue;
                    }
                    if foreign {
                        if strong && shared_reported.insert(name) {
                            let line = line_of(&f.tokens, decls[0].at);
                            s.warnings.push(format!(
                                "line {line}: warning: '{name}' is declared in '{routine}' but used outside of it, too: \
                                 declare it in the main program"
                            ));
                        }
                        continue;
                    }
                    if !regions.iter().enumerate().any(|(q, r)| q != k && r.decls.contains_key(name)) {
                        continue; // the only declaration: nothing to keep apart
                    }
                }
                // visible from the first declaration on, or all over the routine if there is
                // no other variable the uses before it could mean
                let first = decls
                    .iter()
                    .filter(|d| !strong || d.strength == Strength::Strong)
                    .min_by_key(|d| d.at)
                    .unwrap_or(&decls[0]);
                let new = format!("{routine}{SEP}{name}");
                let mut reads = 0;
                let edits = s.edits.entry(f.path.clone()).or_default();
                for &i in &regions[k].uses[name] {
                    if in_program && (i < first.at || first.init.contains(&i)) {
                        continue;
                    }
                    edits.insert(i, Some(new.clone()));
                    let declares = decls.iter().any(|d| d.at == i);
                    let stored = f.tokens.get(i + 1) == Some(&Token::Assign)
                        && matches!(f.tokens[i - 1], Token::Newline | Token::Colon | Token::Semicolon | Token::Then | Token::Else);
                    reads += usize::from(!declares && !stored);
                }
                if strong && top.is_some() && reads == 0 && f.tokens[first.at - 1] != Token::For {
                    let line = line_of(&f.tokens, first.at);
                    s.warnings.push(format!(
                        "line {line}: warning: '{name}' is a new variable of '{routine}' that is never read; \
                         the program's '{name}' does not change (leave out 'var' to set that one)"
                    ));
                }
                s.renamed.push((new, name.to_string()));
            }
        }
        s
    }

    /// `tokens` of the file `path` with its locals under their own names.
    pub fn apply(&self, path: &Option<PathBuf>, tokens: Vec<Token>) -> Vec<Token> {
        let Some(edits) = self.edits.get(path) else { return tokens };
        tokens
            .into_iter()
            .enumerate()
            .filter_map(|(i, t)| match edits.get(&i) {
                None => Some(t),
                Some(None) => None,
                Some(Some(n)) => Some(Token::Ident(n.clone())),
            })
            .collect()
    }

    /// A message with the names as the source has them.
    pub fn restore_names(&self, message: &str) -> String {
        let mut m = message.to_string();
        if m.contains(SEP) {
            for (new, old) in &self.renamed {
                m = m.replace(new.as_str(), old);
            }
        }
        m
    }
}
