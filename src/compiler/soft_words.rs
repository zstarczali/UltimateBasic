//! Keywords as names: `var color = 1`, `fn clamp(val, lo, hi)`, `t[0].type`.
//!
//! Most keywords only mean something at the start of a statement or right after
//! another keyword. When a program declares one of them as a name, `soften` turns
//! the tokens that stand for that name into plain identifiers; every other use
//! stays the keyword. Programs that declare no such name are left alone.

use super::lexer::Token;
use std::collections::HashMap;

/// Words that shape the program and never become names.
const HARD: &[&str] = &[
    "print", "var", "let", "dim", "const", "sub", "fn", "function", "end", "endtype", "if", "then", "else", "elseif",
    "do", "loop", "while", "wend", "for", "to", "next", "repeat", "until", "select", "case", "break", "continue",
    "return", "call", "goto", "gosub", "label", "exit", "bye", "and", "or", "not", "bnot", "xor", "shl", "shr", "mod",
    "endif", "endselect", "endwhile", "endsub", "endfn", "endfunction",
    "int", "word", "float", "string", "array", "array_word", "rem", "asm", "include", "rnd", "peek", "poke",
];

struct Name {
    /// array, sub or function: `name(` belongs to the name, not to the built-in
    callable: bool,
}

fn is_soft(tokens: &[Token], words: &[Option<String>], i: usize) -> bool {
    match (tokens.get(i), words.get(i)) {
        (Some(Token::Ident(_)) | None, _) => false,
        (_, Some(Some(w))) => !w.ends_with('$') && !HARD.contains(&w.as_str()),
        _ => false,
    }
}

/// `<command> <word>` pairs of the grammar: the word is part of the command.
fn is_command_word(prev: &Token, word: &str) -> bool {
    let words: &[&str] = match prev {
        Token::Color => &["text", "border", "bg", "screen"],
        Token::Graphics | Token::Display | Token::Badlines | Token::Charset => &["on", "off"],
        Token::Sprite => &["on", "off", "color", "multi", "expand", "priority"],
        Token::On => &["multi", "block"],
        Token::Wait => &["raster"],
        Token::Cls => &["fast"],
        Token::Sid => &["volume", "stop"],
        Token::Music => &["play", "stop", "pause", "resume"],
        Token::Load => &["sid"],
        Token::Map => &["load", "color"],
        Token::Koala => &["load"],
        Token::Fill => &["screen", "color"],
        Token::Reu => &["stash", "fetch"],
        Token::Speed => &["max", "off"],
        Token::Plot | Token::Plot4 | Token::Line | Token::Rect => &["erase"],
        Token::Print => &["at"],
        _ => &[],
    };
    words.contains(&word)
}

/// The token ends a value, so a keyword after it cannot be one.
fn ends_value(t: &Token) -> bool {
    matches!(
        t,
        Token::Ident(_)
            | Token::Number(_)
            | Token::Addr(_)
            | Token::FixedLit(..)
            | Token::StringLit(_)
            | Token::RParen
            | Token::RBracket
    )
}

fn assigns(tokens: &[Token], i: usize) -> bool {
    match tokens.get(i) {
        Some(Token::Assign | Token::PlusEq | Token::MinusEq | Token::MulEq | Token::DivEq) => true,
        Some(Token::And | Token::Or | Token::Xor | Token::Shl | Token::Shr | Token::Mod) => {
            tokens.get(i + 1) == Some(&Token::Assign)
        }
        _ => false,
    }
}

fn ends_line(t: Option<&Token>) -> bool {
    matches!(t, None | Some(Token::Newline | Token::Eof))
}

