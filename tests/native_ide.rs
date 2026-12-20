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
fn debug_program() {
    let src = std::env::var("SRC").unwrap_or("var x = 5\\nvar i = 0\\nfor i = 1 to 3\\nprint i * x\\nnext\\n".into()).replace("\\n", "\n");
    let mut keys = keys_for(&src);
    keys.push(F2);
    let s = Session::stop(keys);
    println!("status {}", s.status());
    let p = s.program();
    let start = u16::from_le_bytes([p[2 + 0x0F], p[2 + 0x10]]) as usize; // rt_end at $0810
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
    cpu.keys.push_back(F2);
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
                let (p, l) = (m[0xBC78 + k] as usize, m[0xBCA0 + k] as usize);
                print!("[{} {} {:?}] ", m[0xBC00 + k], m[0xBC28 + k] as u16 | (m[0xBC50 + k] as u16) << 8, String::from_utf8_lossy(&m[0xA780 + p..0xA780 + p + l]));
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
    loop {
        let op = cpu.mem[cpu.pc as usize];
        if op == 0 { break; }
        if !cpu.step() { break; }
        if cpu.pc < prev || cpu.pc > prev.wrapping_add(3) {
            last.push_back((prev, cpu.pc));
            if last.len() > 30 { last.pop_front(); }
        }
        prev = cpu.pc;
    }
    println!("at {:04x}: {:04x?}", cpu.pc, last);
}
