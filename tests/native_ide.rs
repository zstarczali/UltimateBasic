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

fn ide_prg() -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("native/ide.ub");
    let src = std::fs::read_to_string(&path).unwrap();
    let r = compile_with_path(&src, &CompileOptions::default(), Some(&path));
    assert!(r.errors.is_empty(), "ide.ub: {:?}", r.errors);
    r.prg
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
        let mut cpu = Cpu::new(&ide_prg());
        cpu.reu = Some(Reu::new(512 * 1024));
        cpu.keys.extend(keys);
        cpu.keys.extend([CTRL_X, b'Y']);
        cpu.run(400_000_000);
        Session { cpu }
    }

    /// Type the keys and stop when the IDE waits for the next one.
    fn stop(keys: Vec<u8>) -> Session {
        let mut cpu = Cpu::new(&ide_prg());
        cpu.reu = Some(Reu::new(512 * 1024));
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
