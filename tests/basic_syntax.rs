//! Accepted spellings (QBasic / C64 BASIC forms, keywords as names, lists) and the
//! mistakes that must be compile errors. Programs run on the 6502 emulator.

mod common;

use common::cpu6502::*;
use ultimate_basic::compiler::{compile, CompileOptions};

fn errors(src: &str) -> Vec<String> {
    compile(src, &CompileOptions { basic_stub: false, ..Default::default() }).errors
}

#[track_caller]
fn prints(src: &str, expected: &str) {
    let r = compile(src, &CompileOptions { basic_stub: false, ..Default::default() });
    assert!(r.errors.is_empty(), "{src}\n{:?}", r.errors);
    let mut cpu = Cpu::new(&r.prg);
    cpu.run(3_000_000);
    let out = String::from_utf8_lossy(&cpu.output).replace('\r', "\n");
    assert_eq!(out, expected, "{src}");
}

#[track_caller]
fn fails(src: &str, expected: &[&str]) {
    let e = errors(src);
    for x in expected {
        assert!(e.iter().any(|e| e.contains(x)), "{src}\nexpected '{x}' in {e:?}");
    }
    assert!(!expected.is_empty() || e.is_empty(), "{src}\n{e:?}");
}

#[test]
fn compound_assignment_and_inc_of_elements() {
    prints(
        "var a = array(3)\na[0] += 5 : a[1] = 10 : a[1] -= 3 : inc a[2] : inc a[2] : dec a[1]\n\
         a[0] *= 3 : a[0] and= 7 : a(2) shl= 2\nprint a[0]; \",\"; a[1]; \",\"; a[2]",
        "7,6,8\n",
    );
    prints(
        "type T\nx: byte\nw: word\nendtype\nvar t: T = array(3)\nvar i = 1\n\
         t[i].x += 4 : t[i].w += 1000 : inc t[i].w : t[2].x = 9 : dec t[2].x\n\
         print t[1].x; \",\"; t[1].w; \",\"; t[2].x",
        "4,1001,8\n",
    );
    prints(
        "dim w(3) as integer, n as byte\nw(1) = -5 : w(1) -= 10 : w(1) *= 2 : inc w(1)\nprint w(1)\n\
         dim d(2) as double\nd(1) = 1.5 : d(1) *= 3 : inc d(1)\nprint d(1)\n\
         dim t$(2)\nt$(1) = \"a\" : t$(1) += \"b\" : t$(1) += t$(1)\nprint t$(1)",
        "-29\n5.5\nabab\n",
    );
    // the index is evaluated once
    prints(
        "var n = 0\nvar a = array(4)\nfn nxt()\nn += 1\nreturn n\nend\na[nxt()] += 7\nprint n; a[1]; a[2]",
        "170\n",
    );
}

#[test]
fn declaration_lists_and_types() {
    prints("var a, b: word, c = 3\na = 5 : b = 1000\nprint a; \",\"; b; \",\"; c", "5,1000,3\n");
    prints("var a, b = 2, c, d = 4\nprint a; b; c; d", "0204\n");
    prints("var v, t = array(4), w\nt[1] = 5\nprint v; t[1]; w", "050\n");
    prints("dim a: byte, b: word = 300\nprint a; b", "0300\n");
    prints("var b: bool = true\nif b then print \"t\"\nb = false\nif not b then print \"f\"\nprint true; false", "t\nf\n10\n");
    prints("dim name$, n$(3)\nname$ = \"joe\" : n$(1) = \"bob\"\nprint name$; n$(1); \":\"; n$(0)", "joebob:\n");
    prints("dim a$, n as word, b$, c$ = \"x\", m\nn = 1000 : a$ = \"q\" : b$ = a$\nprint a$; n; b$; c$; m", "q1000qx0\n");
}

