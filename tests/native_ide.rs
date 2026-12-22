// The native IDE (native/ide.ub) in the test emulator with a REU: keys typed into the editor,
// F3_RUN compiles and runs the program on the "C64", and its output must be the same as the
// output of the same source compiled by this (PC) compiler.
//
// native/gen.ub and native/asm/*.bin are made by `python native/build.py` and committed.

mod common;
use common::cpu6502::{Cpu, Reu};
use ultimate_basic::compiler::{compile_with_path, CompileOptions};

const F3_RUN: u8 = 134;
const F4_COMPILE: u8 = 138;
const CTRL_X: u8 = 24;

fn build(file: &str) -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("native").join(file);
    let src = std::fs::read_to_string(&path).unwrap();
    let r = compile_with_path(&src, &CompileOptions::default(), Some(&path));
    assert!(r.errors.is_empty(), "{file}: {:?}", r.errors);
    r.prg
}

/// The IDE with a REU and the start disk (the compiler UB64C on it).
fn machine() -> Cpu {
    static PRGS: std::sync::OnceLock<(Vec<u8>, Vec<u8>)> = std::sync::OnceLock::new();
    // UB64C: only its first part, as native/build.py writes it (the second part is in UB64HELP)
    let (ide, comp) = PRGS.get_or_init(|| {
        let comp = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("native/ub64c.prg");
        (build("ide.ub"), std::fs::read(comp).expect("run python native/build.py"))
    });
    let mut cpu = Cpu::new(ide);
    // RAM the program does not load holds the power-on pattern of a real C64 (VICE: $FF $FF 0 0 0 0 $FF $FF ...),
    // so a byte read before it is written is caught as on the real machine
    let end = 0x0801 + ide.len() - 2;
    for a in (0x02..0x100).chain(0x0400..0x0800).chain(end..0xD000) {
        cpu.mem[a] = if ((a + 2) / 4) % 2 == 0 { 0xFF } else { 0 };
    }
    // an REU powers up with anything in it (VICE too): a pseudo-random pattern, never zeros
    let mut reu = Reu::new(512 * 1024);
    let mut x: u32 = 0x1234_5678;
    for b in reu.mem.iter_mut() {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        *b = x as u8;
    }
    cpu.reu = Some(reu);
    cpu.disk.insert(b"UB64C".to_vec(), comp.clone());
    // the opening screen and the help, written by native/build.py
    let help = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("native/ub64help.prg");
    cpu.disk.insert(b"UB64HELP".to_vec(), std::fs::read(help).expect("run python native/build.py"));
    // the run-time library (rtlink.bin + rt.bin), which the IDE keeps in REU bank 7
    let rt = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("native/ub64rt.prg");
    cpu.disk.insert(b"UB64RT".to_vec(), std::fs::read(rt).expect("run python native/build.py"));
    // the compiler's modules (map load), REU bank 7
    let x = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("native/ub64x.prg");
    cpu.disk.insert(b"UB64X".to_vec(), std::fs::read(x).expect("run python native/build.py"));
    cpu
}

/// The IDE's loader (fold_utf8 in ide.ub): the letter without its accent, '?' for anything else
fn fold_accent(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ő' => 'o',
        'ú' | 'ù' | 'û' | 'ü' | 'ű' => 'u',
        'Á' | 'À' | 'Â' | 'Ä' | 'Ã' | 'Å' => 'A',
        'É' | 'È' | 'Ê' | 'Ë' => 'E',
        'Í' | 'Ì' | 'Î' | 'Ï' => 'I',
        'Ó' | 'Ò' | 'Ô' | 'Ö' | 'Õ' | 'Ő' => 'O',
        'Ú' | 'Ù' | 'Û' | 'Ü' | 'Ű' => 'U',
        'ç' => 'c',
        'Ç' => 'C',
        'ñ' => 'n',
        'Ñ' => 'N',
        'ß' => 's',
        c if c.is_ascii() => c,
        _ => '?',
    }
}

