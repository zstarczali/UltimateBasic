// 1.6.8: mistakes that used to crash the compiler or assemble silently to a wrong address are
// compile errors now: a sprite number that is not a constant 0-7, an inline-asm branch out of
// range, an undefined inline-asm label. `sprite multicolor` is the long form of `sprite multi`.

mod common;
use common::cpu6502::Cpu;
use ultimate_basic::compiler::{compile, CompileOptions};

const OPTS: CompileOptions = CompileOptions { basic_stub: false, explicit: false, basic_print: false };

fn errors(src: &str) -> Vec<String> {
    compile(src, &OPTS).errors
}

#[test]
fn sprite_multicolor_is_the_long_form_of_multi() {
    for src in ["sprite multicolor 3, on\n", "sprite multi 3, on\n"] {
        let res = compile(src, &OPTS);
        assert!(res.errors.is_empty(), "{src}: {:?}", res.errors);
        let mut cpu = Cpu::new(&res.prg);
        cpu.run_until_main_rts(10_000);
        assert_eq!(cpu.mem[0xD01C] & 0x08, 0x08, "{src}");
    }
}

#[test]
fn a_sprite_number_in_a_variable_is_an_error_not_a_crash() {
    let errs = errors("var i = 2\nsprite on i\nsprite multicolor i, on\nsprite 1 + i, 10, 20\n");
    assert!(errs.iter().any(|e| e.contains("sprite on: the sprite number must be a constant")), "{errs:?}");
    assert!(errs.iter().any(|e| e.contains("sprite multicolor:")), "{errs:?}");
    assert!(errs.iter().any(|e| e.starts_with("sprite:")), "{errs:?}");
}

#[test]
fn a_sprite_number_over_7_is_an_error() {
    let errs = errors("sprite color 8, 1\n");
    assert!(errs.iter().any(|e| e.contains("sprite number 8 is out of range")), "{errs:?}");
}

#[test]
fn an_inline_asm_branch_out_of_range_is_an_error() {
    let body = "  NOP\n".repeat(200);
    let errs = errors(&format!("asm {{\n  BEQ far\n{body}far:\n  RTS\n}}\n"));
    assert!(errs.iter().any(|e| e.contains("branch target is 200 bytes away")), "{errs:?}");
    // 127 bytes forward still fits
    let body = "  NOP\n".repeat(127);
    let errs = errors(&format!("asm {{\n  BEQ near\n{body}near:\n  RTS\n}}\n"));
    assert!(errs.is_empty(), "{errs:?}");
}

#[test]
fn an_undefined_inline_asm_label_is_an_error() {
    let errs = errors("asm {\n  JMP nowhere\n}\n");
    assert!(errs.iter().any(|e| e.contains("undefined label")), "{errs:?}");
}

/// Incomplete statements used to compile (a missing operand counted as 0) and crash at run time.
#[test]
fn incomplete_statements_are_errors() {
    for (src, message) in [
        ("if", "expected a value"),
        ("if x ==", "expected a value"),
        ("if x == 1 then", "'if' without 'end'"),
        ("var", "expected a name after 'var'"),
        ("var y =", "expected a value"),
        ("for", "expected a name after 'for'"),
        ("for x = 0 to", "expected a value"),
        ("for x = 0 5\nnext", "expected 'to'"),
        ("for x = 0 to 5", "'for' without 'next'"),
        ("while x", "'while' without 'end'"),
        ("repeat", "'repeat' without 'until'"),
        ("select x", "'select' without 'end'"),
        ("sub a()", "'sub' without 'end'"),
        ("fn", "expected a name after 'fn'"),
        ("goto", "expected a name after 'goto'"),
        ("goto bye", "expected a name after 'goto', got 'bye'"),
        ("gosub", "expected a name after 'gosub'"),
        ("label", "expected a name after 'label'"),
        ("load", "expected a quoted file name after 'load'"),
        ("save", "expected a quoted file name after 'save'"),
        ("save \"A\"", "save needs an address and a length"),
        ("include \"no-such-file.ub\"", "include: cannot read"),
        ("break", "'break' outside a loop"),
        ("continue", "'continue' outside a loop"),
        ("poke 1", "expected a value"),
        ("x = 1 +", "expected a value"),
        ("x = (1", "missing ')'"),
        ("x = abs(1", "missing ')'"),
        ("print \"abc", "a string without its closing"),
        ("music", "music: expected play"),
        ("read", "expected a name after 'read'"),
        ("data", "data: expected a number"),
        ("sys x", "'x' is not a constant"),
        ("sprite multicolor 0", "expected 'on' or 'off'"),
        ("sound x, 1, 1", "sound: channel must be a constant"),
        // these two never came back
        ("chardef", "'chardef' without 'end'"),
        ("sprdef 0\n1, 2", "'sprdef' without 'end'"),
    ] {
        let errs = errors(&format!("var x = 1\n{src}\n"));
        assert!(errs.iter().any(|e| e.contains(message)), "{src:?}: {errs:?}");
    }
}

#[test]
fn a_syntax_error_is_reported_once_with_its_line() {
    let errs = errors("var x = 1\n\npoke\nprint x\n");
    assert_eq!(errs, ["line 3: expected a value, got the end of the line"]);
}

#[test]
fn complete_statements_stay_accepted() {
    for src in [
        "var x\nif x then return end\nprint x;\nreturn\n",
        "var x = 1\nwhile x\nif x == 1 then break end\nend\n",
        "var x = joy()\nx = (x + 1) * abs(x)\n",
        "sub a\nend\na\n",
    ] {
        assert_eq!(errors(src), Vec::<String>::new(), "{src:?}");
    }
}

#[test]
fn option_explicit_in_the_source() {
    let errs = errors("option explicit\nvar a: int = 1\nvar b = 2\n");
    assert_eq!(errs.len(), 1, "{errs:?}");
    assert!(errs[0].contains("'var b' has no type"), "{errs:?}");
}

#[test]
fn unknown_type_name_is_one_error() {
    for src in ["let b: foo = 1\n", "var b as foo\n", "sub s(b: foo)\nend\n", "fn b(): foo\nreturn 1\nend\n"] {
        let errs = errors(src);
        assert_eq!(errs.len(), 1, "{src:?}: {errs:?}");
        assert!(errs[0].starts_with("line 1: ") && errs[0].contains("unknown type 'foo'"), "{errs:?}");
    }
    // `:` after a fn head still separates a statement
    assert_eq!(errors("fn f(a) : return a\nend\nprint f(1)\n"), Vec::<String>::new());
}