#[test]
fn constants_of_every_type() {
    prints(
        "const F = 1.5\nconst S = \"HI\", N = 7, M = N * 2\nconst B: byte = 9\nvar x: float = F\nprint x; S; N; M; B",
        "1.50HI7149\n",
    );
    fails("const K = 1\nK = 5", &["line 2: 'k' is a constant"]);
    fails("const K = 1\ninc K", &["line 2: 'k' is a constant"]);
    fails("const K = 1\nconst K = 2", &["line 2: constant 'k' already has another value (line 1)"]);
    fails("const K = 1\nconst K = 1", &[]);
}

#[test]
fn select_forms() {
    for x in ["select x", "select case x"] {
        for other in ["else:", "case else:"] {
            let src = format!(
                "var x\nfor x = 1 to 9 step 2\n{x}\ncase 1, 2: print \"a\";\ncase 3 to 5: print \"b\";\n\
                 case is > 8: print \"c\";\n{other} print \"d\";\nend\nnext"
            );
            prints(&src, "abbdc");
        }
    }
    prints("var s = \"yes\"\nselect s\ncase \"no\": print \"n\"\ncase \"yes\": print \"y\"\nend", "y\n");
    prints("var w: word = 300\nselect w\ncase 44: print \"low byte\"\ncase 300: print \"ok\"\nend", "ok\n");
}

#[test]
fn block_endings() {
    prints(
        "var i = 0\nwhile i < 2\ni += 1\nend while\nfor i = 1 to 3\nprint i;\nend for\nif i = 4 then\nprint \"four\"\nendif\n\
         while i < 6\ni += 1\nendwhile\nprint i\nsub q()\nprint \"q\"\nendsub\nq",
        "123four\n6\nq\n",
    );
    prints("for i = 1 to 2 : for n = 1 to 2 : print i * n; : next n, i", "1224");
    fails("var i, j\nfor i = 1 to 3\nnext j", &["line 3: 'next j' closes 'for i' (line 2)"]);
}

#[test]
fn data_read_restore() {
    prints(
        "const Q = 4\nvar x, y\nvar a = array(4)\nvar w: word = 700\ndata 1, 2, 3, Q\nread x, y\nread a[x]\nread w\n\
         print x; y; a[1]; w\nrestore\nread x\nprint x",
        "1234\n1\n",
    );
    fails("data 1,,2", &["line 1: data: expected a number"]);
}

#[test]
fn undeclared_for_counter_gets_a_type_that_fits() {
    prints(
        "for i = 1 to 3 : print i; : next\nfor j = 250 to 260 step 5 : print j; \" \"; : next\n\
         for k = 2 to -2 step -2 : print k; \" \"; : next k\nfor z = 0 to 1 step 0.5 : print z; \" \"; : next",
        "123250 255 260 2 0 -2 0 .5 1 ",
    );
    let r = compile("for i = 1 to 3\nnext", &CompileOptions { explicit: true, ..Default::default() });
    assert!(r.errors.iter().any(|e| e.contains("line 1: 'explicit' mode")), "{:?}", r.errors);
}

#[test]
fn equals_compares_inside_an_expression() {
    prints("var x = 1, y\nprint x = 1, (x = 2)\ny = (x = 1)\nprint y", "10\n1\n");
}

#[test]
fn number_literals_print_and_locate() {
    prints("print 0xFF; \" \"; &HFF; \" \"; &B101; \" \"; 0x1234\n? \"q\"", "255 255 5 4660\nq\n");
    prints("locate 3, 5 : print \"x\"", "x\n");
    prints("const B = 50000\nprint 50000; \" \"; B, $C000\nif B > 40000 then print 40000 else print 1", "50000 5000049152\n40000\n");
    fails("print $", &["line 1: expected hexadecimal digits after '$'"]);
    fails("print 0x", &["line 1: expected hexadecimal digits after '0x'"]);
}