/// ASCII text -> the keys that type it (lower case unshifted, upper case shifted).
fn keys_for(text: &str) -> Vec<u8> {
    // RETURN keeps the indentation of the line, so the leading spaces are not typed again
    // (typed, they would add up line after line)
    // As the IDE loads a file: a line keeps 80 characters, an accented letter loses its accent (like ub),
    // another one it cannot show becomes '?'
    let text: String = text
        .split('\n')
        .map(|l| l.trim_start().chars().take(80).map(fold_accent).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    text.bytes()
        .map(|c| match c {
            b'a'..=b'z' => c - 32,
            b'A'..=b'Z' => c + 128,
            b'\n' => 13,
            b'{' => 219,
            b'}' => 221,
            _ => c,
        })
        .collect()
}

struct Session {
    cpu: Cpu,
}

impl Session {
    fn run(keys: Vec<u8>) -> Session {
        let mut cpu = machine();
        cpu.keys.push_back(3); // STOP: away with the opening screen
        cpu.keys.extend(keys);
        cpu.keys.extend([CTRL_X, b'N']);
        cpu.run(400_000_000);
        Session { cpu }
    }

    /// Type the keys and stop when the IDE waits for the next one.
    fn stop(keys: Vec<u8>) -> Session {
        let mut cpu = machine();
        cpu.keys.push_back(3); // STOP: away with the opening screen
        cpu.keys.extend(keys);
        cpu.halt_when_idle = true;
        cpu.run(400_000_000);
        Session { cpu }
    }

    /// What the programs printed (the IDE's own CHR$(14) / CHR$(142) for the character set left out).
    fn output(&self) -> String {
        let out: Vec<u8> = self.cpu.output.iter().copied().filter(|&c| c != 14 && c != 142).collect();
        String::from_utf8_lossy(&out).into_owned()
    }

    /// The status line (row 24 of the shadow text at $C400).
    /// The message of the status line (from column 26, after "Ln N  Col N").
    fn status(&self) -> String {
        let row = &self.cpu.mem[0xC400 + 24 * 80 + 26..0xC400 + 25 * 80];
        String::from_utf8_lossy(row).trim_end().to_string()
    }

    /// The program the IDE compiled (REU bank 2, $0801..).
    fn program(&self) -> Vec<u8> {
        let reu = self.cpu.reu.as_ref().unwrap();
        let len = u16::from_le_bytes([self.cpu.mem[0xA7E4], self.cpu.mem[0xA7E5]]) as usize;
        let mut p = vec![0x01, 0x08];
        p.extend_from_slice(&reu.mem[2 * 0x10000 + 0x0801..2 * 0x10000 + len]);
        p
    }
}

/// Output of `src` compiled by the PC compiler.
fn pc_output(src: &str) -> String {
    let r = ultimate_basic::compiler::compile(src, &CompileOptions::default());
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let mut cpu = Cpu::new(&r.prg);
    cpu.run(50_000_000);
    String::from_utf8_lossy(&cpu.output).into_owned()
}

/// Type `src`, run it with F3_RUN (a key after it ends), quit; returns the session.
fn type_and_run(src: &str) -> Session {
    let mut keys = keys_for(src);
    keys.push(F3_RUN);
    keys.push(b' ');
    Session::run(keys)
}

/// `same_as_pc` with `input` for the program's INPUT (BASIN); the IDE itself reads GETIN only.
fn same_as_pc_input(src: &str, input: &str) {
    let r = ultimate_basic::compiler::compile(src, &CompileOptions::default());
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let mut pc = Cpu::new(&r.prg);
    pc.input.extend(input.bytes());
    pc.run(50_000_000);
    let mut cpu = machine();
    cpu.keys.push_back(3);
    cpu.keys.extend(keys_for(src));
    cpu.keys.extend([F3_RUN, b' ', CTRL_X, b'N']);
    cpu.input.extend(input.bytes());
    cpu.run(400_000_000);
    let s = Session { cpu };
    assert_eq!(s.output(), String::from_utf8_lossy(&pc.output), "status: {}", s.status());
}

fn same_as_pc(src: &str) {
    let s = type_and_run(src);
    assert_eq!(s.output(), pc_output(src), "status: {}", s.status());
}

#[test]
fn strings_same_as_pc() {
    same_as_pc(r#"var b = 7
var w: word = 1234
dim n as integer = -42
var s = "AB"
var t = ""
t = s + b + "/" + w + "/" + n
print t
print str$(b); str$(w); str$(n)
print len(t), val("123") + 1, asc("A")
print left$(t, 3); right$(t, 2); mid$(t, 2, 3); mid$(t, 3)
print s + "C"
if s = "AB" then print "EQ"
if s < "B" then print "LT"
print chr$(65) + "X"
t = chr$(66)
print t
"#);
}

#[test]
fn strings_in_expressions_same_as_pc() {
    same_as_pc(r#"var b = 7
var s: string = "HELLO"
var t: string = "WORLD"
var x = len(s) * 2 + 1
print x
print len(left$(t, b - 4)) + 1
if s <> t and b > 3 then print "NE"
if s = "HELLO" or b = 0 then print "OK"
print "A" + str$(b + 1)
print left$(right$(s + t, 7), 3)
s += "!"
print s, t
print s; " "; t
var i = 0
for i = 1 to 3
  t = t + str$(i)
next
print t
print mid$(t, len(s) - 3, 2)
var k = asc(s) - 64
print k
if left$(s, 1) >= "H" then print "GE"
if "ABC" < "ABD" then print "LT2"
print val("42") * 2
"#);
}

#[test]
fn input_same_as_pc() {
    same_as_pc_input(
        "var n: string = \"\"\ninput \"NAME\"; n\nvar a = 0\ninput a\nvar w: word = 0\ninput w\nprint \"HI \" + n + \"!\", a + 1, w + 1\n",
        "ZSOLT\r42\r1234\r",
    );
}

#[test]
fn ub64_md_string_example() {
    // the example of "Strings" in native/UB64.md
    same_as_pc_input(
        r#"var s: string = "HELLO"
dim t as string
var b = 7
var w: word = 1234
t = s + " " + b + "/" + w
s += "!"
print t; " "; len(t); " "; s
print left$(s, 3); right$(s, 2); mid$(s, 2, 3); mid$(s, 2)
print str$(b); " "; str$(w); " "; chr$(65); " "; val("42") + 1; " "; asc(s)
if s = "HELLO!" or s < t then print "COMPARED"
input "NAME"; t
print "HI " + t
"#,
        "C64\r",
    );
}

#[test]
fn data_read_same_as_pc() {
    same_as_pc(r#"const N = 4
var sinus = array(8)
data sinus: 128, 218, 255, 218
data sinus: 128, 37, 0, 37
var g = array_word(3)
data g: 1000, 2, 400
var a = 0
var b = 0
var w: word = 0
var i = 0
data 1, 2, 3, 255
data 4, 5, $41, 200, 1
for i = 0 to 5
  read a
  print a; " ";
next
read b
print b
read w
print w
for i = 0 to 7
  print sinus[i]; " ";
next
print
print g[0]; " "; g[1]; " "; g[2]
"#);
}

#[test]
fn multi_dimensional_arrays_same_as_pc() {
    same_as_pc(r#"var grid = array(4, 5)
var wm = array_word(3, 4)
dim t(2, 3) as integer
dim k(1, 2, 3) as byte
var r = 0
var c = 0
for r = 0 to 3
  for c = 0 to 4
    grid[r, c] = r * 10 + c
  next
next
print grid[2, 3]; " "; grid[3, 4]; " "; grid[7]
wm[1, 2] = 1000
wm[2, 3] = wm[1, 2] + 1
print wm[1, 2]; " "; wm[2, 3]; " "; wm[6]
t(2, 3) = -5
t(1, 0) = 77
print t(2, 3); " "; t(1, 0); " "; t[11]
k(1, 2, 3) = 9
k(0, 1, 2) = 8
print k(1, 2, 3); " "; k[23]; " "; k(0, 1, 2); " "; k[6]
var s = 0
for r = 0 to 3
  s = s + grid[r, r]
next
print s
print grid[grid[0, 1], 2 + 1]
"#);
}

#[test]
fn wrong_number_of_indices_is_an_error() {
    let mut keys = keys_for("var g = array(2, 3)\ng[1, 1, 1] = 5\n");
    keys.push(F4_COMPILE);
    let s = Session::stop(keys);
    assert!(!s.status().starts_with("ok"), "status: {}", s.status());
}

#[test]
fn ide_starts_and_quits() {
    let s = Session::run(vec![]);
    assert!(s.output().is_empty());
}

#[test]
fn compiles_print_and_for() {
    same_as_pc("var x = 5\nvar i = 0\nprint \"hello\"\nfor i = 1 to 3\nprint i * x\nnext\n");
}

#[test]
fn compile_error_is_shown() {
    let mut keys = keys_for("var x = 5\nprint (x\n");
    keys.push(F4_COMPILE);
    let s = Session::stop(keys);
    assert!(s.status().contains("expected )"), "status: {}", s.status());
}

#[test]
fn compiled_program_runs_alone() {
    let mut keys = keys_for("print 1 + 2\n");
    keys.push(F4_COMPILE);
    let s = Session::stop(keys);
    assert!(s.status().starts_with("ok"), "status: {}", s.status());
    let mut cpu = Cpu::new(&s.program());
    cpu.run(1_000_000);
    assert_eq!(String::from_utf8_lossy(&cpu.output), "3\r");
    // only the run-time routines the program calls are in it (the whole library is ~2800 bytes;
    // the BASIC line and the jump table alone are ~350, with every routine's entry)
    assert!(s.program().len() < 1000, "{} bytes", s.program().len());
}

#[test]
fn linked_routines_arithmetic_and_compare() {
    same_as_pc("var a = 17\nvar b = 5\nprint a * b\nprint a / b\nprint a mod b\nif a > b then\nprint 1\nend\nif a <= b then\nprint 2\nend\nprint a and 3\nprint a or 8\nprint a xor 1\n");
}

#[test]
fn linked_routines_arrays_and_memory() {
    same_as_pc("var t = array(5)\nvar i = 0\nfor i = 0 to 4\nt[i] = i * 3\nnext\nfor i = 0 to 4\nprint t[i]\nnext\npoke 49152, 7\nprint peek(49152)\n");
}

#[test]
#[ignore]
fn debug_link() {
    let mut keys = keys_for("print 1 + 2\n");
    keys.push(F4_COMPILE);
    let s = Session::stop(keys);
    // the compiler's memory is in the snapshot? print what is left in RAM
    println!("RL_USEDE {:02x?}", &s.cpu.mem[0xCB00..0xCB70]);
    println!("RL_USED  {:02x?}", &s.cpu.mem[0xBE00..0xBE10]);
    let reu = s.cpu.reu.as_ref().unwrap();
    println!("snapshot? bank3 CB00 {:02x?}", &reu.mem[3 * 0x10000 + 0xCB00..3 * 0x10000 + 0xCB10]);
}

#[test]
#[ignore]
fn debug_program() {
    let src = std::env::var("SRC").unwrap_or("var x = 5\\nvar i = 0\\nfor i = 1 to 3\\nprint i * x\\nnext\\n".into()).replace("\\n", "\n");
    let mut keys = keys_for(&src);
    keys.push(F4_COMPILE);
    let s = Session::stop(keys);
    println!("status {}", s.status());
    let p = s.program();
    let start = 0x0896usize; // the code follows the jump table
    for (k, c) in p[2 + start - 0x0801..].chunks(16).enumerate() {
        println!("{:04x}: {:02x?}", start + k * 16, c);
    }
    let mut cpu = Cpu::new(&p);
    cpu.run(2_000_000);
    println!("output {:?}", String::from_utf8_lossy(&cpu.output));
}

#[test]
#[ignore]
fn debug_status() {
    if let Ok(f) = std::env::var("SRCLIST") {
        for src in std::fs::read_to_string(f).unwrap().split("===\n") {
            println!("{}: {}", src.lines().last().unwrap_or(""), compile_status(src));
        }
        return;
    }
    for src in ["print 1\n", "print 1 + 2\n", "var x = 5\n", "var x = 5\nprint x\n"] {
        let mut keys = keys_for(src);
        keys.push(F4_COMPILE);
        let s = Session::stop(keys);
        let shadow: String = (0..3).map(|r| String::from_utf8_lossy(&s.cpu.mem[0xC400 + r * 80..0xC400 + r * 80 + 80]).trim_end().to_string() + "|").collect();
        println!("{:?} -> {} / {}", src, s.status(), shadow);
    }
}

#[test]
#[ignore]
fn debug_start() {
    let s = Session::stop(vec![]);
    let m = &s.cpu.mem;
    let reu = &s.cpu.reu.as_ref().unwrap().mem;
    println!("CLEN {:02x}{:02x} status {}", m[0xA7DD], m[0xA7DC], s.status());
    println!("bank5 {:02x?}", &reu[5 * 0x10000 + 0x0801..5 * 0x10000 + 0x0811]);
    println!("ram   {:02x?}", &m[0x0801..0x0811]);
    let comp = build("compiler.ub");
    let ide = build("ide.ub");
    let b5 = &reu[5 * 0x10000 + 0x0801..5 * 0x10000 + 0x0801 + 2000];
    println!("bank5==comp {} bank5==ide {}", b5 == &comp[2..2002], b5 == &ide[2..2002]);
    println!("comp {:02x?}\nide  {:02x?}\nb5   {:02x?}", &comp[0x20..0x30], &ide[0x20..0x30], &b5[0x1e..0x2e]);
}

/// Debugging aid: SRC=<source with \\n> cargo test --release --test native_ide debug_trace -- --ignored --nocapture
/// stops the compiler at its first `error` call and shows the line, the tokens and the stack.
#[test]
#[ignore]
fn debug_trace() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("native/compiler.ub");
    let r = compile_with_path(&std::fs::read_to_string(&path).unwrap(), &CompileOptions::default(), Some(&path));
    let var = |n: &str| {
        let v = r.map.variables.iter().find(|v| v.name == n).unwrap();
        v.ram_addr.unwrap_or(v.zp_addr as u16) as usize
    };
    let sub = |n: &str| r.map.subroutines.iter().find(|s| s.name == n).unwrap().addr;
    let src = std::env::var("SRC").unwrap_or("var x = 5\n".into()).replace("\\n", "\n");
    let mut cpu = machine();
    cpu.keys.extend(keys_for(&src));
    cpu.keys.push_back(F4_COMPILE);
    cpu.halt_when_idle = true;
    let mut on = false;
    let err_at = sub("error");
    while cpu.step() {
        if cpu.pc == 0x080D && cpu.steps > 1000 { on = true; }
        if on && cpu.pc == err_at {
            let m = &cpu.mem;
            let ntok = m[var("ntok")] as usize;
            println!("error {} line {} tp {} ct {}", cpu.mem[var("code")], m[var("cl")], m[var("tp")], m[var("ct")]);
            println!("LBUF {:?}", String::from_utf8_lossy(&m[0xA780..0xA7C0]).trim_end());
            for k in 0..ntok {
                let (p, l) = (m[0xBC00 + k] as usize, m[0xBC50 + k] as usize);
                print!("[{} {} {:?}] ", m[0x8210 + k], m[0x8260 + k] as u16 | (m[0x82B0 + k] as u16) << 8, String::from_utf8_lossy(&m[0xA780 + p..0xA780 + p + l]));
            }
            println!();
            let stack: Vec<u16> = m[0x101 + cpu.sp as usize..0x200].chunks(2).filter(|c| c.len() == 2).map(|c| (c[0] as u16 | (c[1] as u16) << 8) + 1).collect();
            let name = |a: u16| r.map.subroutines.iter().rev().find(|s| s.addr <= a).map(|s| s.name.clone()).unwrap_or_default();
            println!("calls {:?}", stack.iter().take(12).map(|&a| format!("{}:{:04x}", name(a), a)).collect::<Vec<_>>());
            break;
        }
        if cpu.steps > 300_000_000 { break; }
    }
}

/// The hires screen (bitmap $E000, colours $D000) as a 24-bit BMP, 2x scaled.
fn screenshot(cpu: &Cpu, path: &str) {
    const PAL: [[u8; 3]; 16] = [
        [0, 0, 0], [255, 255, 255], [136, 57, 50], [103, 182, 189], [139, 63, 150], [85, 160, 73],
        [64, 49, 141], [191, 206, 114], [139, 84, 41], [87, 66, 0], [184, 105, 98], [80, 80, 80],
        [120, 120, 120], [148, 224, 137], [120, 105, 196], [159, 159, 159],
    ];
    let (w, h) = (640usize, 400usize);
    let mut px = vec![0u8; w * h * 3];
    for y in 0..200 {
        for x in 0..320 {
            let cell = (y / 8) * 40 + x / 8;
            let byte = cpu.mem[0xE000 + (y / 8) * 320 + (x / 8) * 8 + y % 8];
            let col = cpu.mem[0xD000 + cell];
            let c = if byte & (0x80 >> (x % 8)) != 0 { col >> 4 } else { col & 15 };
            for dy in 0..2 {
                for dx in 0..2 {
                    let o = ((h - 1 - (y * 2 + dy)) * w + x * 2 + dx) * 3;
                    let p = PAL[c as usize];
                    px[o] = p[2];
                    px[o + 1] = p[1];
                    px[o + 2] = p[0];
                }
            }
        }
    }
    let mut f = vec![];
    let size = 54 + px.len() as u32;
    f.extend_from_slice(b"BM");
    f.extend_from_slice(&size.to_le_bytes());
    f.extend_from_slice(&[0; 4]);
    f.extend_from_slice(&54u32.to_le_bytes());
    f.extend_from_slice(&40u32.to_le_bytes());
    f.extend_from_slice(&(w as i32).to_le_bytes());
    f.extend_from_slice(&(h as i32).to_le_bytes());
    f.extend_from_slice(&1u16.to_le_bytes());
    f.extend_from_slice(&24u16.to_le_bytes());
    f.extend_from_slice(&[0; 24]);
    f.extend_from_slice(&px);
    std::fs::write(path, f).unwrap();
}

/// SHOT=<file.bmp> SRC=<text> cargo test --release --test native_ide debug_screenshot -- --ignored
#[test]
#[ignore]
fn debug_screenshot() {
    let src = std::env::var("SRC").unwrap_or_default().replace("\\n", "\n");
    let s = Session::stop(keys_for(&src));
    screenshot(&s.cpu, &std::env::var("SHOT").unwrap_or("screen.bmp".into()));
}

#[test]
#[ignore]
fn debug_jumps() {
    let src = std::env::var("SRC").unwrap_or_default().replace("\\n", "\n");
    let mut cpu = machine();
    cpu.keys.extend(keys_for(&src));
    cpu.halt_when_idle = true;
    let mut prev = cpu.pc;
    let mut last: std::collections::VecDeque<(u16, u16)> = Default::default();
    let mut steps = 0u64;
    loop {
        let op = cpu.mem[cpu.pc as usize];
        steps += 1;
        if op == 0 || steps > 30_000_000 { break; }
        if !cpu.step() { break; }
        if cpu.pc < prev || cpu.pc > prev.wrapping_add(3) {
            last.push_back((prev, cpu.pc));
            if last.len() > 30 { last.pop_front(); }
        }
        prev = cpu.pc;
    }
    println!("at {:04x}: {:04x?}", cpu.pc, last);
}

#[test]
#[ignore]
fn debug_rows() {
    let src = std::env::var("SRC").unwrap_or_default().replace("\\n", "\n");
    let s = Session::stop(keys_for(&src));
    for r in [0usize, 1, 2, 23, 24] {
        let row = &s.cpu.mem[0xC400 + r * 80..0xC400 + r * 80 + 80];
        println!("row {:2}: {:?}", r, String::from_utf8_lossy(row));
    }
}

// ---------------------------------------------------------------- editing (keys as on the C64)
const C_A: u8 = 176; // C= + letter
const C_F: u8 = 187;
const C_G: u8 = 165;
const C_V: u8 = 190;
const C_X: u8 = 189;
const C_Z: u8 = 173;
const UP: u8 = 145;
const DOWN: u8 = 17;
const F1: u8 = 133;
const F2: u8 = 137;
const F6: u8 = 139;
const STOP: u8 = 3;

impl Session {
    /// Text row r of the screen (shadow row, trailing spaces cut).
    fn row(&self, r: usize) -> String {
        let row = &self.cpu.mem[0xC400 + r * 80..0xC400 + r * 80 + 80];
        String::from_utf8_lossy(row).trim_end().to_string()
    }
    /// The whole status line.
    fn status_line(&self) -> String {
        let row = &self.cpu.mem[0xC400 + 24 * 80..0xC400 + 25 * 80];
        String::from_utf8_lossy(row).trim_end().to_string()
    }
}

fn with(text: &str, more: &[u8]) -> Session {
    let mut keys = keys_for(text);
    keys.extend_from_slice(more);
    Session::stop(keys)
}

#[test]
fn compound_assignments_keep_their_target() {
    same_as_pc("var a = 3\nvar b = 4\nvar x = 0\nx = a + b\nx += a * b\nprint x\n");
}

#[test]
fn cut_line_and_paste_it_below() {
    let s = with("aaa\nbbb\n", &[UP, UP, C_X, DOWN, C_V]);
    assert_eq!((s.row(0), s.row(1)), ("bbb".into(), "aaa".into()));
}

#[test]
fn undo_takes_typing_back() {
    let s = with("abc", &[C_Z]);
    assert_eq!(s.row(0), "");
}

#[test]
fn find_moves_to_the_match() {
    let mut keys = vec![UP, UP, UP, C_F];
    keys.extend(keys_for("foo\n"));
    let s = with("x1\nfoo\nx2\n", &keys);
    assert!(s.status_line().starts_with(" Ln 2 "), "{}", s.status_line());
}

#[test]
fn go_to_line() {
    let mut keys = vec![C_G];
    keys.extend(keys_for("2\n"));
    let s = with("a\nb\nc\n", &keys);
    assert!(s.status_line().starts_with(" Ln 2 "), "{}", s.status_line());
}

#[test]
fn help_and_back() {
    let s = with("", &[F2]);
    assert!(s.row(0).contains("help"), "{}", s.row(0));
    let s = with("abc", &[F2, STOP]);
    assert_eq!(s.row(0), "abc");
}

#[test]
fn menu_file_new_after_no() {
    // F1, RETURN = File / New; the text was changed: "Save the changes?" N
    let s = with("abc", &[F1, b'\r', b'N']);
    assert_eq!(s.row(0), "");
    assert!(s.row(23).contains("(new)"), "{}", s.row(23));
}

#[test]
fn select_all_and_cut() {
    let s = with("one\ntwo\n", &[C_A, C_X]);
    assert_eq!((s.row(0), s.row(1)), ("".into(), "".into()));
}

/// cargo test --release --test native_ide debug_examples -- --ignored --nocapture
/// Types every examples/*.ub into the IDE, compiles it with F4 and prints the status line.
#[test]
#[ignore]
fn debug_examples() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path())
        .filter(|p| p.extension().map_or(false, |x| x == "ub")).collect();
    files.sort();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap_or_default().replace("\r\n", "\n").replace('\t', "  ");
        // ASCII only (the C64 has no other characters), at most 79 per line
        let text: String = text.lines()
            .map(|l| l.chars().map(|c| if c.is_ascii() { c } else { '-' }).take(79).collect::<String>())
            .collect::<Vec<_>>().join("\n") + "\n";
        if text.lines().count() > 1000 {
            println!("{:28} too long", f.file_name().unwrap().to_string_lossy());
            continue;
        }
        let mut keys = keys_for(&text);
        keys.push(F4_COMPILE);
        let r = std::panic::catch_unwind(|| Session::stop(keys).status());
        println!("{:28} {}", f.file_name().unwrap().to_string_lossy(), r.unwrap_or_else(|_| "CRASH".into()));
    }
}

#[test]
fn opening_screen_until_a_key() {
    let mut cpu = machine();
    cpu.halt_when_idle = true;
    cpu.run(400_000_000);
    let s = Session { cpu };
    assert!(s.row(23).contains("File"));
    // the box is drawn from the help file: the rows under it are untouched in the shadow
    let title = &s.cpu.mem[0xC240 + 7 * 40..0xC240 + 8 * 40];
    assert!(String::from_utf8_lossy(title).contains("Ultimate Basic IDE"));
    let by = &s.cpu.mem[0xC240 + 9 * 40..0xC240 + 10 * 40];
    assert!(String::from_utf8_lossy(by).contains("By Retroboj 2026 (c)"));
    // the logo: 5 text rows of the box straight into the bitmap ($E000, rows 6-10, cells 10-29)
    let logo = &s.cpu.mem[0xE000 + 6 * 320 + 80..0xE000 + 6 * 320 + 240];
    assert!(logo.iter().filter(|&&b| b != 0).count() > 20);
    assert_eq!(s.cpu.mem[0xD000 + 6 * 40 + 10], 0xA6);
}

#[test]
#[ignore]
fn debug_help_load() {
    let mut cpu = machine();
    cpu.halt_when_idle = true;
    cpu.run(400_000_000);
    let reu = cpu.reu.as_ref().unwrap();
    println!("bank4 {:02x?}", &reu.mem[4 * 65536..4 * 65536 + 48]);
    println!("bank4@440 {:02x?}", &reu.mem[4 * 65536 + 440..4 * 65536 + 444]);
    println!("RES {:02x?} names {:?}", &cpu.mem[0x02C4..0x02C9], String::from_utf8_lossy(&cpu.mem[0x02A7..0x02B0]));
}

#[test]
fn typing_after_the_opening_screen() {
    // the first key takes the opening screen away and is typed too
    let mut cpu = machine();
    cpu.keys.extend(keys_for("10 print \"OK\"\nx = 1\n"));
    cpu.halt_when_idle = true;
    cpu.run(400_000_000);
    let s = Session { cpu };
    assert_eq!(s.row(0), "10 print \"OK\"");
    assert_eq!(s.row(1), "x = 1");
}

#[test]
fn open_shows_the_directory() {
    // C=O: the browser lists the disk; the IDE itself is there as "UB64C" etc.
    let s = Session::stop(vec![185]);
    // the box is an overlay: its text is in BOXBUF ($C240), 20 characters per row
    let all: String = (0..17).map(|r| String::from_utf8_lossy(&s.cpu.mem[0xC240 + r * 20..0xC240 + r * 20 + 20]).to_string())
        .collect::<Vec<_>>().join("\n");
    assert!(all.contains("Open: RETURN/STOP"), "{}", all);
    assert!(all.contains("(type a name)"), "{}", all);
    assert!(all.contains("ub64c"), "{}", all);
}

#[test]
fn open_a_file_from_the_browser() {
    // C=O, "u" jumps to the first file starting with u (UB64C), RETURN loads it as a SEQ file
    let s = Session::stop(vec![185, b'u', 13]);
    assert_eq!(&s.cpu.mem[0x02A7..0x02A7 + 9], b"UB64C,S,R");
}

#[test]
#[ignore]
fn debug_vice_like() {
    // like VICE: $D031 reads $FF (no Ultimate)
    let mut cpu = machine();
    cpu.mem[0xD031] = 0xFF;
    cpu.halt_when_idle = true;
    cpu.run(400_000_000);
    println!("pc {:04X} out {:?}", cpu.pc, String::from_utf8_lossy(&cpu.output));
    println!("row23 {:?}", String::from_utf8_lossy(&cpu.mem[0xC400 + 23 * 80..0xC400 + 24 * 80]));
}

#[test]
fn second_start_takes_the_compiler_from_the_reu() {
    // a reset keeps the REU: the IDE finds UB64C and UB64HELP of this build there and loads nothing
    let mut cpu = machine();
    cpu.keys.push_back(3);
    cpu.halt_when_idle = true;
    cpu.run(400_000_000);
    let reu = cpu.reu.take();
    let mut cpu = machine();
    cpu.reu = reu;
    cpu.disk.clear();
    cpu.keys.push_back(3);
    cpu.keys.extend(keys_for("print 6 * 7\n"));
    cpu.keys.push_back(F3_RUN);
    cpu.halt_when_idle = true;
    cpu.run(400_000_000);
    let s = Session { cpu };
    assert!(s.output().contains("42"), "{:?} / {}", s.output(), s.status_line());
}

#[test]
fn help_examples_compile() {
    // the language part of native/help.txt: every example compiles with UB64C and runs like ub's
    same_as_pc("var x = 2\nvar w: word = 1000\nlet y = 5\ndim n as integer = -7\nconst LIMIT = 40\n\
var t = array(10)\nt[3] = 5 : x = t[3] + 1\nx += 1\ninc x\nprint x; \" \"; w; \" \"; n; \" \"; LIMIT\n\
if x == 1 then\n  print \"ONE\"\nelseif x == 8 then\n  print \"EIGHT\"\nelse\n  print \"OTHER\"\nend\n\
select case y\n  case 1, 2 : print \"SMALL\"\n  case else : print \"BIG\"\nend select\n\
var i = 0\nfor i = 10 to 1 step -3\n  print i\nnext\n\
do\n  dec y\nloop until y == 0\n\
loop 3\n  inc y\nend\nprint y\n\
for i = 1 to 100\n  if i == 4 then exit for\nnext\nprint i\n\
print sq(12)\nprint chr$(65), spc(2), abs(n)\n\
function sq(v as word) as word\n  sq = v * v\nend function\n");
}

#[test]
#[ignore]
fn debug_snippets() {
    for src in [
        "var h = sprite_hit()\nprint h\n",
        "print sprite_hit()\n",
        "var h = 0\nh = sprhit()\nprint h\n",
    ] {
        let mut keys = keys_for(src);
        keys.push(F4_COMPILE);
        let r = std::panic::catch_unwind(|| Session::stop(keys).status());
        println!("{:?} => {}", src.lines().last().unwrap(), r.unwrap_or_else(|_| "HANG".into()));
    }
}

#[test]
#[ignore]
fn debug_fn_hang() {
    let src = "fn sq(v)\n  return v * v\nend\nprint sq(12)\n";
    let mut cpu = machine();
    cpu.keys.push_back(3);
    cpu.keys.extend(keys_for(src));
    cpu.keys.push_back(F4_COMPILE);
    cpu.halt_when_idle = true;
    let mut n = 0u64;
    while cpu.step() {
        n += 1;
        if n > 150_000_000 { break; }
    }
    let mut pcs = std::collections::BTreeMap::new();
    for _ in 0..20000 { *pcs.entry(cpu.pc).or_insert(0) += 1; cpu.step(); }
    let mut v: Vec<_> = pcs.into_iter().collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1));
    println!("hot {:04X?}", &v[..12.min(v.len())]);
    let m = &cpu.mem;
    println!("w {:04X} w2 {:04X} tp {} ct {} err {} bsp {} sp {:02X}", m[0x2E] as u16 | (m[0x2F] as u16) << 8, m[0x30] as u16 | (m[0x31] as u16) << 8, m[0x38], m[0x3A], m[0x32], m[0xC026], cpu.sp);
    println!("stack {:02X?}", &m[0x1E0..0x200]);
}

