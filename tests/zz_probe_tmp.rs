mod common;
use common::cpu6502::*;
use ultimate_basic::compiler::{compile, CompileOptions};
#[test]
fn probe() {
    let all = std::fs::read_to_string(std::env::var("PROBE").unwrap()).unwrap().replace('\r', "");
    for src in all.split("@@\n") {
        let src = src.to_string();
        let r = std::panic::catch_unwind(|| {
            let res = compile(&src, &CompileOptions { basic_stub: false, explicit: false, basic_print: false });
            if !res.errors.is_empty() { return format!("ERR {:?}", res.errors); }
            let mut cpu = Cpu::new(&res.prg);
            cpu.run(3_000_000);
            format!("{:?} warn={:?}", String::from_utf8_lossy(&cpu.output), res.warnings)
        });
        println!("@@ {}\n   -> {}", src.trim().replace('\n', " | "), r.unwrap_or("PANIC / no end".into()));
    }
}