#[test]
fn swap_values() {
    prints(
        "var a = 1, b = 2\nswap a, b\nprint a; b\nvar z = array(3)\nz[0] = 7 : z[1] = 8\nswap z[0], z[1]\nprint z[0]; z[1]\n\
         var s = \"x\", t = \"y\"\ns = s + \"1\" : t = t + \"2\"\nswap s, t\nprint s; t\n\
         var d as double = 2.5, e as double\nswap d, e\nprint d; e",
        "21\n87\ny2x1\n02.5\n",
    );
}

#[test]
fn on_goto_and_gosub() {
    prints(
        "var x\nfor x = 0 to 4\non x gosub a, b, c\nnext\non 2 goto d, e\nprint \"none\"\nlabel d\nprint \"d\"\nlabel e\n\
         print \"e\"\nend\nlabel a\nprint \"A\";\nreturn\nlabel b\nprint \"B\";\nreturn\nlabel c\nprint \"C\"\nreturn",
        "ABC\ne\n",
    );
}

#[test]
fn string_functions_of_the_prelude() {
    prints(
        "var n = 5\nprint instr(\"hello world\", \"wor\"); instr(\"abc\", \"x\"); instr(\"abc\", \"\")\n\
         print ucase$(\"a\") + \"b\" + hex$(n); \" \"; hex$(255); \" \"; hex$(4096); \" \"; hex$(48879)\n\
         if inkey$ = \"\" then print \"none\"",
        "701\nab05 FF 1000 BEEF\nnone\n",
    );
    // $0E: the lowercase character set, where letter case exists
    prints("lowercase\nprint ucase$(\"abC1\"); lcase$(\"aBC1\")", "\u{e}abc1ABC1\n");
    // a function of the program with that name comes first
    prints("fn instr(a, b)\nreturn a + b\nend\nprint instr(1, 2)", "3\n");
}

#[test]
fn functions_that_return_strings() {
    prints(
        "fn f(x): string\nreturn \"v\" + str$(x)\nend\nvar s = f(5)\nprint s; f(6); \"<\" + f(7) + \">\"\n\
         if f(1) = f(2) then print \"bad\" else print \"differ\"\nif f(3) = f(3) then print \"same\"\n\
         s = f(1) + f(2) + left$(f(3), 2) + \"!\"\nprint s; len(s)",
        "v005v006<v007>\ndiffer\nsame\nv001v002v0!11\n",
    );
    // nested calls, no declared result type
    prints(
        "fn u(t: string)\nreturn \"[\" + t + \"]\"\nend\nvar a$ = \"q\"\nprint u(\"a\" + u(\"b\" + u(a$)) + \"c\") + u(\"z\")",
        "[a[b[q]]c][z]\n",
    );
    prints(
        "function g(a$, n) as string\ng = a$ + \"!\" + left$(a$, n)\nend function\nprint g(\"abc\", 2); g(\"x\" + g(\"yz\", 1), 3)",
        "abc!abxyz!y!xyz\n",
    );
    // a numeric function that builds strings, called while a string is being built
    prints(
        "fn cnt(n)\nvar t$ = \"ab\" + str$(n)\nreturn len(t$)\nend\nprint \"x\" + left$(\"abcdefgh\", cnt(1)) + \"y\"",
        "xabcdey\n",
    );
    fails("fn g(x): string\n\nreturn x\nend\nprint g(1)", &["line 3: function 'g' returns a string"]);
}

#[test]
fn text_of_two_numbers_compares() {
    prints("var a: word = 1000, b: word = 2000\nif str$(a) = str$(b) then print \"same\" else print \"differ\"", "differ\n");
}