pub fn soften(tokens: &mut [Token], words: &[Option<String>]) {
    let mut names: HashMap<String, Name> = HashMap::new();
    let mut declared: Vec<usize> = vec![];
    let mut fields: Vec<usize> = vec![];
    let mut declare = |i: usize, callable: bool, tokens: &[Token]| {
        if is_soft(tokens, words, i) {
            let n = names.entry(words[i].clone().unwrap()).or_insert(Name { callable: false });
            n.callable |= callable;
            declared.push(i);
        }
    };
    let mut in_type = false;
    for i in 0..tokens.len() {
        let starts = i == 0 || matches!(tokens[i - 1], Token::Newline | Token::Colon | Token::Semicolon);
        match &tokens[i] {
            Token::TypeKw if starts && !in_type && !assigns(tokens, i + 1) => in_type = true,
            Token::EndType => in_type = false,
            Token::TypeKw if i > 0 && tokens[i - 1] == Token::End => in_type = false,
            // the names of `var a, b = 1, c` / `dim a(3) as byte, c`
            Token::Var | Token::Let | Token::Dim | Token::Const => {
                let mut depth = 0;
                let mut k = i + 1;
                let mut at_name = true;
                while let Some(t) = tokens.get(k) {
                    match t {
                        Token::Newline | Token::Eof | Token::Var | Token::Let | Token::Dim => break,
                        Token::LParen | Token::LBracket => depth += 1,
                        Token::RParen | Token::RBracket => depth -= 1,
                        _ if at_name => {
                            let mut callable = tokens.get(k + 1) == Some(&Token::LParen);
                            for t in &tokens[k + 1..] {
                                match t {
                                    Token::Array | Token::ArrayWord => callable = true,
                                    Token::Newline | Token::Eof | Token::Comma => break,
                                    _ => {}
                                }
                            }
                            declare(k, callable, tokens);
                        }
                        // `var a: byte, b` goes on; `var a : print x` is over
                        Token::Colon if !matches!(tokens.get(k + 1), Some(Token::Int | Token::Word | Token::Float | Token::Str | Token::Ident(_))) => break,
                        _ => {}
                    }
                    at_name = depth == 0 && *t == Token::Comma;
                    k += 1;
                }
            }
            Token::For => {
                let k = if tokens.get(i + 1) == Some(&Token::Var) { i + 2 } else { i + 1 };
                if tokens.get(k + 1) == Some(&Token::Assign) {
                    declare(k, false, tokens);
                }
            }
            Token::Sub | Token::Fn if i == 0 || !matches!(tokens[i - 1], Token::End | Token::Bye) => {
                declare(i + 1, true, tokens);
                if tokens.get(i + 2) == Some(&Token::LParen) {
                    let mut k = i + 3;
                    let mut at_name = true;
                    while let Some(t) = tokens.get(k) {
                        if matches!(t, Token::RParen | Token::Newline | Token::Eof) {
                            break;
                        }
                        if at_name {
                            declare(k, false, tokens);
                        }
                        at_name = *t == Token::Comma;
                        k += 1;
                    }
                }
            }
            Token::Label | Token::Goto | Token::Gosub | Token::Call => {
                if is_soft(tokens, words, i + 1) {
                    fields.push(i + 1);
                }
            }
            Token::Dot => {
                if is_soft(tokens, words, i + 1) {
                    fields.push(i + 1);
                }
            }
            // `color: int` / `speed AS INTEGER` in a `type` block
            _ if in_type
                && starts
                && is_soft(tokens, words, i)
                && matches!(tokens.get(i + 1), Some(Token::Colon | Token::Ident(_))) =>
            {
                fields.push(i)
            }
            _ => {}
        }
    }
    for i in declared.into_iter().chain(fields) {
        tokens[i] = Token::Ident(words[i].clone().unwrap());
    }
    if names.is_empty() {
        return;
    }
    let mut stmt_start = 0;
    for i in 0..tokens.len() {
        let prev = if i == 0 { Token::Newline } else { tokens[i - 1].clone() };
        let starts = matches!(
            prev,
            Token::Newline | Token::Colon | Token::Then | Token::Else | Token::Do | Token::Repeat
        );
        if starts {
            stmt_start = i;
        }
        if !is_soft(tokens, words, i) {
            continue;
        }
        let word = words[i].clone().unwrap();
        let Some(name) = names.get(&word) else { continue };
        let next = tokens.get(i + 1);
        let is_name = if next == Some(&Token::LParen) && !name.callable {
            false // the built-in function
        } else if starts || prev == Token::Semicolon {
            let value_after = !assigns(tokens, i + 1)
                && !matches!(next, Some(Token::LBracket | Token::Dot | Token::LParen))
                && !(name.callable && ends_line(next));
            if prev == Token::Semicolon && tokens.get(stmt_start) == Some(&Token::Print) {
                // `print a; speed` prints it; `print a; speed 4` is a new statement
                !value_after || !next.is_some_and(|t| ends_value(t) && *t != Token::RParen)
            } else {
                !value_after
            }
        } else if ends_value(&prev) {
            false // `step` in `for i = a to b step 2`
        } else if prev == Token::Comma && matches!(word.as_str(), "on" | "off") {
            tokens.get(stmt_start) != Some(&Token::Sprite)
        } else {
            !is_command_word(&prev, &word)
        };
        if is_name {
            tokens[i] = Token::Ident(word);
        }
    }
}