#[test]
#[ignore]
fn debug_same() {
    for src in [
        "var i = 6\nselect case 0\n  case i mod 3 : print 1\n  case else : print 2\nend select\n",
        "var i = 6\nvar j = 6\nselect case i\n  case j : print 1\n  case else : print 2\nend select\n",
        "var i = 0\nfor i = 1 to 3\n  select case i\n    case 2 : print 1\n    case else : print 2\n  end select\nnext\n",
        "var i = 0\nvar j = 2\nfor i = 1 to 3\n  select case i\n    case j : print 1\n    case else : print 2\n  end select\nnext\n",
    ] {
        let r = std::panic::catch_unwind(|| same_as_pc(src));
        println!("{:?} => {}", src.replace('\n', " | "), if r.is_ok() { "ok" } else { "FAIL" });
    }
}

/// The samples on the IDE disk (native/samples/*.ub): every one compiles with UB64C, and the ones
/// that need no keys print the same as the PC compiler's program.
#[test]
fn samples_on_the_disk_compile() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("native/samples");
    for name in ["hello", "primes", "fizzbuzz", "funcs", "bars", "worm", "floats"] {
        let src = std::fs::read_to_string(dir.join(format!("{name}.ub"))).unwrap().replace("\r\n", "\n");
        let mut keys = keys_for(&src);
        keys.push(F4_COMPILE);
        let st = Session::stop(keys).status();
        assert!(st.starts_with("ok"), "{name}: {st}");
        if ["primes", "fizzbuzz", "funcs", "floats"].contains(&name) {
            same_as_pc(&src);
        }
    }
}

#[test]
#[ignore]
fn debug_sample() {
    let name = std::env::var("SAMPLE").unwrap();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("native/samples");
    let src = std::fs::read_to_string(dir.join(format!("{name}.ub"))).unwrap().replace("\r\n", "\n");
    let lines: Vec<&str> = src.lines().collect();
    let tries: Vec<Vec<usize>> = vec![
        (1..=22).chain(30..=43).collect(),
        (1..=29).chain(36..=43).collect(),
        (1..=22).chain(36..=43).collect(),
        (1..=24).chain(36..=43).collect(),
        (1..=22).chain(25..=26).chain(36..=43).collect(),
    ];
    for t in tries {
        let mut p: String = t.iter().map(|&i| format!("{}\n", lines[i - 1])).collect();
        p.push_str("end\n");
        let mut keys = keys_for(&p);
        keys.push(F4_COMPILE);
        println!("{:?} => {}", (t[0], t.len()), Session::stop(keys).status());
    }
}

#[test]
#[ignore]
fn debug_worm_kind() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("native/samples");
    let src = std::fs::read_to_string(dir.join("worm.ub")).unwrap().replace("\r\n", "\n");
    let mut cpu = machine();
    cpu.keys.push_back(3);
    cpu.keys.extend(keys_for(&src));
    cpu.keys.push_back(F4_COMPILE);
    cpu.halt_when_idle = true;
    let mut n = 0u64;
    while cpu.step() {
        n += 1;
        if n > 300_000_000 { break; }
        let before = cpu.mem[0x8220];
        let pc0 = cpu.pc;
        if !cpu.step() { break; }
        if before == 5 && cpu.mem[0x8220] == 0 && cpu.mem[0x8260 + 16] == 0x3D && cpu.mem[0x8210..0x8213] == [4, 5, 2] {
            println!("write at {:04X} A {:02X} X {:02X} Y {:02X}", pc0, cpu.a, cpu.x, cpu.y);
            let sp = cpu.sp as usize;
            for i in 0..8 { print!("{:04X} ", (cpu.mem[0x101 + sp + 2 * i] as u16 | (cpu.mem[0x102 + sp + 2 * i] as u16) << 8) + 1); }
            println!();
        }
        if cpu.pc == 0x0EDF && cpu.mem[0x0EDF..0x0EE3] == [0xA5, 0x32, 0xF0, 0x03] && cpu.mem[0x0F21..0x0F23] == [0xA5, 0x12] {
            let m = &cpu.mem;
            let s = m[0x44] as usize;
            let sp = cpu.sp as usize;
            let ret = (m[0x101 + sp] as u16 | (m[0x102 + sp] as u16) << 8) + 1;
            println!("ret {:04X} tp {}", ret, m[0x38]);
            println!("LBUF {:?}", String::from_utf8_lossy(&m[0xA780..0xA7D2]));
            println!("TT {:02X?}", &m[0x8210..0x8224]);
            println!("TL {:02X?}", &m[0x8260..0x8274]);
            println!("s {} sp {:04X} fsym {} fvar {} k {}", s, m[0x42] as u16 | (m[0x43] as u16) << 8, m[0xC006], m[0xC008], m[0x48]);
            for i in 0..16 {
                let e = &m[0xB000 + i * 16..0xB010 + i * 16];
                println!("{i:3} {:?} {:02X?}", String::from_utf8_lossy(&e[..12]), &e[12..]);
            }
            break;
        }
    }
}

/// native/UB64.md: every ```ub block compiles with UB64C and runs like ub's program.
#[test]
fn ub64_manual_examples() {
    let md = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("native/UB64.md"))
        .unwrap()
        .replace("\r\n", "\n");
    let mut n = 0;
    for block in md.split("```ub\n").skip(1) {
        let src = &block[..block.find("```").unwrap()];
        same_as_pc(src);
        n += 1;
    }
    assert!(n >= 11, "{n} examples");
}

/// Paging the help shows the right lines of help.txt on every row.
#[test]
fn help_pages_show_help_txt() {
    let help: Vec<String> = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("native/help.txt"))
        .unwrap()
        .lines()
        .map(|l| l.trim_end().to_string())
        .collect();
    for pages in 0..6usize {
        let mut keys = vec![F2];
        keys.extend(std::iter::repeat(F6).take(pages));
        let s = with("", &keys);
        let rows = 23usize;
        let top = (pages * rows).min(help.len().saturating_sub(rows));
        for r in 0..rows {
            let want = help.get(top + r).cloned().unwrap_or_default();
            assert_eq!(s.row(r).trim_end(), want, "page {pages}, row {r}");
        }
    }
}

/// UB64C's program for `src` (compiled with F4 in the IDE).
fn native_program(src: &str) -> Vec<u8> {
    let mut keys = keys_for(src);
    keys.push(F4_COMPILE);
    let s = Session::stop(keys);
    assert!(s.status().starts_with("ok"), "status: {}", s.status());
    s.program()
}

/// Runs UB64C's and ub's program for `src`; returns their memories.
fn both_memories(src: &str) -> (Vec<u8>, Vec<u8>) {
    let mut n = Cpu::new(&native_program(src));
    n.run(200_000_000);
    let r = ultimate_basic::compiler::compile(src, &CompileOptions::default());
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let mut p = Cpu::new(&r.prg);
    p.run(200_000_000);
    (n.mem.to_vec(), p.mem.to_vec())
}

/// The bitmap UB64C draws ($E000) is the one ub draws ($2000).
fn same_bitmap_as_pc(src: &str) {
    let (n, p) = both_memories(src);
    let nb = &n[0xE000..0xE000 + 8000];
    let pb = &p[0x2000..0x2000 + 8000];
    let diff: Vec<usize> = (0..8000).filter(|&i| nb[i] != pb[i]).collect();
    assert!(diff.is_empty(), "{} bytes differ, first at +{:#x}: {:02x} vs {:02x}; set: {} vs {}", diff.len(), diff[0],
        nb[diff[0]], pb[diff[0]], nb.iter().map(|b| b.count_ones()).sum::<u32>(), pb.iter().map(|b| b.count_ones()).sum::<u32>());
    assert!(nb.iter().any(|&b| b != 0), "nothing drawn");
}

#[test]
fn ub64_graphics_like_pc() {
    same_bitmap_as_pc("graphics on\ngcls\nplot 0, 0\nplot 319, 199\nplot 160, 100\nplot erase 160, 100\nplot xor 5, 5\n");
    same_bitmap_as_pc("graphics on\ngcls\nrect 10, 10, 300, 190\nrect 20, 20, 20, 30\ncircle 160, 100, 50\ncircle 10, 10, 30\n");
    same_bitmap_as_pc("graphics on\ngcls\nline 0, 0, 319, 199\nline 319, 0, 0, 199\nline 5, 100, 300, 101\nline 100, 3, 101, 190\n");
    same_bitmap_as_pc("graphics on\ngcls\nvar x: word = 0\nfor x = 0 to 319 step 7\nline 160, 100, x, 0\nnext\nline xor 0, 50, 319, 50\nrect erase 150, 90, 170, 110\n");
}