#[test]
fn keywords_as_names() {
    prints(
        "sub color_it(color, speed)\nprint color; speed\nend\n\
         fn clamp(val, lo, hi)\nif val < lo then return lo\nif val > hi then return hi\nreturn val\nend\n\
         var line = 3, data = 4, step = 2, max = 9, text = \"tx\", type = 5, screen = 6, at = 7, on = 8, play = 1\n\
         color_it(line, data)\nprint clamp(50, 3, 10); clamp(1, 3, 10); clamp(5, 3, 10)\n\
         print max; max(3, 200); text; type; screen; at; on; play\n\
         line = line + 1 : data += 2 : inc type\nprint line; data; type\n\
         for i = 0 to 10 step 5 : print i; step; \" \"; : next\ncolor border 1\nprint at 1, 1, text;",
        "34\n1035\n9200tx56781\n466\n02 52 102 tx",
    );
    prints("var speed: byte = 3\nspeed 4\nspeed = 5\nprint speed\nspeed speed\nspeed max", "5\n");
    prints("var color = array(4)\ncolor[1] = 5 : color(2) = 6\nprint color[1]; color(2)\ncolor text color[1]", "56\n");
    prints(
        "type T\ncolor: byte\nspeed AS INTEGER\ntype: byte\nend type\nvar t: T = array(2)\n\
         t[1].color = 4 : t[1].speed = -5 : t[1].type = 6\nprint t[1].color; t[1].speed; t[1].type",
        "4-56\n",
    );
    fails("var next = 1", &["expected a name after 'var', got 'next'"]);
}

#[test]
fn wrong_calls() {
    fails(
        "sub s(a, b)\nend\ns(1)\ns 1, 2, 3\ns 1, 2\nvar f = zz(1)",
        &[
            "line 3: 's' takes 2 arguments, 1 given",
            "line 4: 's' takes 2 arguments, 3 given",
            "line 6: Undefined subroutine: zz",
        ],
    );
    fails("sub s()\nend\nsub s(a)\nend", &["line 3: 's' is already defined at line 1"]);
    fails("label a\nlabel a", &["line 2: label 'a' is already defined at line 1"]);
}

#[test]
fn wrong_types() {
    fails("var x = 1\nx[2] = 3", &["line 2: 'x' is not an array or a string"]);
    fails("var a = array(3)\na = 5", &["line 2: 'a' is an array: use a[index]"]);
    fails("var s = \"a\"\ns = 5", &["line 2: 's' is a string: use str$"]);
    fails("var x = 1\nx = \"a\"", &["line 2: 'x' is a number"]);
    fails("var x = 1\nx = 70000", &["line 2: 70000 does not fit into 'x'"]);
    // the line stays right after a function that returns by name
    fails("function q(x as byte) as byte\nq = x\nend function\nvar b = 1\nb = \"x\"", &["line 5: 'b' is a number"]);
    // the address of a string, a character of it, chr$ as a byte
    prints("var s = \"abc\"\nvar p: word = s\nvar c = chr$(65)\nc = chr$(66)\nprint s[1]; \" \"; peek(p); \" \"; c", "98 97 66\n");
}

#[test]
fn missing_commas_and_unknown_instructions() {
    fails("poke 53280 5", &["line 1: expected ',', got 5"]);
    fails("type Q\nx: byte", &["line 1: 'type' without 'endtype'"]);
    fails("print 1\nasm {\n lda #1\n foo $10\n}", &["line 2: asm: unknown instruction 'FOO'"]);
    // a pair of braces in a comment does not end the block
    prints("asm {\n lda #65 ; the asm { $A9 } form\n jsr $ffd2\n}", "A");
    fails("asm {\n sta #5\n}", &["asm: STA does not have this addressing mode"]);
}

fn warnings(src: &str) -> Vec<String> {
    let r = compile(src, &CompileOptions { basic_stub: false, ..Default::default() });
    assert!(r.errors.is_empty(), "{src}\n{:?}", r.errors);
    r.warnings
}

#[track_caller]
fn warns(src: &str, expected: &str) {
    let w = warnings(src);
    assert!(w.iter().any(|w| w.contains(expected)), "{src}\nexpected '{expected}' in {w:?}");
}

