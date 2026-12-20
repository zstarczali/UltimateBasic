// The native IDE (native/ide.ub) in the test emulator with a REU: keys typed into the editor,
// F1 compiles and runs the program on the "C64", and its output must be the same as the
// output of the same source compiled by this (PC) compiler.
//
// native/gen.ub and native/asm/*.bin are made by `python native/build.py` and committed.

mod common;
use common::cpu6502::{Cpu, Reu};
use ultimate_basic::compiler::{compile_with_path, CompileOptions};

const F1: u8 = 133;
const F2: u8 = 137;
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
    let (ide, comp) = PRGS.get_or_init(|| (build("ide.ub"), build("compiler.ub")));
    let mut cpu = Cpu::new(ide);
    cpu.reu = Some(Reu::new(512 * 1024));
    cpu.disk.insert(b"UB64C".to_vec(), comp.clone());
    cpu
}

/// ASCII text -> the keys that type it (lower case unshifted, upper case shifted).
fn keys_for(text: &str) -> Vec<u8> {
    text.bytes()
        .map(|c| match c {
            b'a'..=b'z' => c - 32,
            b'A'..=b'Z' => c + 128,
            b'\n' => 13,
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
        cpu.keys.extend(keys);
        cpu.keys.extend([CTRL_X, b'Y']);
        cpu.run(400_000_000);
        Session { cpu }
    }

    /// Type the keys and stop when the IDE waits for the next one.
    fn stop(keys: Vec<u8>) -> Session {
        let mut cpu = machine();
        cpu.keys.extend(keys);
        cpu.halt_when_idle = true;
        cpu.run(400_000_000);
        Session { cpu }
    }

    fn output(&self) -> String {
        String::from_utf8_lossy(&self.cpu.output).into_owned()
    }

    /// The status line (row 24 of the shadow text at $C400).
    fn status(&self) -> String {
        let row = &self.cpu.mem[0xC400 + 24 * 80..0xC400 + 25 * 80];
        String::from_utf8_lossy(row).trim_end().to_string()
    }

    /// The program the IDE compiled (REU bank 2, $0801..).
    fn program(&self) -> Vec<u8> {
        let reu = self.cpu.reu.as_ref().unwrap();
        let len = u16::from_le_bytes([self.cpu.mem[0xA70C], self.cpu.mem[0xA70D]]) as usize;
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

/// Type `src`, run it with F1 (a key after it ends), quit; returns the session.
fn type_and_run(src: &str) -> Session {
    let mut keys = keys_for(src);
    keys.push(F1);
    keys.push(b' ');
    Session::run(keys)
}

fn same_as_pc(src: &str) {
    let s = type_and_run(src);
    assert_eq!(s.output(), pc_output(src), "status: {}", s.status());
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
    keys.push(F2);
    let s = Session::stop(keys);
    assert!(s.status().contains("expected )"), "status: {}", s.status());
}

#[test]
fn compiled_program_runs_alone() {
    let mut keys = keys_for("print 1 + 2\n");
    keys.push(F2);
    let s = Session::stop(keys);
    assert!(s.status().starts_with("ok"), "status: {}", s.status());
    let mut cpu = Cpu::new(&s.program());
    cpu.run(1_000_000);
    assert_eq!(String::from_utf8_lossy(&cpu.output), "3\r");
}

#[test]
#[ignore]
fn debug_status() {
    for src in ["print 1\n", "print 1 + 2\n", "var x = 5\n", "var x = 5\nprint x\n"] {
        let mut keys = keys_for(src);
        keys.push(F2);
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

#[test]
#[ignore]
fn debug_trace() {
    let mut cpu = machine();
    cpu.keys.extend(keys_for("print 1\n"));
    cpu.keys.push_back(F2);
    cpu.halt_when_idle = true;
    let mut on = false;
    let mut prev = 0u16;
    let mut jumps = vec![];
    while cpu.step() {
        if cpu.pc == 0xCC0C { on = true; println!("LEN {:02x?} regs before", &cpu.mem[0x2C2..0x2C4]); }
        if on && cpu.pc == 0x080D { println!("at 080d: {:02x?} reu regs {:02x?}", &cpu.mem[0x0829..0x0831], cpu.reu.as_ref().unwrap().regs); }
        if on && (cpu.pc < prev || cpu.pc > prev.wrapping_add(3)) {
            jumps.push((prev, cpu.pc));
        }
        prev = cpu.pc;
        if on && cpu.pc == 0xCC0F { break; }
        if cpu.steps > 300_000_000 { break; }
    }
    // squeeze repeats
    let mut seen = std::collections::HashSet::new();
    for (a, b) in jumps { if seen.insert((a, b)) { print!("{:04x}>{:04x} ", a, b); } }
    println!();
}