#[test]
fn ub64_sprites_and_sound_like_pc() {
    let src = "sprite 0, 300, 50, $2000\nsprite 3, 24, 229\nsprite on 0\nsprite on 3\nsprite off 3\n\
               sprite color 0, 7\nsprite multicolor 0, on\nsprite expand x 0, on\nsprite expand y 3, on\n\
               sprite priority 0, on\nsprite expand y 3, off\nsprite_frame 1, $2040\nsprite_frame 2, $2000, 3\n\
               print box_hit(0, 0, 10, 10, 5, 5, 20, 20); box_hit(0, 0, 10, 10, 11, 0, 20, 20)\n\
               sound 0, $1CAD, 2\nsfx 1, $2000, 25\nsfx 2, 500, 3, 128\nsid volume 9\n";
    let (n, p) = both_memories(src);
    assert_eq!(&n[0xD000..0xD02F], &p[0xD000..0xD02F], "VIC");
    assert_eq!(&n[0x07F8..0x0800], &p[0x07F8..0x0800], "sprite pointers");
    for r in [0x00, 0x01, 0x04, 0x05, 0x06, 0x07, 0x08, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x12, 0x13, 0x14, 0x18] {
        assert_eq!(n[0xD400 + r], p[0xD400 + r], "SID register $D4{:02X}", r);
    }
    same_as_pc("var h = sprite_hit()\nprint box_hit(0, 0, 10, 10, 5, 5, 20, 20); box_hit(0, 0, 10, 10, 11, 0, 20, 20)\nh = sprbghit()\n");
}

#[test]
#[ignore]
fn debug_graphics() {
    for src in std::env::var("SRC").unwrap().split("|") {
        let src = src.replace("\\n", "\n");
        let prg = if std::env::var("PC").is_ok() {
            ultimate_basic::compiler::compile(&src, &CompileOptions::default()).prg
        } else {
            native_program(&src)
        };
        let mut n = Cpu::new(&prg);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| n.run(200_000_000)));
        println!("{:?} => {}", src, if r.is_ok() { "ok" } else { "CRASH" });
    }
}

#[test]
#[ignore]
fn debug_bitmap() {
    for src in std::env::var("SRC").unwrap().split("|") {
        let src = src.replace("\\n", "\n");
        let (n, p) = both_memories(&src);
        let nb = &n[0xE000..0xE000 + 8000];
        let pb = &p[0x2000..0x2000 + 8000];
        let px = |b: &[u8], x: usize, y: usize| b[(y / 8) * 320 + (x & !7) + (y & 7)] & (0x80 >> (x & 7)) != 0;
        let mut d = vec![];
        for y in 0..200 { for x in 0..320 { if px(nb, x, y) != px(pb, x, y) { d.push((x, y, px(nb, x, y))); } } }
        println!("{:?} => {} differ: {:?}", src, d.len(), &d[..d.len().min(16)]);
    }
}

#[test]
fn ub64_sprdef_like_pc() {
    let src = "sprdef 2\n%11110000, $0F, 255\n1, 2\nend\nsprdef 5\nend\nsprite 2, 100, 100\nprint 7\n";
    let (n, p) = both_memories(src);
    for (spr, want) in [(2usize, vec![0xF0u8, 0x0F, 0xFF, 1, 2]), (5, vec![])] {
        let na = n[0x07F8 + spr] as usize * 64;
        let pa = p[0x07F8 + spr] as usize * 64;
        assert_eq!(&n[na..na + 63], &p[pa..pa + 63], "sprite {spr}");
        let mut full = want.clone();
        full.resize(63, 0);
        assert_eq!(&n[na..na + 63], &full[..], "sprite {spr}");
    }
    same_as_pc(src);
}

/// A program that draws with `graphics on` / `gcls` and ends: the IDE comes back and works.
#[test]
fn ide_comes_back_after_graphics() {
    let mut keys = keys_for("graphics on\ngcls\nline 0, 0, 319, 199\nvar k = getch()\ngraphics off\nprint 42\n");
    keys.extend([F3_RUN, b' ', b' ', F3_RUN, b' ', b' ']);
    let s = Session::run(keys);
    assert_eq!(s.output(), "42\r42\r", "status: {}", s.status());
}

/// Run, back with a key, type a character, compile again (froze in VICE).
#[test]
fn compile_after_run_and_typing() {
    let mut keys = keys_for("var r = 0\nprint 5\nr = getch()\n");
    keys.extend([F3_RUN, b'x', b'x', b'x', F4_COMPILE]);
    let s = Session::run(keys);
    println!("status: {}", s.status());
}

/// SRCFILE=path: the output of `ub` and of UB64C for the program in the file (and the status).
#[test]
#[ignore]
fn debug_compare() {
    let src = std::fs::read_to_string(std::env::var("SRCFILE").unwrap()).unwrap().replace("\r\n", "\n");
    println!("PC:\n{}", pc_output(&src).replace('\r', "\n"));
    let s = type_and_run(&src);
    println!("UB64C ({}):\n{}", s.status(), s.output().replace('\r', "\n"));
}

#[test]
fn asm_blocks_same_as_pc() {
    same_as_pc(
        r#"const CELL = $033C
var i = 0
asm {
  LDA #0
  STA CELL        ; a constant of the program
  LDX #5
loop:
  INC CELL
  DEX
  BNE loop        // backward
  LDA #<table
  STA $FB
  LDA #>table
  STA $FC
  LDY #2
  LDA ($FB),Y
  STA CELL+1
  LDA table,X
  STA CELL+2
  JMP over
table:
  $11 $22 $33, %00000100
over:
  LDA #$41
  CMP #$41
  BEQ same
  LDA #0
same: STA CELL+3
  ASL
  STA CELL+4
}
for i = 0 to 4
  print peek(CELL + i); " ";
next
asm $A9, 7, $8D, $41, $03
print peek($0341)
asm {
  ldy #0
lp: lda text,y
  beq done
  jsr $ffd2
  iny
  bne lp
done: jmp end
text: $48 $49 0
end:
}
"#,
    );
}

/// the status after compiling `src` (F4)
fn compile_status(src: &str) -> String {
    let mut keys = keys_for(src);
    keys.push(F4_COMPILE);
    Session::stop(keys).status()
}

#[test]
fn asm_errors() {
    let s = compile_status("asm {\n  bne nowhere\n}\n");
    assert!(s.contains("nowhere"), "status: {s}");
    let s = compile_status("asm {\n  lda #1\n");
    assert!(s.contains("asm {"), "status: {s}");
    let s = compile_status("asm {\n  ldq #1\n}\n");
    assert!(s.contains("syntax"), "status: {s}");
    let mut far = String::from("asm {\nl: nop\n");
    for _ in 0..130 {
        far.push_str("nop\n");
    }
    far.push_str("bne l\n}\n");
    let s = compile_status(&far);
    assert!(s.contains("branch"), "status: {s}");
}

#[test]
#[ignore]
fn debug_src_status() {
    let path = std::path::PathBuf::from(std::env::var("SRCFILE").unwrap());
    let src = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
    // the .ub files next to it are on the disk (for include), with upper-case names
    let mut keys = keys_for(&src);
    keys.push(F4_COMPILE);
    let mut cpu = machine();
    for e in std::fs::read_dir(path.parent().unwrap()).unwrap().flatten() {
        let n = e.file_name().to_string_lossy().to_uppercase();
        if [".UB", ".BIN", ".UBMAP", ".SID"].iter().any(|x| n.ends_with(x)) {
            cpu.disk.insert(n.into_bytes(), std::fs::read(e.path()).unwrap());
        }
    }
    cpu.keys.push_back(3);
    cpu.keys.extend(keys);
    cpu.halt_when_idle = true;
    cpu.run(400_000_000);
    println!("STATUS: {}", Session { cpu }.status());
}

#[test]
fn disk_commands_same_as_pc() {
    same_as_pc(
        r#"var n = 2
poke $0340, 72
poke $0341, 73
poke $0342, 7
save "HI", $0340, 3
poke $0340, 0
load "HI", $0350
print peek($0350); " "; peek($0351); " "; peek($0352)
load "HI"
print peek($0340)
open n, 8, 2, "TEXT,S,W"
print# n, "AB", 5
close n
open 15, 8, 15
close 15
load "TEXT", $0360
print peek($0360); " "; peek($0361)
"#,
    );
}

/// A small PSID file: load $1000, init $1000 (STA $0340), play $1004 (INC $0341).
fn tiny_sid() -> Vec<u8> {
    let mut f = vec![0u8; 0x7C];
    f[..4].copy_from_slice(b"PSID");
    f[5] = 2;
    f[7] = 0x7C;
    f[8] = 0x10; // load (big-endian)
    f[10] = 0x10; // init
    f[12] = 0x10; // play
    f[13] = 0x04;
    f[15] = 3; // songs
    f.extend_from_slice(&[0x8D, 0x40, 0x03, 0x60, 0xEE, 0x41, 0x03, 0x60]);
    f
}

#[test]
fn load_sid_and_music() {
    let src = "load sid \"TUNE.SID\"\nmusic play 2\nprint peek($0340); \" \"; sid_init; \" \"; sid_play\nmusic pause\nmusic resume\nmusic stop\n";
    let mut cpu = machine();
    cpu.disk.insert(b"TUNE.SID".to_vec(), tiny_sid());
    cpu.keys.push_back(3);
    cpu.keys.extend(keys_for(src));
    cpu.keys.extend([F3_RUN, b' ', CTRL_X, b'N']);
    cpu.run(400_000_000);
    let s = Session { cpu };
    assert_eq!(s.output(), "2 4096 4100\r", "status: {}", s.status());
    // the music player's interrupt routine is set
    let p = s.program();
    assert!(p.len() > 0x1000 - 0x0801 + 8, "{} bytes: the sid data is in the program", p.len());
    assert_eq!(&p[2 + 0x1000 - 0x0801..][..4], &[0x8D, 0x40, 0x03, 0x60]);
}

#[test]
fn load_sid_errors() {
    let s = compile_status("load sid \"NONE.SID\"\n");
    assert!(s.contains("no sid"), "status: {s}");
}

#[test]
fn lowercase_swaps_literals_like_pc() {
    let src = "var s = \"\"\nprint \"Up A\"\nlowercase\nprint \"Hello World\"\ns = \"Ab\" + \"c\"\nprint s\nuppercase\nprint \"Hi\"\n";
    let pc: String = pc_output(src).chars().filter(|&c| c != '\u{e}' && c != '\u{fffd}').collect();
    let s = type_and_run(src);
    assert_eq!(s.output(), pc, "status: {}", s.status());
    assert!(s.cpu.output.contains(&14) && s.cpu.output.contains(&142));
    assert!(s.output().contains("hELLO wORLD"));
}

#[test]
fn ub64_paint_and_mplot_like_pc() {
    // a frame with a wall that has a gap, a circle inside: paint fills around them
    same_bitmap_as_pc("graphics on\ngcls\nrect 10, 10, 200, 150\nline 100, 10, 100, 120\ncircle 50, 80, 20\npaint 150, 50\n");
    same_bitmap_as_pc("graphics on\ngcls\ncircle 160, 100, 60\npaint 160, 100\npaint 0, 0\n");
    same_bitmap_as_pc("graphics on multi\ngcls\nmplot 0, 0, 1\nmplot 1, 0, 2\nmplot 2, 0, 3\nmplot 3, 0, 1\nmplot 159, 199, 3\nmplot 80, 100, 2\nmplot 80, 100, 0\nmplot 81, 100, 3\n");
}

#[test]
fn paint_fills_every_clear_pixel() {
    // inside and outside a circle: the whole bitmap ends up set (both compilers)
    let (n, p) = both_memories("graphics on\ngcls\ncircle 160, 100, 60\nrect 0, 0, 319, 199\nline 0, 100, 319, 100\npaint 160, 50\npaint 160, 150\npaint 5, 5\npaint 5, 150\npaint 315, 5\npaint 315, 150\n");
    assert!(n[0xE000..0xE000 + 8000].iter().all(|&b| b == 0xFF), "UB64C");
    assert!(p[0x2000..0x2000 + 8000].iter().all(|&b| b == 0xFF), "ub");
}

#[test]
fn sin_cos_fill_memcopy_like_pc() {
    // every angle of sin and cos, the table of ub
    same_as_pc("var a = 0\nvar s: word = 0\nfor a = 0 to 255\ns = s + sin(a) * 3 + cos(a)\nif a and 63 = 0 then print sin(a); \" \"; cos(a)\nnext\nprint s\n");
    same_as_pc("fill $C000, 300, 7\nfill $C200, 3, 9\nmemcopy $C000, $C100, 260\nprint peek($C000); peek($C12B); peek($C201); peek($C203); peek($C104)\n");
    same_as_pc("var a = 1 ; var b = 2\nif a = 1 then print \"x\" end\nif a = 2 then print \"y\" end\nprint a; b\n");
}

#[test]
fn cls_fast_and_scroll_like_pc() {
    let src = "print \"AB\"\ncls fast\nscroll x 5\nscroll y 2\nvar a = 9\nscroll x a\ncls\nprint peek($0400); peek($D800) and 15\n";
    same_as_pc(src);
    let (n, p) = both_memories(src);
    assert_eq!(n[0xD016] & 7, p[0xD016] & 7);
    assert_eq!(n[0xD011] & 7, p[0xD011] & 7);
}

/// graphics on double: the bitmap shown and the one drawn into hold what ub's do (UB64C keeps them at
/// $E000 / $A000 in VIC banks 3 / 2, ub at $2000 / $6000 in banks 0 / 1)
#[test]
fn double_buffer_like_pc() {
    let src = "graphics on double\ngcls\nline 0, 0, 319, 199\nflip\ngcls\ncircle 160, 100, 40\nflip\ngcls\nrect 10, 10, 50, 50\nflip\nplot 5, 5\n";
    let (n, p) = both_memories(src);
    let nshow = if n[0xDD00] & 3 == 0 { 0xE000 } else { 0xA000 };
    let nhide = if nshow == 0xE000 { 0xA000 } else { 0xE000 };
    let pshow = if p[0xDD00] & 3 == 3 { 0x2000 } else { 0x6000 };
    let phide = if pshow == 0x2000 { 0x6000 } else { 0x2000 };
    assert_eq!(&n[nshow..nshow + 8000], &p[pshow..pshow + 8000], "the bitmap shown");
    assert_eq!(&n[nhide..nhide + 8000], &p[phide..phide + 8000], "the one drawn into");
    assert!(n[nshow..nshow + 8000].iter().any(|&b| b != 0));
    // the VIC shows what it should: bank 3 + $48, or bank 2 + $38
    assert_eq!(n[0xD018], if nshow == 0xE000 { 0x48 } else { 0x38 });
}