#[test]
fn routine_variables_are_local() {
    prints(
        "var a = 1\nsub t()\nvar a = 9\nprint a; global.a\nglobal.a = 5\na += 1\nprint a; global.a\nend\nt()\nprint a",
        "91\n105\n5\n",
    );
    // without a declaration, the program's variable
    prints("var a = 1\nsub t()\na += 1\nlet a = a * 10\nend\nt()\nprint a", "20\n");
    // counters: the caller's loop goes on
    prints("for i = 1 to 3\nrow()\nnext\nsub row()\nfor i = 1 to 2 : print i; : next\nend", "121212");
    prints("var i = 9\nr()\nprint i\nsub r()\nfor var i = 5 to 6 : print i; : next\nend", "569\n");
    // the initializer sees the program's variable
    prints("var x = 7\nfn f(n)\nvar x = x + n\nreturn x\nend\nprint f(3); \" \"; x", "10 7\n");
    // the same name with other types and sizes
    prints(
        "sub p()\ndim t(3) as integer\nt(1) = 1000 : print t(1)\nend\nsub q()\ndim t(1, 1) as string\n\
         t(1, 1) = \"Q\" : print t(1, 1)\nend\np() : q()",
        "1000\nQ\n",
    );
    prints("var s$ = \"G\"\nfn f$(n)\nvar s$ = \"L\" + chr$(n)\nreturn s$ + global.s$\nend\nprint f$(65); s$", "LAGG\n");
    prints("dim shared n as integer\nn = 4\nsub s\nshared n\nn = n + 1000\nend sub\ns\nprint n", "1004\n");
    warns("var score = 5\nsub reset()\nvar score = 0\nend\nreset()", "line 3: warning: 'score' is a new variable of 'reset'");
    warns("sub a()\nvar v = 5\nend\nsub b()\nprint v\nend\na() : b()", "line 2: warning: 'v' is declared in 'a'");
    fails("sub a()\nvar v = 5\nend\na()\nprint v", &["line 2: 'v' is declared in 'a', but the main program uses it"]);
    // messages have the names of the source
    fails("var q = 1\nsub a()\nvar q = 2\nq = \"x\"\nend\na()", &["line 4: 'q' is a number"]);
    assert_eq!(warnings("var a = 1\nsub t()\nvar a = 9\nprint a\nend\nt()\nprint a"), Vec::<String>::new());
}

