// `upic` (1.7.0): the picture block at $1000-$BFFF, the subs and the arrays at $C000, and the calls.
// The display code itself is cycle-exact at 64 MHz and is measured in VisualAssembler's and VMA's tests.

mod common;
use common::cpu6502::Cpu;
use ultimate_basic::compiler::{compile, compile_with_path, CompileOptions, CompileResult};

const OPTS: CompileOptions = CompileOptions { basic_stub: false, explicit: false, basic_print: false };

/// A Upic 1.3 file: the pixel byte of column c, row y is c ^ y; the border (first pixel) is 6.
fn upic_file() -> Vec<u8> {
    let mut f = vec![0u8; 256];
    f[..8].copy_from_slice(b"Upic1.3\xAE");
    for i in 0..48 {
        f[0xD0 + i] = i as u8;
    }
    f.extend((0..49152usize).map(|i| ((i >> 8) ^ i) as u8));
    f[256] = 0x66;
    f
}

fn build_with(name: &str, file: &[u8], src: &str) -> CompileResult {
    let dir = std::env::temp_dir().join(format!("ub-upic-{}-{}", name, std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("p.upic"), file).unwrap();
    let res = compile_with_path(src, &OPTS, Some(&dir.join("main.ub")));
    std::fs::remove_dir_all(&dir).ok();
    res
}

fn at(res: &CompileResult, addr: usize) -> &[u8] {
    &res.prg[addr - 0x0801 + 2..]
}

#[test]
fn the_picture_block_and_the_subs() {
    let src = "upic load \"p.upic\"\nvar n = 1\ndim a(300) as byte\nupic on\nif upic() then\n  upic show\n  call f()\nend\nupic off\nsub f()\n  a[2] = n\nend\n";
    let res = build_with("block", &upic_file(), src);
    assert!(res.errors.is_empty(), "{:?}", res.errors);
    assert!(at(&res, 0x1000)[..0xB00].iter().all(|&b| b == 0));
    assert_eq!(at(&res, 0x1B00)[0], 0x4C);
    let pic = at(&res, 0x2000);
    for (c, y) in [(0usize, 0usize), (0, 199), (77, 100), (159, 199)] {
        assert_eq!(pic[c * 256 + y], ((c + 16) ^ (y + 26)) as u8, "column {c} row {y}");
    }
    assert_eq!(pic[200..248], (0..48).collect::<Vec<u8>>()[..]);
    assert_eq!(pic[456..463], *b"UPIC\x01\x06\x01");
    // the sub is at $C000 and the array after it, not on top of it
    let code = at(&res, 0x0801);
    assert!(code[..0x7FF].windows(3).any(|w| w == [0x20, 0x00, 0xC0]), "JSR $C000");
    for jsr in [0x00u8, 0x03, 0x06] {
        assert!(code[..0x7FF].windows(3).any(|w| w == [0x20, jsr, 0x1B]), "JSR $1B{jsr:02X}");
    }
    let end = 0x0801 + res.prg.len() - 2;
    let array = res.map.arrays.iter().find(|a| a.name == "a").unwrap();
    assert!(array.base_addr as usize >= end, "array ${:04X}, code to ${end:04X}", array.base_addr);
}

#[test]
fn without_the_turbo_registers_the_program_goes_on() {
    let src = "upic load \"p.upic\"\nvar ok = 9\nupic on\nok = upic()\nupic show\nupic off\npoke $C800, ok\npoke $C801, 77\n";
    let res = build_with("off", &upic_file(), src);
    assert!(res.errors.is_empty(), "{:?}", res.errors);
    let mut cpu = Cpu::new(&res.prg);
    cpu.mem[0xD011] = 0x1B;
    let zp: Vec<u8> = (0xB0..=0xFE).map(|a| a ^ 0x5A).collect();
    cpu.mem[0xB0..=0xFE].copy_from_slice(&zp);
    cpu.run(5_000_000);
    assert_eq!(cpu.mem[0xC800..0xC802], [0, 77]);
    assert_eq!(cpu.mem[0xD011], 0x1B);
    assert_eq!(cpu.mem[1], 0x37);
    assert_eq!(cpu.mem[0xB0..0xD8], zp[..0x28]);
    assert_eq!(cpu.mem[0xFB..0xFF], zp[0x4B..]);
}

#[test]
fn other_picture_files_and_errors() {
    let headerless = &upic_file()[256..];
    let res = build_with("v12", headerless, "upic load \"p.upic\"\nupic on\n");
    assert!(res.errors.is_empty(), "{:?}", res.errors);
    assert_eq!(at(&res, 0x2000)[462], 0, "no colours of its own");

    let has = |res: CompileResult, what: &str| assert!(res.errors.iter().any(|e| e.contains(what)), "{what}: {:?}", res.errors);
    has(build_with("bad", &[1, 2, 3], "upic load \"p.upic\"\n"), "not a UPIC picture");
    has(build_with("two", headerless, "upic load \"p.upic\"\nupic load \"p.upic\"\n"), "one picture");
    has(compile("upic load \"none.upic\"\n", &OPTS), "cannot read");
    has(compile("var a = 1\nupic show\n", &OPTS), "line 2: upic needs a picture");
    has(compile("if upic() then\nend\n", &OPTS), "upic needs a picture");
    let long = "poke $C900, 1\n".repeat(500);
    has(build_with("long", headerless, &format!("upic load \"p.upic\"\n{long}")), "move code into subs");
    // the name stays free for a variable
    let res = compile("var upic = 3\nupic = upic + 1\npoke $C000, upic\n", &OPTS);
    assert!(res.errors.is_empty(), "{:?}", res.errors);
    let mut cpu = Cpu::new(&res.prg);
    cpu.run(10_000);
    assert_eq!(cpu.mem[0xC000], 4);
}

/// `org $C000` puts code where the arrays start: they move behind it (they overwrote it before 1.7.0).
#[test]
fn arrays_stay_clear_of_code_at_c000() {
    let src = "dim a(300) as byte\nvar i: word = 0\nfor i = 0 to 299\n  a[i] = 7\nnext\ncall f()\npoke $02F0, a[4]\norg $C000\nsub f()\n  a[4] = 42\nend\n";
    let res = compile(src, &OPTS);
    assert!(res.errors.is_empty(), "{:?}", res.errors);
    let mut cpu = Cpu::new(&res.prg);
    cpu.run(1_000_000);
    assert_eq!(cpu.mem[0x02F0], 42);
    let res = compile(&src.replace("300", "4090"), &OPTS);
    assert!(res.errors.iter().any(|e| e.contains("the code at $C000 leaves")), "{:?}", res.errors);
}

#[test]
fn the_example_compiles() {
    let path = std::path::Path::new("examples/upic_demo.ub");
    let res = compile_with_path(&std::fs::read_to_string(path).unwrap(), &OPTS, Some(path));
    assert!(res.errors.is_empty(), "{:?}", res.errors);
}