#[test]
fn return_after_the_last_column() {
    // a line typed up to column 80: RETURN breaks it after the last character, not before it
    let line = format!("# {}", "x".repeat(78));
    assert_eq!(line.len(), 80);
    assert!(compile_status(&format!("{line}\nprint 1\n")).starts_with("ok"));
}

/// examples/cube_demo.ub (3 frames instead of waiting for a key) draws what ub's program draws
#[test]
fn cube_demo_like_pc() {
    let src = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/cube_demo.ub"))
        .unwrap()
        .replace("\r\n", "\n")
        .replace("  k = inkey()", "  k = k + 1")
        .replace("if k != 0 then goto done end", "if k == 3 then goto done end")
        .replace("graphics off\ncls\nbye\n", "");
    let (n, p) = both_memories(&src);
    let nshow = if n[0xDD00] & 3 == 0 { 0xE000 } else { 0xA000 };
    let nhide = if nshow == 0xE000 { 0xA000 } else { 0xE000 };
    let pshow = if p[0xDD00] & 3 == 3 { 0x2000 } else { 0x6000 };
    let phide = if pshow == 0x2000 { 0x6000 } else { 0x2000 };
    let bits = |m: &[u8], a: usize| m[a..a + 8000].iter().map(|b| b.count_ones()).sum::<u32>();
    let same = |a: usize, b: usize| (0..8000).filter(|&i| n[a + i] != p[b + i]).count();
    assert!(
        same(nshow, pshow) == 0 && same(nhide, phide) == 0,
        "shown: {} vs {} pixels, {} bytes differ; behind: {} vs {}, {} differ; $DD00 {:02x} / {:02x}",
        bits(&n, nshow), bits(&p, pshow), same(nshow, pshow), bits(&n, nhide), bits(&p, phide), same(nhide, phide),
        n[0xDD00], p[0xDD00]
    );
    assert!(bits(&n, nshow) > 0, "nothing drawn");
}

#[test]
fn abs_of_a_byte_like_pc() {
    // a byte is signed for abs (216 -> 40), as with ub; a word / INTEGER by its 16 bits
    same_as_pc("var c = 216\nvar w: word = abs(c)\nprint w; \" \"; abs(c); \" \"; abs(40); \" \"; abs(c + 1)\ndim n as integer = -300\nprint abs(n)\n");
}

/// ide.crt: its copier puts UB64C, UB64HELP and UB64RT into the REU where the IDE reads them, with the
/// build id the IDE checks (so it loads nothing from the disk), and the IDE at $0801
#[test]
fn cartridge_fills_the_reu() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("native");
    let crt = std::fs::read(dir.join("ide.crt")).expect("run python native/build.py");
    let mut banks = vec![];
    let mut o = 0x40;
    while o < crt.len() {
        assert_eq!(&crt[o..o + 4], b"CHIP");
        banks.push(crt[o + 16..o + 16 + 0x2000].to_vec());
        o += 16 + 0x2000;
    }
    let mut cpu = Cpu::new(&[0x01, 0x08, 0x20, 0x00, 0xC0, 0x60]); // JSR $C000 (the emulator counts calls)
    cpu.reu = Some(Reu::new(512 * 1024));
    cpu.mem[0xC000..0xC400].copy_from_slice(&banks[0][0x100..0x500]); // (cart.asm copies the copier there)
    cpu.cart = Some(banks);
    // until it leaves the copier (KERNAL calls are trapped; it leaves at JSR $E3BF, after the IDE's copy)
    cpu.step(); // the JSR
    while (0xC000..0xC400).contains(&cpu.pc) {
        assert!(cpu.steps < 20_000_000, "the copier did not finish");
        cpu.step();
    }
    let reu = &cpu.reu.as_ref().unwrap().mem;
    let file = |n: &str| std::fs::read(dir.join(n)).unwrap()[2..].to_vec();
    let at = |bank: usize, a: usize, len: usize| reu[bank * 0x10000 + a..bank * 0x10000 + a + len].to_vec();
    let (c, h, r) = (file("ub64c.prg"), file("ub64help.prg"), file("ub64rt.prg"));
    assert_eq!(at(5, 0x0801, c.len()), c, "UB64C");
    assert_eq!(at(5, 0x8301, h.len()), h, "UB64HELP");
    assert_eq!(at(7, 0x2001, r.len()), r, "UB64RT");
    let x = file("ub64x.prg");
    assert_eq!(at(7, 0x1001, x.len()), x, "UB64X");
    let id = at(5, 0xFFF8, 8);
    let defs = std::fs::read_to_string(dir.join("gen.ub")).unwrap();
    let num = |name: &str| {
        let l = defs.lines().find(|l| l.starts_with(&format!("const {name} = $"))).unwrap();
        u16::from_str_radix(&l[name.len() + 10..name.len() + 14], 16).unwrap()
    };
    assert_eq!(u16::from_le_bytes([id[0], id[1]]) as usize, c.len());
    assert_eq!(u16::from_le_bytes([id[4], id[5]]), num("BUILD_ID"), "the build id the IDE checks");
    assert_eq!(u16::from_le_bytes([id[6], id[7]]), num("BUILD_ID2"));
    let ide = std::fs::read(dir.join("ide.prg")).unwrap();
    assert_eq!(&cpu.mem[0x0801..0x0801 + ide.len() - 2], &ide[2..], "the IDE");
}

#[test]
fn screen_min_max_mouse_like_pc() {
    let src = "screen 3, 2, 42\nscreen 39, 24, 1, 7\nvar c = 5\nvar r = 10\nscreen c, r, 65, c\n\
               print peek($0453); peek($07E7); peek($DBE7) and 15\nprint peek($0595); peek($D995) and 15\n";
    same_as_pc(src);
    same_as_pc("var a = 7\nvar b = 200\nprint min(a, b); max(a, b); min(b, 3); max(3, a); min(a, a)\n");
    same_as_pc("var x = mouse_x()\nx = mouse_x()\nprint x; mouse_y(); mouse_btn(); mouse_x_hi()\n");
}

/// asm { with long labels (up to 15 characters) and more forward references than the old tables held
#[test]
fn asm_long_labels_and_many_fixups_like_pc() {
    same_as_pc("asm {\n LDX #0\n INX\n INX\n INX\n INX\n INX\n INX\n INX\n INX\n INX\n INX\n INX\n INX\n INX\n INX\n INX\n INX\n INX\n INX\n INX\n INX\n JMP the_long_label_1\nback_to_start:\n STX $C000\n JMP all_done_here\nthe_long_label_1:\n BNE fwd_target_0\n INX\n BNE fwd_target_1\n INX\n BNE fwd_target_2\n INX\n BNE fwd_target_0\n INX\n BNE fwd_target_1\n INX\n BNE fwd_target_2\n INX\n BNE fwd_target_0\n INX\n BNE fwd_target_1\n INX\n BNE fwd_target_2\n INX\n BNE fwd_target_0\n INX\n BNE fwd_target_1\n INX\n BNE fwd_target_2\n INX\n BNE fwd_target_0\n INX\n BNE fwd_target_1\n INX\n BNE fwd_target_2\n INX\n BNE fwd_target_0\n INX\nfwd_target_0:\nfwd_target_1:\nfwd_target_2:\n LDA #<fwd_target_2\n SEC\n SBC #<the_long_label_1\n STA $C001\n JMP back_to_start\nall_done_here:\n}\nprint peek($C000); \" \"; peek($C001)\n");
}

/// A parameter is a variable of its own even when a global has its name (before or after the
/// routine), and a string argument goes to a string parameter
#[test]
fn parameters_with_global_names_and_strings_like_pc() {
    same_as_pc("dim a as integer = 7\nsub show(a as integer)\nprint a * 2\nend sub\nshow 5\nprint a\n");
    same_as_pc("sub hi(nev as string, n)\nprint \"hi \"; nev; n\nend sub\ndim nev as string\nnev = \"bob\"\n\
                hi \"Ann\", 3\nhi nev + \"!\", 4\nprint nev\n");
    same_as_pc("sub two(a as string, b as string)\nprint b; \"/\"; a\nend sub\ntwo \"x\" + \"y\", \"z\"\ntwo(\"1\", \"2\")\n");
}

/// SELECT CASE on an INTEGER compares signed (CASE IS < 0, CASE -5 TO -1)
#[test]
fn signed_select_case_like_pc() {
    same_as_pc("dim i as integer\nfor i = -3 to 2\nselect case i\ncase is < -2\nprint \"a\"\n\
                case -2 to -1\nprint \"b\"\ncase 0\nprint \"z\"\ncase else\nprint i\nend select\nnext\n");
}

/// A UTF-8 file: its accented letters load without the accent (like ub prints them), others as '?'
#[test]
fn loading_folds_utf8_accents() {
    let mut cpu = machine();
    let text = "print \"\u{dc}dv\u{f6}z\u{f6}llek \u{150}\u{171}\u{df}\u{2026}\"\rx = 1\r";
    cpu.disk.insert(b"ACC.UB".to_vec(), text.as_bytes().to_vec());
    cpu.keys.push_back(3);
    cpu.keys.extend([185u8, b'a', 13]);
    cpu.halt_when_idle = true;
    cpu.run(400_000_000);
    let s = Session { cpu };
    assert_eq!(s.row(0), "print \"Udvozollek Ous?\"", "{}", s.status_line());
    assert_eq!(s.row(1), "x = 1");
}

/// reu stash / fetch / swap keep the IDE's REU banks: the program's banks are 8-15 on a REU of
/// 1 MB or more, bank 6 on a 512 KB one (a transfer there stops at the end of the bank)
#[test]
fn reu_commands_keep_the_ides_banks() {
    let src = "print reu_present()\npoke $6000, 42 : poke $6001, 7\nreu stash $6000, 0, $1000, 2\n\
               poke $6000, 0 : poke $6001, 0\nreu fetch $6000, 0, $1000, 2\n\
               print peek($6000); \" \"; peek($6001)\npoke $6000, 9\nreu swap $6000, 0, $1000, 1\n\
               print peek($6000)\nfill $6000, 4, 99\nreu stash $6000, 1, $FFFF, 4\n";
    for big in [false, true] {
        let mut cpu = machine();
        if big {
            cpu.reu = Some(Reu::new(1024 * 1024));
        }
        cpu.keys.push_back(3);
        cpu.keys.extend(keys_for(src));
        cpu.keys.extend([F3_RUN, b' ', CTRL_X, b'N']);
        cpu.run(400_000_000);
        let s = Session { cpu };
        assert_eq!(s.output(), "1\r42 7\r42\r", "status: {}", s.status());
        let reu = &s.cpu.reu.as_ref().unwrap().mem;
        let bank = if big { 8 } else { 6 } * 0x10000;
        assert_eq!(&reu[bank + 0x1000..bank + 0x1002], &[9, 7], "big {big}");
        if big {
            assert_eq!(&reu[9 * 0x10000 + 0xFFFF..9 * 0x10000 + 0x10002], &[99, 99, 99]);
        } else {
            // the 4 bytes at 6:$FFFF stop after one: bank 7 is the IDE's
            assert_eq!(reu[6 * 0x10000 + 0xFFFF], 99);
            assert_ne!(&reu[7 * 0x10000..7 * 0x10000 + 3], &[99, 99, 99]);
        }
    }
}

/// include "NAME": the lines of a file on the disk are compiled in its place (CR LF, accents and a
/// last line without a line break as when the IDE loads a file); a missing file or an include in an
/// include is an error on the include line
#[test]
fn include_compiles_a_file_from_the_disk() {
    let run = |src: &str, files: &[(&str, &str)]| {
        let mut cpu = machine();
        for (n, t) in files {
            cpu.disk.insert(n.as_bytes().to_vec(), t.as_bytes().to_vec());
        }
        cpu.keys.push_back(3);
        cpu.keys.extend(keys_for(src));
        cpu.keys.extend([F3_RUN, b' ', CTRL_X, b'N']);
        cpu.run(400_000_000);
        Session { cpu }
    };
    let defs = "const k = 7\r\nfunction sq(v)\r\n\tsq = v * v\r\nend function\r\nprint \"\u{e1}rv\u{ed}z\"";
    let s = run("include \"defs.ub\"\nprint k; \" \"; sq(5)\n", &[("DEFS.UB", defs)]);
    assert_eq!(s.output(), "arviz\r7 25\r", "status: {}", s.status());
    let compile = |src: &str, files: &[(&str, &str)]| {
        let mut cpu = machine();
        for (n, t) in files {
            cpu.disk.insert(n.as_bytes().to_vec(), t.as_bytes().to_vec());
        }
        cpu.keys.push_back(3);
        cpu.keys.extend(keys_for(src));
        cpu.keys.push_back(F4_COMPILE);
        cpu.halt_when_idle = true;
        cpu.run(400_000_000);
        Session { cpu }.status()
    };
    let st = compile("print 1\ninclude \"none.ub\"\n", &[]);
    assert_eq!(st, "cannot read the include file - line 2");
    let st = compile("print 1\ninclude \"a.ub\"\n", &[("A.UB", "print 2\ninclude \"a.ub\"\n")]);
    assert_eq!(st, "include inside an include - line 2");
    // an error in the file: on the include line
    let st = compile("include \"b.ub\"\nprint 1\n", &[("B.UB", "print 2\nprint nosuch\n")]);
    assert_eq!(st, "undefined name: nosuch - line 1");
}

/// A run-time routine past the 128th (min, max, ...) next to arrays of two dimensions: the compiler
/// marks the routines it uses from $CB00, which once ran into its table of those arrays
#[test]
fn late_runtime_routines_with_two_dimensional_arrays() {
    same_as_pc("var g = array(3, 4)\nvar h = array(2, 2)\ng[1, 2] = min(23, 40)\nh[1, 1] = max(3, 9)\n\
                print g[1, 2]; \" \"; h[1, 1]; \" \"; max(g[1, 2], h[1, 1])\n");
}