#[test]
fn locals_in_included_files() {
    let dir = std::env::temp_dir().join(format!("ub-locals-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("lib.ub"), "sub lib()\nvar i = 40\ntotal += i\nend\n").unwrap();
    let src = "include \"lib.ub\"\nvar total = 0\nvar i = 2\nlib()\nprint i; \" \"; total";
    let r = ultimate_basic::compiler::compile_with_path(
        src,
        &CompileOptions { basic_stub: false, ..Default::default() },
        Some(&dir.join("main.ub")),
    );
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let mut cpu = Cpu::new(&r.prg);
    cpu.run(3_000_000);
    assert_eq!(String::from_utf8_lossy(&cpu.output), "2 40\r");
}

#[test]
fn struct_variables_and_copies() {
    let t = "type TP\nvar x: int\nvar hp: word = 1000\nvar name: string * 8 = \"BOB\"\nendtype\n";
    prints(
        &format!("{t}var p: TP\nvar q: TP\nvar t: TP = array(3)\np.x = 7 : p.hp += 5\nq = p\nq.name = \"ANN\"\nt[2] = q\n\
                  print t[2].x; t[2].hp; t[2].name; p.name\np = t[1]\nprint p.x; p.hp; p.name\nvar r: TP = q\nprint r.name"),
        "71005ANNBOB\n01000BOB\nANN\n",
    );
    // as an argument, by reference; a parameter hides a global of the same name
    prints(
        &format!("{t}var e: TP\nvar o: TP\nsub hit(e: TP)\ne.hp -= 1\nend\nhit(o) : hit(o)\nprint o.hp; \" \"; e.hp"),
        "998 1000\n",
    );
    // a local starts afresh at each call
    prints(&format!("{t}sub l()\nvar p: TP\np.x += 1\nprint p.x; p.hp; p.name\nend\nl() : l()"), "11000BOB\n11000BOB\n");
    prints(
        "type tp\nx as integer\nend type\ndim a as tp, b as tp\ndim c(4) as tp\na.x = -5\nc(4) = a\nb = c(4)\nprint b.x\n\
         dim d, e as tp\ne.x = 3 : d = e : print d.x",
        "-5\n3\n",
    );
    fails("type A\nx: int\nendtype\ntype B\nx: int\nendtype\nvar p: A\nvar q: B\np = q", &["line 9: a 'b' cannot be stored in a 'a'"]);
    fails(&format!("{t}var p: TP\np = 5"), &["line 7: expected a 'tp' to copy"]);
    fails(&format!("{t}var p: TP\nprint p.nope"), &["line 7: unknown field 'nope' on struct 'p'"]);
    fails(&format!("{t}var p: TP\nsub a()\nvar p: TP\nend\nzz = 1"), &["line 10: variable 'zz'"]);
}

#[test]
fn byte_sums_in_wide_places_are_exact() {
    let ab = "var a = 200, b = 100\nvar w: word\n";
    prints(&format!("{ab}w = a + b : print w\nw = (a + b) / 2 : print w\nw = a + b - 1 : print w"), "300\n150\n299\n");
    prints(&format!("{ab}print a + b; \" \"; a * b"), "300 20000\n");
    prints(&format!("{ab}var i: integer = b - a\nprint i\nvar f: float = a + 1\nprint f"), "-100\n201.00\n");
    prints(&format!("{ab}fn s(x, y): word\nreturn x + y\nend\nsub p(v: word)\nprint v\nend\nprint s(a, b)\np(a + b)"), "300\n300\n");
    prints(&format!("{ab}var c: byte = a + b\nprint c"), "44\n");
    warns("var a = 1, b = 2\nvar c = a + b", "line 2: warning: 'c' becomes a byte (0-255), but its value can reach 510");
    for quiet in ["var c: byte = a + b", "var c: word = a + b", "var c = a + 1", "var c = (a + b) and 15"] {
        assert_eq!(warnings(&format!("var a = 1, b = 2\n{quiet}")), Vec::<String>::new(), "{quiet}");
    }
}

#[test]
fn option_integer() {
    prints(
        "option integer\nvar a = 200, b = 100\nvar c = a + b\nprint c; \" \"; b - a\nif a + b > 250 then print \"big\"\n\
         fn add(x, y)\nreturn x + y\nend\nvar r = add(300, -400)\nprint r\ndim z(3)\nz(1) = -7 : print z(1)\n\
         var adr = $D020\nprint adr\nvar s = \"text\"\nprint s\nfor i = 254 to 256 : print i; : next",
        "300 -100\nbig\n-100\n-7\n53280\ntext\n254255256",
    );
}

#[test]
fn string_lengths() {
    prints(
        "dim s as string * 200, n(3) as string * 5, k as string * 3\nvar i\nfor i = 1 to 150 : s = s + \"X\" : next\n\
         print len(s)\ns = s + s : print len(s)\nn(1) = \"ABCDEFGH\" : print n(1)\nn(2) = n(1) + \"Z\" : print n(2)\n\
         k = \"ABCDEF\" : print k\nk = n(1) + k : print k\nsub q(v: string)\nprint len(v)\nend\nq(s + \"\")",
        "150\n200\nABCDE\nABCDE\nABC\nABC\n200\n",
    );
    prints("var a, b: string * 2\na = str$(1234) : b = a + a\nprint a; b", "1212\n");
    fails("var s: string * 300", &["1 to 254"]);
}

#[test]
fn code_after_end_never_runs() {
    warns("if 1 = 1 then\nprint \"A\"\nend\nend\nprint \"B\"", "line 4: warning: this 'end' closes no block");
    for quiet in ["print 1\nend\nsub s()\nend", "goto a\nend\nlabel a\nprint 1", "print 1\nend\ndata 1, 2", "print 1\nend"] {
        assert_eq!(warnings(quiet), Vec::<String>::new(), "{quiet}");
    }
}