/// type ... endtype: arrays of a type, fields of byte / word / integer, constant and variable index,
/// a field in the value of another (QBasic field lines and END TYPE too)
#[test]
fn types_like_pc() {
    same_as_pc(
        "type TEntity\n  var x: int\n  var y: int\n  var hp: word\nendtype\nconst N = 4\n\
         var e: TEntity = array(N)\nvar i = 0\ne[0].x = 5\ne[1].hp = 300\nfor i = 0 to 3\n  e[i].y = i * 3\n\
         next\ni = 1\ne[i].hp = e[i].hp + 25\nprint e[0].x; \" \"; e[2].y; \" \"; e[1].hp; \" \"; e[3].y\n\
         type P\n  x as integer\n  b as byte\nend type\nvar p: P = array(2)\np[1].x = -5\np[1].b = 7\n\
         print p[1].x; \" \"; p[1].b; \" \";\nprint e[0].x + p[1].b; \" \"; p[1].x < 0\n",
    );
}

#[test]
fn type_errors() {
    assert_eq!(compile_status("type T\n  var a: int\nendtype\nvar tt: T = array(2)\ntt[0].b = 1\n"),
               "undefined name: b - line 5");
    assert_eq!(compile_status("type T\n  var a: int\n  var a: word\nendtype\n"), "name already used: a - line 3");
}

/// map load / draw / set / color, map_tile(), map_color(): a UBMP map (inline and at an address) and a
/// Level Editor project of two screens (one cell empty)
#[test]
fn maps_like_pc() {
    let run = |src: &str, files: &[(&str, Vec<u8>)]| {
        let mut cpu = machine();
        for (n, t) in files {
            cpu.disk.insert(n.as_bytes().to_vec(), t.clone());
        }
        cpu.keys.push_back(3);
        cpu.keys.extend(keys_for(src));
        cpu.keys.extend([F3_RUN, b' ', CTRL_X, b'N']);
        cpu.run(600_000_000);
        Session { cpu }
    };
    let (w, h) = (42usize, 26usize);
    let mut ubmp = b"UBMP".to_vec();
    ubmp.extend([1, 3, w as u8, 0, h as u8, 0, 6, 0x12, 13]);
    for y in 0..h {
        for x in 0..w {
            ubmp.push(((x * 3 + y * 7) & 255) as u8);
        }
    }
    for y in 0..h {
        for x in 0..w {
            ubmp.push(((x + 2 * y) & 15) as u8 | 0x30);
        }
    }
    let prog = |load: &str| {
        format!(
            "{load}\nvar a = 0\nvar b = 0\nvar c = 0\nvar d = 0\nmap draw 1, 1\na = peek($0400)\n\
             b = peek($0429)\nc = peek($D800) and 15\nd = peek($D016) and 16\nmap set 2, 0, 99\n\
             map color 2, 0, 5\nprint a; \" \"; b; \" \"; c; \" \"; d; \" \"; peek($D022) and 15\n\
             print map_tile(2, 0); \" \"; map_color(2, 0); \" \"; map_tile(41, 25); \" \";\n\
             print map_color(3, 1)\n"
        )
    };
    let want = "10 20 3 16 2\r99 5 42 5\r";
    for load in ["map load \"level.ubmap\"", "map load \"level.ubmap\", $9000"] {
        let s = run(&prog(load), &[("LEVEL.UBMAP", ubmp.clone())]);
        assert_eq!(s.output(), want, "{load} - status: {}", s.status());
    }
    // a Level Editor project: screens 0 and 1, the grid 2 x 1 with cells [1, -1]
    let mut lv = Vec::new();
    for sc in 0..2u8 {
        lv.extend((0..1000).map(|i| (i as u8).wrapping_add(sc * 100)));
        lv.extend((0..1000).map(|i| ((i as u8) & 7) + sc));
    }
    let man = "{\"kind\":\"lv-level\",\"w\":2,\"h\":1,\"baseLength\":4000,\"cells\":[1, -1],\
               \"multicolor\":false,\"bgColor\":11}";
    lv.extend(man.as_bytes());
    lv.extend((man.len() as u32).to_le_bytes());
    lv.extend(b"VA-BIN1!");
    let s = run(
        "map load \"lv.bin\"\nprint map_tile(0, 0); \" \"; map_tile(5, 1); \" \"; map_color(5, 1); \" \";\n\
         print map_tile(40, 0); \" \"; map_color(79, 24); \" \"; peek($D021) and 15\n",
        &[("LV.BIN", lv)],
    );
    assert_eq!(s.output(), "100 145 6 32 14 11\r", "status: {}", s.status());
    // errors
    let compile = |src: &str, files: &[(&str, Vec<u8>)]| {
        let mut cpu = machine();
        for (n, t) in files {
            cpu.disk.insert(n.as_bytes().to_vec(), t.clone());
        }
        cpu.keys.push_back(3);
        cpu.keys.extend(keys_for(src));
        cpu.keys.push_back(F4_COMPILE);
        cpu.halt_when_idle = true;
        cpu.run(400_000_000);
        Session { cpu }.status()
    };
    assert_eq!(compile("print 1\nmap load \"none\"\n", &[]), "cannot read the file - line 2");
    assert_eq!(compile("map load \"x\"\n", &[("X", b"hello".to_vec())]), "not a map file - line 1");
    assert_eq!(compile("map draw 1, 2\nmap view 1, 2\n", &[]), "map view needs a map of at least 40 x 25 - line 2");
}

/// incbin "NAME" [, address [, skip [, length]]]: the file's bytes in the program, at the address (the
/// program goes on to their end) or in the code where the line is, as ub puts them
#[test]
fn incbin_like_pc() {
    let data: Vec<u8> = (0..40u8).map(|i| i * 3 + 1).collect();
    let mut cpu = machine();
    cpu.disk.insert(b"DATA.BIN".to_vec(), data.clone());
    cpu.keys.push_back(3);
    cpu.keys.extend(keys_for(
        "incbin \"data.bin\", $9000, 2, 5\nprint peek($9000); \" \"; peek($9004); \" \"; peek16($9001)\n",
    ));
    cpu.keys.extend([F3_RUN, b' ', CTRL_X, b'N']);
    cpu.run(400_000_000);
    let s = Session { cpu };
    assert_eq!(s.output(), "7 19 3338\r", "status: {}", s.status());
    // in the code: after end, the bytes as they are
    let mut cpu = machine();
    cpu.disk.insert(b"DATA.BIN".to_vec(), data.clone());
    cpu.keys.push_back(3);
    cpu.keys.extend(keys_for("print 1\nend\nincbin \"data.bin\"\n"));
    cpu.keys.push_back(F4_COMPILE);
    cpu.halt_when_idle = true;
    cpu.run(400_000_000);
    let s = Session { cpu };
    assert!(s.status().starts_with("ok"), "status: {}", s.status());
    assert!(s.program().windows(data.len()).any(|w| w == &data[..]), "the bytes are not in the program");
    assert_eq!(compile_status_with("incbin \"data.bin\", $9000, 41\n", "DATA.BIN", &data),
               "skip is past the end of the file - line 1");
    assert_eq!(compile_status_with("incbin \"nope.bin\"\n", "DATA.BIN", &data), "cannot read the file - line 1");
}

fn compile_status_with(src: &str, name: &str, file: &[u8]) -> String {
    let mut cpu = machine();
    cpu.disk.insert(name.as_bytes().to_vec(), file.to_vec());
    cpu.keys.push_back(3);
    cpu.keys.extend(keys_for(src));
    cpu.keys.push_back(F4_COMPILE);
    cpu.halt_when_idle = true;
    cpu.run(400_000_000);
    Session { cpu }.status()
}

/// examples/map_multicolor_demo.ub (incbin of a charset at an address, a VisualAssembler map binary):
/// after a while the screen, the colours, the charset and the VIC registers are the same as with ub
#[test]
fn map_multicolor_demo_like_pc() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    let path = dir.join("map_multicolor_demo.ub");
    let src = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
    let r = ultimate_basic::compiler::compile_with_path(&src, &CompileOptions::default(), Some(&path));
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let mut cpu = machine();
    for n in ["charset1.bin", "map-multicolor.bin"] {
        cpu.disk.insert(n.to_uppercase().into_bytes(), std::fs::read(dir.join(n)).unwrap());
    }
    cpu.keys.push_back(3);
    cpu.keys.extend(keys_for(&src));
    cpu.keys.push_back(F4_COMPILE);
    cpu.halt_when_idle = true;
    cpu.run(600_000_000);
    let s = Session { cpu };
    assert!(s.status().starts_with("ok"), "status: {}", s.status());
    let run = |prg: &[u8]| {
        let mut c = Cpu::new(prg);
        for _ in 0..2_000_000 {
            c.step(); // (the demo ends in an endless loop)
        }
        c
    };
    let (a, b) = (run(&r.prg), run(&s.program()));
    let map = std::fs::read(dir.join("map-multicolor.bin")).unwrap();
    assert_eq!(a.mem[0x0400..0x07E8], map[..1000], "ub drew the map");
    for (lo, hi, what) in [(0x0400, 0x07E8, "screen"), (0xD800, 0xDBE8, "colours"), (0x2000, 0x2800, "charset"),
                           (0xD016, 0xD017, "$D016"), (0xD018, 0xD019, "$D018"), (0xD020, 0xD024, "$D020-$D023")] {
        assert_eq!(a.mem[lo..hi], b.mem[lo..hi], "{what}");
    }
}

/// dim n(…) as string: elements start as "", take literals, sums, numbers and other elements; read
/// in a sum, printed, compared, len(); two dimensions
#[test]
fn string_arrays_like_pc() {
    same_as_pc(
        "dim n(4) as string\ndim s as string\nvar i = 0\nn(0) = \"ZSOLT\"\nn[1] = n(0) + \"!\"\n\
         for i = 2 to 4\n  n(i) = \"X\" + i\nnext\ns = n(3)\nprint n(0); \" \"; n(1); \" \"; s; \" \";\n\
         print len(n(4)); \" \"; n(4); \"/\"; n(5 - 5); \"/\"\nif n(2) = \"X2\" then print \"eq\"\n\
         dim g(1, 2) as string\ng(1, 2) = \"G\" + n(0)\nprint g(1, 2); len(g(0, 1))\n",
    );
}


/// a string array element as a string parameter and with input
#[test]
fn string_array_elements_as_parameters_and_input() {
    same_as_pc("sub hi(x as string)\n  print \"HI \"; x\nend sub\ndim n(2) as string\nn(1) = \"BOB\"\nhi n(1)\n\
                hi(n(1) + \"!\")\n");
    same_as_pc_input("dim n(2) as string\nvar i = 0\nfor i = 0 to 1\n  input n(i)\nnext\nprint n(1); n(0)\n",
                     "AB\rCD\r");
}

/// map view: after the same calls (scrolling right and down, then back, past cells and screens) both
/// screens, the colour RAM and the scroll registers are the ones ub's helper leaves
#[test]
fn map_view_like_pc() {
    let (w, h) = (90usize, 60usize);
    let mut ubmp = b"UBMP".to_vec();
    ubmp.extend([1, 1, w as u8, 0, h as u8, 0, 0, 0, 0]);
    for y in 0..h {
        for x in 0..w {
            ubmp.push(((x * 5 + y * 3) & 255) as u8);
        }
    }
    for y in 0..h {
        for x in 0..w {
            ubmp.push(((x + y) & 15) as u8);
        }
    }
    let dir = std::env::temp_dir().join("ub64_map_view_test");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("v.ubmap"), &ubmp).unwrap();
    let src = "map load \"v.ubmap\", $4000\nvar i: word = 0\nfor i = 0 to 60\n  map view i * 3, i * 2\nnext\n\
               for i = 0 to 20\n  map view 180 - i * 7, 120 - i * 5\nnext\nmap view 400, 400\nmap view 400, 400\n\
               map view 400, 400\n";
    let path = dir.join("v.ub");
    let r = ultimate_basic::compiler::compile_with_path(src, &CompileOptions::default(), Some(&path));
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let mut cpu = machine();
    cpu.disk.insert(b"V.UBMAP".to_vec(), ubmp.clone());
    cpu.keys.push_back(3);
    cpu.keys.extend(keys_for(src));
    cpu.keys.push_back(F4_COMPILE);
    cpu.halt_when_idle = true;
    cpu.run(600_000_000);
    let s = Session { cpu };
    assert!(s.status().starts_with("ok"), "status: {}", s.status());
    let run = |prg: &[u8]| {
        let mut c = Cpu::new(prg);
        c.run(400_000_000);
        c
    };
    let (a, b) = (run(&r.prg), run(&s.program()));
    assert_ne!(a.mem[0x0400..0x07E8], a.mem[0x3C00..0x3FE8], "the two screens");
    for (lo, hi, what) in [(0x0400, 0x07E8, "screen $0400"), (0x3C00, 0x3FE8, "screen $3C00"),
                           (0xD800, 0xDBE8, "colours"), (0xD016, 0xD017, "$D016"), (0xD018, 0xD019, "$D018")] {
        assert_eq!(a.mem[lo..hi], b.mem[lo..hi], "{what}");
    }
    assert_eq!(a.mem[0xD011] & 0x7F, b.mem[0xD011] & 0x7F, "$D011");
}

/// arrays that do not fit $C200-$CAFF go below $C000 (here into $A000-$BFFF too: BASIC ROM off while
/// the program runs, back on at its end)
#[test]
fn big_arrays_below_c000_same_as_pc() {
    same_as_pc(r#"dim a(3999) as integer
dim b(2999) as byte
dim c(9) as word
var i: word = 0
for i = 0 to 3999
  a(i) = i * 3 - 5000
next
for i = 0 to 2999
  b(i) = i and 255
next
c(9) = 777
print a(0); " "; a(1234); " "; a(3999)
print b(2999); " "; b(1000); " "; c(9)
var s: word = 0
for i = 0 to 2999
  s = s + b(i)
next
print s
"#);
}

#[test]
#[ignore]
fn debug_big_arrays() {
    let src = std::fs::read_to_string(std::env::var("SRCFILE").unwrap()).unwrap();
    let mut keys = keys_for(&src);
    keys.push(F4_COMPILE);
    let s = Session::stop(keys);
    let p = s.program();
    eprintln!("status {} len {}", s.status(), p.len());
    let mut cpu = Cpu::new(&p);
    cpu.run(50_000_000);
    eprintln!("out {:?} pc {:04X} $01={:02X} rt_alow area {:02X?}", String::from_utf8_lossy(&cpu.output), cpu.pc, cpu.mem[1], &p[0x1F0..0x200]);
    let mut keys = keys_for(&src);
    keys.push(F3_RUN);
    let mut c = machine();
    c.keys.push_back(3);
    c.keys.extend(keys);
    for _ in 0..300_000_000u64 {
        if !c.step() || c.pc == 0xCCB1 { break; }
    }
    let same = c.mem[0x0801..0x0801 + p.len()] == p[..];
    eprintln!("same program {} mem $9F00 {:02X?} $C000 {:02X?}", same, &c.mem[0x9F00..0x9F10], &c.mem[0xC000..0xC008]);
    eprintln!("ide out {:?} pc {:04X} $01={:02X} steps {}", String::from_utf8_lossy(&c.output), c.pc, c.mem[1], c.steps);
}

/// arrays below $C000: too many for the whole memory, and the code running into them
#[test]
fn array_memory_errors() {
    assert_eq!(compile_status("dim a(25000) as integer\n"), "out of array memory - line 1");
    assert_eq!(compile_status("dim a(23000) as integer\nprint a(1)\n").split(" - ").next().unwrap(), "ok");
    let mut src = String::from("dim a(23400) as integer\n");
    for _ in 0..60 {
        src += "print a(1) + a(2) + a(3)\n";
    }
    assert!(compile_status(&src).starts_with("program too large"));
    let s = compile_status("dim a(3000) as byte\ngraphics on double\nflip\n");
    assert!(s.starts_with("flip: the arrays reach $A000"), "{s}");
    assert!(compile_status("dim a(1000) as byte\ngraphics on double\nflip\n").starts_with("ok"));
}

/// a program that reaches $A000 runs with the BASIC ROM off (its data under the ROM reads as RAM),
/// and leaves it on
#[test]
fn program_past_a000_runs_with_basic_rom_off() {
    let data: Vec<u8> = (0..40u8).map(|i| i * 3 + 1).collect();
    let mut cpu = machine();
    cpu.disk.insert(b"DATA.BIN".to_vec(), data);
    cpu.keys.push_back(3);
    cpu.keys.extend(keys_for("incbin \"data.bin\", $A100\nprint peek($A100); \" \"; peek($A127)\n"));
    cpu.keys.extend([F3_RUN, b' ', CTRL_X, b'N']);
    cpu.run(400_000_000);
    let s = Session { cpu };
    assert_eq!(s.output(), "1 118\r", "status: {}", s.status());
}

#[test]
fn floats_print_and_operators_like_pc() {
    same_as_pc("dim a as double, b as single\na = 2.5\nb = 4\nprint a; b\nprint a + b * 2\nprint a - b\nprint b / a\nprint a * a - 1\nprint -a\nprint (a + b) * (a - b)\nprint 1 / 3 * a\nprint a mod 2\n");
    same_as_pc("dim a as double\na = 2\nprint a ^ 10\nprint a ^ 0.5\nprint a ^ -1\nprint -a ^ 2\nprint 2 ^ 3 + a\nprint 1000000 * a\nprint a / 3000\nprint a * 1.5e3\nprint 100000 + a\n");
    same_as_pc("dim a as double\na = 1.25\na += 2\nprint a\na -= 0.5\nprint a\na *= 3\nprint a\na /= 4\nprint a\n");
}

#[test]
fn float_functions_like_pc() {
    same_as_pc("dim x as double\nx = 2.25\nprint sqr(x)\nprint sin(x)\nprint cos(x)\nprint tan(x)\nprint atn(x)\nprint exp(x)\nprint log(x)\n");
    same_as_pc("dim x as double\nx = -2.75\nprint abs(x)\nprint int(x)\nprint fix(x)\nprint sgn(x)\nprint sqr(abs(x) + 1)\nprint 4 * atn(1)\n");
}

#[test]
fn float_conditions_and_loops_like_pc() {
    same_as_pc("dim x as double\nx = 0.5\nif x < 1 then print 1\nif x > 1 then print 2 else print 3\nif x = 0.5 and x <> 2 then print 4\nwhile x < 3\nx = x + 0.75\nprint x\nwend\ndo\nx = x - 1\nloop until x <= 0\nprint x\n");
    same_as_pc("dim x as double\nfor x = 0 to 1 step 0.25\nprint x\nnext\nfor x = 3 to 1 step -0.5\nif x = 2 then continue end\nprint x\nnext x\nfor x = 5 to 1\nprint x\nnext\n");
}

#[test]
fn floats_with_integers_like_pc() {
    same_as_pc("dim x as double, i as integer, w as word\ndim b as byte\ni = -7\nw = 50000\nb = 200\nx = i\nprint x\nx = w\nprint x\nx = b * 1.5\nprint x\nx = i / 2\nprint x\ni = x * 2.4\nprint i\nw = x + 40000.4\nprint w\npoke 49152 + 3000, x + 10\nprint peek(52152)\n");
}

#[test]
fn float_arrays_like_pc() {
    same_as_pc("dim r(9) as double, m(2, 3) as single\ndim i as byte, j as byte\nfor i = 0 to 9\nr(i) = i / 4 + r(0)\nnext\nr(3) = r(3) + 0.5\nprint r(3); r(9)\nprint r(i - 2) * 2\nfor i = 0 to 2\nfor j = 0 to 3\nm(i, j) = i + j / 10\nnext\nnext\nprint m(2, 3)\nprint m(1, 2) + m(0, 1)\nprint r(r(4) + 1)\n");
}

#[test]
fn float_text_like_pc() {
    same_as_pc("dim x as double, s as string\nx = 3.75\ns = \"x=\" + x + \"!\"\nprint s\nprint str$(x * 2)\nprint len(s) + x\nx = val(\"-12.5\") * 2\nprint x\nif s = \"a\" or x < 0 then print \"ok\"\nprint \"v \"; x; \" w\"\n");
}

#[test]
fn float_input_const_and_inference_like_pc() {
    same_as_pc("var x = 1000.5\nprint x\ndim y as double = 0.1\nprint y + y\ndim z as single\nz = 1e-3\nprint z\nprint z * 1e10\nif (x > 1000 or y > 5) and not z > 1 then print \"y\"\n");
}

#[test]
fn float_functions_and_parameters_like_pc() {
    same_as_pc("dim a as double\na = half(5) + hyp(3, 4) * 2\nprint a\nshow 2.5, 7, \"n\"\nshow a, 9, \"m\"\nprint cnt(2.6, 3)\nprint half(half(half(20)))\nend\nfunction half(x as double) as double\nhalf = x / 2\nend function\nfunction hyp(a as double, b as double) as double\nhyp = sqr(a ^ 2 + b ^ 2)\nend function\nsub show(v as single, k as byte, t as string)\nprint t; v; \" \"; k\nend sub\nfunction cnt(x as double, n as word) as word\ncnt = x * n\nend function\n");
    same_as_pc("fn area(r as double) as double\nif r < 0 then return 0 end\nreturn r * r * 3.5\nend\nprint area(2)\nprint area(-1)\nvar q = area(1.5)\nprint q\n");
    same_as_pc("dim x as double\nx = 2.6\nprint cint(x)\nprint cint(-x)\n");
}

/// The whole examples/float_demo.ub.
#[test]
fn float_demo_like_pc() {
    let src = std::fs::read_to_string("examples/float_demo.ub").unwrap().replace("\r\n", "\n");
    same_as_pc(&src);
}

#[test]
fn loop_variable_after_for_like_pc() {
    same_as_pc("dim i as byte, k as integer\nfor i = 0 to 9\nnext\nprint i\nfor i = 10 to 1 step -3\nnext\nprint i\nfor k = -5 to 300 step 7\nnext\nprint k\nfor k = 1 to 5\nif k = 3 then exit for\nnext\nprint k\nfor k = 5 to 1 step -1\nnext\nprint k\n");
}

#[test]
fn print_using_like_pc() {
    same_as_pc("dim x as double, i as integer\nx = 1234.567\ni = -42\nprint using \"###.##\"; 3.14159\nprint using \"a=#####,.# b=+###!\"; x; 7\nprint using \"####-\"; i\nprint using \"##.#  \"; 1.25; 2.5; 3.75\nprint using \"###_#\"; i;\nprint \".\"\n");
    same_as_pc("dim s as string\ns = \"hello\"\nprint using \"&: ###\"; s; 5\nprint using \"! .\"; s\nprint using \"#\"; 99\n");
    same_as_pc("print using \"[\\  \\] #\"; \"ab\"; 1; \"abcdef\"; 2\n");
}

#[test]
fn float_input_like_pc() {
    same_as_pc_input("dim x as double\ninput \"x? \"; x\nprint x * 2\n", "-12.75\r");
}

#[test]
fn float_with_arrays_fields_and_functions_like_pc() {
    same_as_pc("type tp\nvar x: int\nvar w: word\nendtype\nvar p: tp = array(3)\nvar t = array(4)\nvar q = array_word(4)\nvar i = 2\ndim a as double\np[1].x = 7\np[i].w = 1000\nt[3] = 9\nq[2] = 40000\na = p[1].x * 0.5\nprint a\na = p[i].w / 16 + 0.0\nprint a\na = t[i + 1] / 2\nprint a\na = q[i] * 3.5\nprint a\na = peek(49152) * 0 + len(\"abc\") / 2\nprint a\nt[a * 2] = 5.4\nprint t[3]\n");
}

#[test]
fn float_errors() {
    for (src, want) in [
        ("dim x as double\nx = (1.5 + 2\n", "expected ) - line 2"),
        ("dim x as double\nx = 1.5 +\n", "expected an expression - line 2"),
        ("dim x as double\nx = y * 2\n", "undefined name: y - line 2"),
        ("dim x as double\ninc x\n", "wrong kind of name: x - line 2"),
        ("dim x as double\nx = \"a\"\n", "strings are not supported here"),
        ("print sqr 4\n", "syntax error - line 1"),
    ] {
        let mut keys = keys_for(src);
        keys.push(F4_COMPILE);
        let s = Session::stop(keys);
        println!("{src:?}: {}", s.status());
        assert!(s.status().starts_with(want), "{src}: {}", s.status());
    }
}

/// The example of UB64.md, "Floating point".
#[test]
fn float_manual_example() {
    let md = std::fs::read_to_string("native/UB64.md").unwrap().replace("\r\n", "\n");
    let part = &md[md.find("\n## Floating point\n").unwrap()..];
    let start = part.find("```basic\n").unwrap() + 9;
    let src = &part[start..start + part[start..].find("```").unwrap()];
    same_as_pc(src);
    // forms only UB64C has
    let s = type_and_run("dim r(3) as double\nr(2) = 1.5\nr(2) += 2\nr[2] *= 3\nprint r(2)\n");
    assert_eq!(s.output(), "10.5\r", "status: {}", s.status());
}

/// Compile `src` in the IDE and run the program alone with an interrupt after every `every` steps while a
/// handler is set; returns the CPU.
fn run_with_irqs(src: &str, every: u64) -> Cpu {
    let mut keys = keys_for(src);
    keys.push(F4_COMPILE);
    let s = Session::stop(keys);
    assert!(s.status().starts_with("ok"), "status: {}", s.status());
    let mut cpu = Cpu::new(&s.program());
    cpu.mem[0x0314] = 0x31;
    cpu.mem[0x0315] = 0xEA;
    for n in 1..40_000_000u64 {
        if !cpu.step() {
            return cpu;
        }
        if n % every == 0 && !cpu.i && cpu.mem[0x0315] != 0xEA {
            cpu.irq();
        }
    }
    panic!("the program does not end (at ${:04X})", cpu.pc);
}

#[test]
fn irq_handler_keeps_the_program() {
    // the handler computes with everything the main loop uses, at many places of it
    let src = "var c: word = 0\nvar b = 0\nvar s: word = 0\nvar i: word = 0\nvar t: string = \"\"\nirq tick, 100\nfor i = 1 to 300\ns = s + i * 3 mod 7\nt = \"n\" + i\nnext\nwhile c < 5 : wend\nprint s; \" \"; t; \" \"; b\nend\nsub tick()\nc = c + 1\nb = c * 5 / c\nsprite 1, c, 50\nif b > 9 then irq_exit\nb = b + 2\nend\n";
    let expect: u32 = (1..=300u32).map(|i| i * 3 % 7).sum();
    for every in [211, 499, 997] {
        let cpu = run_with_irqs(src, every);
        assert_eq!(String::from_utf8_lossy(&cpu.output), format!("{expect} n300 7\r"), "every {every}");
        // the end gives the interrupt back
        assert_eq!((cpu.mem[0x0314], cpu.mem[0x0315], cpu.mem[0xD01A]), (0x31, 0xEA, 0));
    }
}

#[test]
fn cia_timer_handler_runs() {
    let cpu = run_with_irqs("var c = 0\ncia_timer 19656, tick\nwhile c < 9 : wend\nprint c\nend\nsub tick()\ninc c\nirq_exit\nend\n", 400);
    assert_eq!(String::from_utf8_lossy(&cpu.output), "9\r");
    assert_eq!((cpu.mem[0xDC04], cpu.mem[0xDC05]), (0xC8, 0x4C));
}

#[test]
fn charset_like_pc() {
    let src = "charset $3000\nchardef 1\n$FF, $81, %10111101\n1, 2, 3, 4, 255\nend\nchardef 200\n7\nend\ncharset on\nprint peek($3008); \" \"; peek($3009); \" \"; peek($300A); \" \"; peek($300F)\nprint peek($3640); \" \"; peek($3641); \" \"; peek($D018) and 14\ncharset off\nprint peek($D018) and 14\n";
    same_as_pc(src);
    assert!(compile_status("charset $2801\ncharset on\n").starts_with("syntax error"));
}

#[test]
fn chain_runs_the_next_program() {
    let next = ultimate_basic::compiler::compile("print \"second\"\n", &CompileOptions::default()).prg;
    let mut cpu = machine();
    cpu.disk.insert(b"NEXT".to_vec(), next);
    cpu.keys.push_back(3);
    cpu.keys.extend(keys_for("print \"first\"\nchain \"NONE\"\nprint \"on\"\nchain \"NEXT\"\nprint \"never\"\n"));
    cpu.keys.extend([F3_RUN, b' ', CTRL_X, b'N']);
    cpu.run(400_000_000);
    let s = Session { cpu };
    assert_eq!(s.output(), "first\ron\rsecond\r", "status: {}", s.status());
}

/// The example of UB64.md, "Interrupts".
#[test]
fn irq_manual_example() {
    let md = std::fs::read_to_string("native/UB64.md").unwrap().replace("\r\n", "\n");
    let part = &md[md.find("### Interrupts").unwrap()..];
    let start = part.find("```basic\n").unwrap() + 9;
    let src = &part[start..start + part[start..].find("```").unwrap()];
    let cpu = run_with_irqs(src, 700);
    assert_eq!(String::from_utf8_lossy(&cpu.output), "100\r");
}

/// Types: start values, string fields, nested types, elements as parameters (the example of MANUAL.md and more)
#[test]
fn type_values_strings_nested_parameters_like_pc() {
    same_as_pc(
        "TYPE TPoint\nx AS BYTE = 3\ny AS WORD = 1000\nEND TYPE\ntype TEntity\nvar pos: TPoint\nvar hp: word = 100\n\
         var name: string * 6 = \"NOBODY\"\nvar tag: string\nendtype\nvar e: TEntity = array(20)\nvar i = 5\n\
         e[5].pos.x = 7\ne[i].name = \"ZS\" + \"OLTIKA\"\nprint e[5].name; \" \"; e[4].name; \" \"; e[19].hp; \" \"; e[19].pos.y\n\
         sub heal(p AS TEntity, amount AS WORD)\np.hp = p.hp + amount\np.pos.x = p.pos.x + 1\n\
         p.tag = p.name + \"!\"\nend sub\nsub twice(q: TEntity)\nheal(q, 1)\nheal(q, 2)\nend sub\n\
         heal(e[i], 25)\ntwice(e[i + 1])\nprint e[5].hp; \" \"; e[5].pos.x; \" \"; e[5].tag\n\
         print e[6].hp; \" \"; e[6].pos.x; \" \"; e[6].tag; \" \"; e[7].hp\nprint len(e[5].name) + 1; left$(e[4].name, 2)\n\
         if e[5].name = \"ZSOLTI\" then print \"same\"\nif e[5].tag <> \"X\" then print \"other\"\n\
         var s: string = e[5].name\nprint s\n",
    );
    same_as_pc("dim n(3) as string\nn(1) = \"abc\"\nvar x = 0\nx = 3 + len(n(1))\nprint x\nprint 2 * (1 + len(n(1)))\n");
}

/// Float fields: 5 bytes in UB64C (Q8.8 in ub), so they are compared with numbers here
#[test]
fn type_float_fields() {
    let src = "type V\nvar r: float = 1.5\nvar q: single = -3\nvar b: byte = 2\nendtype\ntype B\nvar n: byte\n\
         var v: V\nvar z: float = -0.25\nendtype\nvar a: B = array(3)\nvar r = 7.5\nvar i = 1\n\
         print a[2].v.r; \" \"; a[0].v.q\nprint a[1].z; \" \"; a[2].v.b\na[i].v.r = a[i].v.r * 2 + r\n\
         a[a[2].v.b].v.q = a[a[0].v.b - 1].v.r / 4\nprint a[1].v.r; \" \"; a[2].v.q\n\
         sub add(p as B, d as double)\np.v.r = p.v.r + d\nif p.v.r > 10 then p.n = 9\nend\nadd(a[1], 0.75)\n\
         print a[1].v.r; \" \"; a[1].n\nprint a[0].n; \" \"; str$(a[1].v.r)\ni = a[1].v.r\nprint i\n";
    println!("{}", compile_status(src));
    let s = type_and_run(src);
    assert_eq!(s.output(), "1.5 -3\r-.25 2\r10.5 2.625\r11.25 9\r0 11.25\r11\r", "status: {}", s.status());
}

#[test]
fn type_errors_nested() {
    assert!(compile_status("type T\nvar a: T\nendtype\n").contains("line 2"));
    assert!(compile_status("type T\nvar a: string * 254\nvar b: byte\nendtype\n").contains("line 3"));
    assert!(compile_status("type T\nvar a: byte\nendtype\nvar x: T = array(2)\nx[0] = 1\n").contains("line 5"));
}

/// The example of UB64.md, "Types"
#[test]
fn type_manual_example() {
    let md = std::fs::read_to_string("native/UB64.md").unwrap().replace("\r\n", "\n");
    let part = &md[md.find("type Point\n").unwrap()..];
    let s = type_and_run(&part[..part.find("```").unwrap()]);
    assert_eq!(s.output(), "ZSOLT 125 4\r", "status: {}", s.status());
}

/// A field deep in an expression (its overlay once wrote over the waiting operators), and a line of 79 tokens
#[test]
fn fields_in_brackets_and_long_lines_like_pc() {
    same_as_pc("type T\nvar b: byte = 7\nvar w: word = 3\nendtype\nvar e: T = array(3)\nprint 200 - (2 * (3 + e[1].b))\n\
                print 200 - (2 * (3 * (1 + e[1].b)))\nprint 1000 - (2 * (3 + 4 * (5 - e[e[1].w - 1].w)))\n");
    let long = |n: usize| format!("x={}\n", vec!["1"; n].join("+"));
    same_as_pc(&format!("var x=0\n{}print x\n", long(39)));
    assert!(compile_status(&format!("var x=0\n{}", long(39))).starts_with("ok"));
    same_as_pc("var c=chr$(65):print c+1\nvar a=1:var b=2:a=b+1:b=a+1:a=b+1:b=a+1:a=b+1:b=a+1:a=b+1:b=a+1:print a;b\n");
}

/// graphics on block: the same blocks as ub, which has characters 0-15 of its own for them
#[test]
fn block_graphics_like_pc() {
    let src = "var i = 0\ngraphics on block\ngcls\nfor i = 0 to 79\nplot4 i, i / 2\nplot4 i, 49\nnext\ncircle4 40, 25, 22\n\
               circle4 5, 6, 9\ncircle4 60, 36, 1\nfor i = 20 to 60\nplot4 erase i, 25\nplot4 erase i, i - 15\nnext\ndisplay on\n";
    let r = ultimate_basic::compiler::compile(src, &CompileOptions::default());
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let mut pc = Cpu::new(&r.prg);
    pc.run(50_000_000);
    let mut keys = keys_for(src);
    keys.push(F4_COMPILE);
    let s = Session::stop(keys);
    assert!(s.status().starts_with("ok"), "status: {}", s.status());
    let mut cpu = Cpu::new(&s.program());
    cpu.run(50_000_000);
    let chars = [0x20, 0x6C, 0x7B, 0x62, 0x7C, 0xE1, 0xFF, 0xFE, 0x7E, 0x7F, 0x61, 0xFC, 0xE2, 0xFB, 0xEC, 0xA0u8];
    let want: Vec<u8> = pc.mem[0x0400..0x07E8].iter().map(|&c| chars[c as usize]).collect();
    assert!(want.iter().filter(|&&c| c != 0x20).count() > 100);
    assert_eq!(&cpu.mem[0x0400..0x07E8], &want[..]);
    assert_eq!(cpu.mem[0xD800..0xDBE8], pc.mem[0xD800..0xDBE8]);
    assert_eq!((cpu.mem[0xD011] & 0x7F, cpu.mem[0xD018]), (0x1B, 0x14));
}

#[test]
fn hex_bin_dec_like_pc() {
    same_as_pc("var b = 200\nprint hex(b); \" \"; bin(b); \" \"; dec(b, 5); \"!\"; dec(b, 2); \"!\"\nprint hex($D020)\n\
                print dec(7, b - 197), hex(b + 1)\nprint at 0, 3, \"code: \", dec(0, 3), hex(175)\nprint dec(10, 4); dec(99, 2); dec(100, 4)\n");
    let s = type_and_run("dim n(2) as string\nn(1) = \"A\"\nprint chr$(asc(n(1))); dec(1000, 6); dec(65535, 6); dec(9999, 3)\n");
    assert_eq!(s.output(), "A  1000 655359999\r", "status: {}", s.status());
}

/// color screen, scroll x n narrow / wide, scroll row n left
#[test]
fn screen_colour_and_scroll_like_pc() {
    let src = "var i = 0\nfor i = 0 to 39\nscreen i, 12, i + 1\nnext\nscreen 0, 13, 99\nscroll row 12 left\nscreen 39, 12, 77\n\
               color screen 5, 24, 7\ni = 3\ncolor screen i, i + 1, i\nscroll x 5 narrow\npoke $0340, peek($D016)\n\
               scroll x i wide\npoke $0341, peek($D016)\nscroll y 2\nscroll x 1\n";
    let r = ultimate_basic::compiler::compile(src, &CompileOptions::default());
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let mut keys = keys_for(src);
    keys.push(F4_COMPILE);
    let s = Session::stop(keys);
    assert!(s.status().starts_with("ok"), "status: {}", s.status());
    let (mut pc, mut cpu) = (Cpu::new(&r.prg), Cpu::new(&s.program()));
    pc.run(50_000_000);
    cpu.run(50_000_000);
    for range in [0x0400..0x07E8, 0xD800..0xDBE8, 0x0340..0x0342, 0xD011..0xD012, 0xD016..0xD017] {
        assert_eq!(&cpu.mem[range.clone()], &pc.mem[range.clone()], "{range:X?}");
    }
    assert_eq!(cpu.mem[0x0400 + 12 * 40], 2);
}

/// s[i]: the code of a character
#[test]
fn string_index_like_pc() {
    same_as_pc("var s = \"ABC\"\nvar i = 1\nprint s[0]; \" \"; s[i]; \" \"; s[i + 1] + 1\nif s[3] = 0 then print \"end\"\n\
                var c = s[i]\nprint c\nvar t: string = \"x\" + s[1]\nprint t\nprint 3 * (1 + s[len(s) - 1])\n\
                fn count(p: string)\nvar n = 0\nwhile p[n] <> 0\nn = n + 1\nend\nreturn n\nend\nprint count(\"HELLO\")\nprint 10 + 2 * count(s + \"DE\") - count(left$(s, 1))\n\
                fn pick(p: string, k, q: string)\nif k = 1 then return p[0]\nreturn q[0]\nend\nprint pick(s, 1, \"X\"); pick(\"Q\", 1 + 1, s + s)\n");
    let s = type_and_run("var s = \"ABC\"\nvar i = 1\ns[i] = s[0] + 23\nprint s; s + \"!\"\nprint asc(mid$(s, 2)); len(left$(s, 1) + \"xy\")\n");
    assert_eq!(s.output(), "AXCAXC!\r883\r", "status: {}", s.status());
}

/// color pen: the cells' colours as in ub (its matrix is at $0400, here at $D000); fill color
#[test]
fn pen_and_fill_color_like_pc() {
    let src = "graphics on\ngcls\nplot 200, 100\ncolor pen 2\nline 0, 0, 100, 100\ncolor pen 6\ncircle 160, 100, 40\n\
               plot 319, 199\ncolor pen 0\nplot 8, 190\nplot erase 200, 100\nfill color 11\n";
    let r = ultimate_basic::compiler::compile(src, &CompileOptions::default());
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let mut keys = keys_for(src);
    keys.push(F4_COMPILE);
    let s = Session::stop(keys);
    assert!(s.status().starts_with("ok"), "status: {}", s.status());
    let (mut pc, mut cpu) = (Cpu::new(&r.prg), Cpu::new(&s.program()));
    pc.run(50_000_000);
    cpu.run(50_000_000);
    println!("{:X?} / {:X?}", &pc.mem[0x0400..0x0410], &cpu.mem[0xD000..0xD010]);
    let differ = (0..1000).filter(|i| pc.mem[0x0400 + i] != cpu.mem[0xD000 + i]).count();
    assert_eq!(differ, 0);
    assert_eq!(cpu.mem[0xE000..0xFF40], pc.mem[0x2000..0x3F40]);
    assert!(cpu.mem[0xD800..0xDBE8].iter().all(|&c| c & 15 == 11));
}

/// The commands `palette` sends to the Ultimate, from the program UB64C makes of `src` (files on the disk).
fn palette_commands(src: &str, files: &[(&str, Vec<u8>)]) -> Result<Vec<Vec<u8>>, String> {
    let mut cpu = machine();
    for (n, t) in files {
        cpu.disk.insert(n.as_bytes().to_vec(), t.clone());
    }
    cpu.keys.push_back(3);
    cpu.keys.extend(keys_for(src));
    cpu.keys.push_back(F4_COMPILE);
    cpu.halt_when_idle = true;
    cpu.run(400_000_000);
    let s = Session { cpu };
    if !s.status().starts_with("ok") {
        return Err(s.status());
    }
    let mut cpu = Cpu::new(&s.program());
    cpu.uci = Some(Default::default());
    cpu.run(5_000_000);
    let mut plain = Cpu::new(&s.program()); // without the interface: nothing happens
    plain.run(5_000_000);
    assert_eq!(plain.output, cpu.output);
    Ok(cpu.uci.unwrap().commands)
}

#[test]
fn palette_like_pc() {
    let src = "var i = 0\npalette reset\npalette 6, $3050C0\npalette 0, $FF00\npalette 15, 0 : palette 1, 200, 100, 50\n\
               for i = 0 to 3\npalette i + 16, i * 2, 255 - i, 7\nnext\nprint \"ok\"\n";
    let r = ultimate_basic::compiler::compile(src, &CompileOptions::default());
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    let mut pc = Cpu::new(&r.prg);
    pc.uci = Some(Default::default());
    pc.run(5_000_000);
    assert_eq!(palette_commands(src, &[]).unwrap(), pc.uci.unwrap().commands);
}

#[test]
fn palette_files_like_pc() {
    use ultimate_basic::compiler::u64pal::{palette_colors, palette_data};
    let example = |f: &str| std::fs::read(format!("examples/{f}")).unwrap();
    let gimp = "GIMP Palette\nName: x\n#\n".to_string() + &(0..16).map(|i| format!("{:3} 300 {}\tname\n", i, i * 9)).collect::<String>();
    let hex = "$1234567 no\r\n".to_string() + &(0..16).map(|i| format!("#10{:02x}{:02X}, {}", i, 255 - i, if i % 5 == 4 { "\r\n" } else { "" })).collect::<String>();
    let c0x: String = (0..17).map(|i| format!("0x0102{:02X}\n", i)).collect();
    for f in [example("u64-palette-green.vpl"), example("u64-palette-sunset.vpl"), gimp.into_bytes(), hex.into_bytes(), c0x.into_bytes()] {
        let want = palette_data(&palette_colors(&f).unwrap());
        let got = palette_commands("palette \"my.vpl\"\nprint \"ok\"\n", &[("MY.VPL", f)]).unwrap();
        assert_eq!(got, vec![want]);
    }
    assert!(palette_commands("palette \"my.vpl\"\n", &[]).unwrap_err().starts_with("cannot read the file"));
    assert!(palette_commands("palette \"my.vpl\"\n", &[("MY.VPL", b"00 11 22\n".to_vec())]).unwrap_err().starts_with("no 16 colours"));
}
