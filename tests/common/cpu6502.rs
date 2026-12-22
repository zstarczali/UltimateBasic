// Full (official-opcode) 6502 emulator used by semantic codegen tests.
//
// Programs are loaded from a PRG image and run until the main program's final
// RTS. KERNAL / BASIC ROM calls (JSR/JMP into $A000-$BFFF or $E000-$FFFF) are
// trapped: CHROUT ($FFD2) appends A to `output`, everything else returns
// immediately with A unchanged (GETIN returns 0).

#![allow(dead_code)]

use ultimate_basic::compiler::{compile, CompileOptions, CompileResult};

pub const CHROUT: u16 = 0xFFD2;
pub const GETIN: u16 = 0xFFE4;
pub const BASIN: u16 = 0xFFCF;

pub struct Cpu {
    pub mem: Vec<u8>,
    pub pc: u16,
    pub sp: u8,
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub c: bool,
    pub z: bool,
    pub i: bool,
    pub d: bool,
    pub v: bool,
    pub n: bool,
    pub cycles: u64,
    pub steps: u64,
    pub output: Vec<u8>,
    /// Keys returned by BASIN ($FFCF), in order; CR once empty.
    pub input: std::collections::VecDeque<u8>,
    /// Keys returned by GETIN ($FFE4), in order; 0 (no key) once empty.
    pub keys: std::collections::VecDeque<u8>,
    call_depth: usize,
    /// Simulated IRQs in progress (`irq()`), ended by `JMP $EA81`.
    in_irq: usize,
    /// Ultimate Command Interface at $DF1C/$DF1D (None: open bus, no interface).
    pub uci: Option<Uci>,
    /// RAM Expansion Unit at $DF00-$DF0A (None: no REU).
    pub reu: Option<Reu>,
    /// A Magic Desk cartridge: its 8 KB banks at $8000-$9FFF, chosen with $DE00 (bit 7: off).
    pub cart: Option<Vec<Vec<u8>>>,
    pub cart_bank: u8,
    /// Files for KERNAL LOAD (SETNAM name in PETSCII -> PRG bytes with the load address).
    /// no drive: OPEN and SAVE fail (carry set)
    pub no_drive: bool,
    pub disk: std::collections::HashMap<Vec<u8>, Vec<u8>>,
    file_name: Vec<u8>,
    file_sec: u8,
    file_lfn: u8,
    /// OPENed files: logical number -> (name up to a comma, bytes written); CLOSE puts them on `disk`
    files: std::collections::HashMap<u8, (Vec<u8>, Vec<u8>)>,
    /// CHKOUT: CHROUT writes to this file
    out_file: Option<u8>,
    /// CHKIN: BASIN reads this file's bytes (and where it is)
    in_file: Option<(Vec<u8>, usize)>,
    /// where reading stopped in each open file (CHKIN goes on from there, as the KERNAL does)
    in_pos: std::collections::HashMap<u8, usize>,
    in_lfn: u8,
    /// the KERNAL status (READST): $40 after the last byte
    st: u8,
    /// Stop (step returns false) when GETIN is called with no key left.
    pub halt_when_idle: bool,
    halted: bool,
}

/// A model of a 1750-type REU: registers $DF02-$DF08 (C64 address, REU address, bank,
/// length), a command written to $DF01 with bit 7 set runs at once (stash, fetch, swap,
/// verify); without autoload (bit 5) the address registers end up after the block.
pub struct Reu {
    pub mem: Vec<u8>,
    pub regs: [u8; 11],
}

impl Reu {
    pub fn new(size: usize) -> Self {
        Reu { mem: vec![0; size], regs: [0; 11] }
    }
}

/// A model of the Ultimate Command Interface: $DF1D reads $C9, command bytes are written to
/// $DF1D, bit 0 of $DF1C pushes the command (it ends at once with an empty answer: state $20),
/// bit 1 accepts the data (state back to idle).
#[derive(Default)]
pub struct Uci {
    pub state: u8,
    pub pending: Vec<u8>,
    pub commands: Vec<Vec<u8>>,
}

impl Cpu {
    pub fn new(prg: &[u8]) -> Self {
        let mut mem = vec![0u8; 65536];
        mem[0] = 0x2F; // processor port as after reset: BASIC, KERNAL and I/O visible
        mem[1] = 0x37;
        let load = u16::from_le_bytes([prg[0], prg[1]]);
        let start = load as usize;
        mem[start..start + prg.len() - 2].copy_from_slice(&prg[2..]);
        // With a BASIC stub (`SYS 2061`) the machine code starts at $080D.
        let pc = if prg.len() > 7 && prg[6] == 0x9E { 0x080D } else { load };
        Cpu {
            mem,
            pc,
            sp: 0xFF,
            a: 0,
            x: 0,
            y: 0,
            c: false,
            z: false,
            i: false,
            d: false,
            v: false,
            n: false,
            cycles: 0,
            steps: 0,
            output: Vec::new(),
            input: std::collections::VecDeque::new(),
            keys: std::collections::VecDeque::new(),
            call_depth: 0,
            in_irq: 0,
            uci: None,
            reu: None,
            cart: None,
            cart_bank: 0,
            halt_when_idle: false,
            disk: Default::default(),
            no_drive: false,
            file_name: vec![],
            file_sec: 0,
            file_lfn: 0,
            files: std::collections::HashMap::new(),
            out_file: None,
            in_file: None,
            in_pos: std::collections::HashMap::new(),
            in_lfn: 0,
            st: 0,
            halted: false,
        }
    }

    /// Run until the top-level RTS. Panics if `max_steps` is exceeded.
    pub fn run(&mut self, max_steps: u64) {
        while self.step() {
            if self.steps > max_steps {
                panic!("CPU exceeded step budget at ${:04X}", self.pc);
            }
        }
    }

    /// Take an IRQ through the KERNAL: push PC and P, set I, push A/X/Y (as
    /// the KERNAL entry does) and jump through $0314. `JMP $EA81` undoes it.
    pub fn irq(&mut self) {
        self.push((self.pc >> 8) as u8);
        self.push(self.pc as u8);
        self.push(self.status(false));
        self.i = true;
        self.push(self.a);
        self.push(self.x);
        self.push(self.y);
        self.pc = u16::from_le_bytes([self.mem[0x0314], self.mem[0x0315]]);
        self.in_irq += 1;
    }

    /// Alias of `run` used by the older integration tests.
    pub fn run_until_main_rts(&mut self, max_steps: usize) {
        self.run(max_steps as u64)
    }

    /// BASIC ROM visible at $A000-$BFFF (processor port $01: LORAM and HIRAM set).
    pub fn basic_visible(&self) -> bool {
        self.mem[1] & 3 == 3
    }

    fn is_rom(&self, addr: u16) -> bool {
        ((0xA000..0xC000).contains(&addr) && self.basic_visible()) || addr >= 0xE000
    }

    fn rom_call(&mut self, addr: u16) {
        // (is_rom only reports $A000-$BFFF as ROM while BASIC is visible, so a
        //  BASIC call with the ROM banked out runs into RAM and fails there)
        match addr {
            CHROUT => match self.out_file {
                Some(f) => {
                    if let Some(file) = self.files.get_mut(&f) {
                        file.1.push(self.a);
                    }
                }
                None => self.output.push(self.a),
            },
            0xFFC0 => {
                if self.no_drive {
                    self.a = 5; // DEVICE NOT PRESENT
                    self.c = true;
                    return;
                }
                // OPEN (the name up to a comma: "DATA,S,W" writes DATA)
                let name: Vec<u8> = self.file_name.split(|&b| b == b',').next().unwrap_or(&[]).to_vec();
                self.st = 0;
                self.files.insert(self.file_lfn, (name, vec![]));
            }
            0xFFC9 => self.out_file = Some(self.x), // CHKOUT
            0xFFC6 => {
                // CHKIN: a file of the disk (missing: an error status at once)
                let data = self.files.get(&self.x).and_then(|f| self.disk.get(&f.0)).cloned();
                let pos = self.in_pos.get(&self.x).copied().unwrap_or(0);
                self.st = if data.as_ref().map_or(true, |d| d.len() <= pos) { 0x42 } else { 0 };
                self.in_lfn = self.x;
                self.in_file = Some((data.unwrap_or_default(), pos));
            }
            0xFFB7 => {
                self.a = self.st; // READST
                self.set_zn(self.a);
            }
            0xFFCC => {
                // CLRCHN
                self.out_file = None;
                if let Some((_, pos)) = self.in_file.take() {
                    self.in_pos.insert(self.in_lfn, pos);
                }
            }
            0xFFC3 => {
                // CLOSE
                self.in_pos.remove(&self.a);
                if let Some((name, data)) = self.files.remove(&self.a) {
                    // (a file only read, or not written to, stays as it is)
                    if !name.is_empty() && !data.is_empty() {
                        self.disk.insert(name, data);
                    }
                }
            }
            0xFFD8 => {
                if self.no_drive {
                    self.a = 5;
                    self.c = true;
                    return;
                }
                // SAVE: A = the zero page pair of the start, X/Y = the end (excluded)
                let zp = self.a as usize;
                let from = u16::from_le_bytes([self.mem[zp], self.mem[zp + 1]]) as usize;
                let to = u16::from_le_bytes([self.x, self.y]) as usize;
                let mut f = vec![from as u8, (from >> 8) as u8];
                f.extend_from_slice(&self.mem[from..to.max(from)]);
                self.disk.insert(self.file_name.clone(), f);
            }
            GETIN => {
                if self.keys.is_empty() && self.halt_when_idle {
                    self.halted = true;
                }
                self.a = self.keys.pop_front().unwrap_or(0);
                self.set_zn(self.a);
            }
            // PLOT with C=1 (read): Y = column since the last CR
            0xFFF0 if self.c => {
                let col = self.output.iter().rev().take_while(|&&b| b != 0x0D).count();
                self.y = (col % 40) as u8;
            }
            0xFFBD => {
                // SETNAM: A = length, X/Y = name
                let at = u16::from_le_bytes([self.x, self.y]) as usize;
                self.file_name = self.mem[at..at + self.a as usize].to_vec();
            }
            0xFFBA => {
                // SETLFS
                self.file_lfn = self.a;
                self.file_sec = self.y;
            }
            0xFFD5 if self.a == 0 => {
                // LOAD: secondary 0 -> to X/Y, else to the file's address; X/Y = end, C = error
                let file = if self.file_name == b"$" { Some(self.directory()) } else { self.disk.get(&self.file_name).cloned() };
                match file {
                    Some(f) if f.len() >= 2 => {
                        let to = if self.file_sec == 0 {
                            u16::from_le_bytes([self.x, self.y])
                        } else {
                            u16::from_le_bytes([f[0], f[1]])
                        } as usize;
                        self.mem[to..to + f.len() - 2].copy_from_slice(&f[2..]);
                        let end = (to + f.len() - 2) as u16;
                        self.x = end as u8;
                        self.y = (end >> 8) as u8;
                        self.c = false;
                        return;
                    }
                    _ => {
                        self.a = 4; // FILE NOT FOUND
                        self.c = true;
                        return;
                    }
                }
            }
            BASIN if self.in_file.is_some() => {
                let (data, pos) = self.in_file.as_mut().unwrap();
                let k = data.get(*pos).copied().unwrap_or(13);
                *pos += 1;
                if *pos >= data.len() {
                    self.st |= 0x40;
                }
                self.a = k;
                self.set_zn(k);
            }
            BASIN => {
                let k = self.input.pop_front().unwrap_or(0x0D);
                self.output.push(k); // BASIN echoes
                self.a = k;
                self.set_zn(k);
            }
            _ => {}
        }
        self.c = false;
    }

    /// LOAD "$": the disk's directory as a BASIC program at $0801, like a 1541 sends it.
    fn directory(&self) -> Vec<u8> {
        let mut lines: Vec<(u16, Vec<u8>)> = vec![(0, b"\x12\"UB DISK         \" 01 2A".to_vec())];
        let mut names: Vec<&Vec<u8>> = self.disk.keys().collect();
        names.sort();
        for n in names {
            let f = &self.disk[n];
            let mut t = b"   \"".to_vec();
            t.extend_from_slice(n);
            t.push(b'"');
            t.extend(std::iter::repeat(b' ').take(17 - n.len().min(16)));
            t.extend_from_slice(if f.first() == Some(&1) && f.get(1) == Some(&8) { b"PRG" } else { b"SEQ" });
            lines.push((((f.len() + 253) / 254) as u16, t));
        }
        lines.push((600, b"BLOCKS FREE.".to_vec()));
        let mut out = vec![0x01, 0x08];
        let mut at = 0x0801usize;
        for (num, text) in lines {
            let next = at + 4 + text.len() + 1;
            // a 1541 sends dummy links ($0101); BASIC relinks the lines after LOAD
            let _ = next;
            out.extend_from_slice(&[0x01, 0x01]);
            out.extend_from_slice(&num.to_le_bytes());
            out.extend_from_slice(&text);
            out.push(0);
            at = next;
        }
        out.extend_from_slice(&[0, 0]);
        out
    }

    /// PAL raster line derived from the cycle count (63 cycles x 312 lines).
    pub fn raster_line(&self) -> u16 {
        ((self.cycles / 63) % 312) as u16
    }
    fn rd(&self, addr: u16) -> u8 {
        match addr {
            // BASIC ROM: no image here — a fixed pattern makes reads of arrays
            // under the ROM without banking it out visibly wrong
            0xA000..=0xBFFF if self.basic_visible() => 0xAA,
            0xD012 => self.raster_line() as u8,
            0xD011 => (self.mem[0xD011] & 0x7F) | if self.raster_line() > 255 { 0x80 } else { 0 },
            0xD031 => 0xFF, // open bus: no turbo register on a C64
            0x8000..=0x9FFF if self.cart.is_some() && self.cart_bank & 0x80 == 0 => {
                self.cart.as_ref().unwrap()[self.cart_bank as usize][(addr - 0x8000) as usize]
            }
            0xDF00..=0xDF0A if self.reu.is_some() => {
                let reu = self.reu.as_ref().unwrap();
                if addr == 0xDF00 { 0x10 } else { reu.regs[(addr - 0xDF00) as usize] }
            }
            0xDF1C if self.uci.is_some() => self.uci.as_ref().unwrap().state,
            0xDF1D if self.uci.is_some() => 0xC9,
            _ => self.mem[addr as usize],
        }
    }
    fn wr(&mut self, addr: u16, v: u8) {
        if self.cart.is_some() && addr == 0xDE00 {
            self.cart_bank = v;
            return;
        }
        if self.reu.is_some() && (0xDF00..=0xDF0A).contains(&addr) {
            self.reu.as_mut().unwrap().regs[(addr - 0xDF00) as usize] = v;
            if addr == 0xDF01 && v & 0x80 != 0 {
                self.reu_transfer(v);
            }
            return;
        }
        if let (Some(uci), 0xDF1C..=0xDF1D) = (self.uci.as_mut(), addr) {
            if addr == 0xDF1D {
                uci.pending.push(v);
            } else if v & 1 != 0 {
                uci.commands.push(std::mem::take(&mut uci.pending));
                uci.state = 0x20;
            } else if v & 2 != 0 {
                uci.state = 0;
            }
            return;
        }
        self.mem[addr as usize] = v;
    }
    fn reu_transfer(&mut self, cmd: u8) {
        let mut reu = self.reu.take().unwrap();
        let r = reu.regs;
        let mut c64 = u16::from_le_bytes([r[2], r[3]]);
        let size = reu.mem.len();
        let mut ra = (u32::from_le_bytes([r[4], r[5], r[6], 0]) as usize) % size;
        let len = match u16::from_le_bytes([r[7], r[8]]) {
            0 => 0x10000,
            n => n as usize,
        };
        for _ in 0..len {
            match cmd & 3 {
                // (the cartridge window through rd: the copier stashes straight from the ROM banks)
                0 if self.cart.is_some() && (0x8000..0xA000).contains(&c64) => reu.mem[ra] = self.rd(c64),
                0 => reu.mem[ra] = self.mem[c64 as usize],
                1 => self.mem[c64 as usize] = reu.mem[ra],
                2 => std::mem::swap(&mut self.mem[c64 as usize], &mut reu.mem[ra]),
                _ => {}
            }
            if r[0x0A] & 0x80 == 0 {
                c64 = c64.wrapping_add(1); // ($DF0A bit 7: the C64 address fixed, bit 6: the REU's)
            }
            if r[0x0A] & 0x40 == 0 {
                ra = (ra + 1) % size;
            }
        }
        self.cycles += len as u64;
        if cmd & 0x20 == 0 {
            reu.regs[2..4].copy_from_slice(&c64.to_le_bytes());
            reu.regs[4] = ra as u8;
            reu.regs[5] = (ra >> 8) as u8;
            reu.regs[6] = (ra >> 16) as u8;
            reu.regs[7] = 1;
            reu.regs[8] = 0;
        }
        reu.regs[1] &= 0x7F;
        self.reu = Some(reu);
    }

    fn fetch(&mut self) -> u8 {
        let b = self.rd(self.pc);
        self.pc = self.pc.wrapping_add(1);
        b
    }
    fn fetch16(&mut self) -> u16 {
        let lo = self.fetch();
        let hi = self.fetch();
        u16::from_le_bytes([lo, hi])
    }
    fn rd16_zp(&self, zp: u8) -> u16 {
        u16::from_le_bytes([self.rd(zp as u16), self.rd(zp.wrapping_add(1) as u16)])
    }
    fn push(&mut self, v: u8) {
        self.wr(0x0100 | self.sp as u16, v);
        self.sp = self.sp.wrapping_sub(1);
    }
    fn pop(&mut self) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        self.rd(0x0100 | self.sp as u16)
    }
    fn set_zn(&mut self, v: u8) {
        self.z = v == 0;
        self.n = v & 0x80 != 0;
    }
    fn status(&self, b: bool) -> u8 {
        (self.n as u8) << 7
            | (self.v as u8) << 6
            | 0x20
            | (b as u8) << 4
            | (self.d as u8) << 3
            | (self.i as u8) << 2
            | (self.z as u8) << 1
            | self.c as u8
    }
    fn set_status(&mut self, p: u8) {
        self.n = p & 0x80 != 0;
        self.v = p & 0x40 != 0;
        self.d = p & 0x08 != 0;
        self.i = p & 0x04 != 0;
        self.z = p & 0x02 != 0;
        self.c = p & 0x01 != 0;
    }

    fn adc(&mut self, m: u8) {
        let sum = self.a as u16 + m as u16 + self.c as u16;
        let r = sum as u8;
        self.v = (!(self.a ^ m) & (self.a ^ r) & 0x80) != 0;
        self.c = sum > 0xFF;
        self.a = r;
        self.set_zn(r);
    }
    fn sbc(&mut self, m: u8) {
        self.adc(!m);
    }
    fn cmp(&mut self, r: u8, m: u8) {
        self.c = r >= m;
        self.set_zn(r.wrapping_sub(m));
    }
    fn branch(&mut self, take: bool) {
        let off = self.fetch() as i8;
        if take {
            self.pc = self.pc.wrapping_add_signed(off as i16);
            self.cycles += 1;
        }
    }

    /// Effective address for the addressing-mode group of `op`.
    /// Returns None for immediate / accumulator / implied.
    fn ea(&mut self, mode: Mode) -> u16 {
        match mode {
            Mode::Zp => self.fetch() as u16,
            Mode::ZpX => self.fetch().wrapping_add(self.x) as u16,
            Mode::ZpY => self.fetch().wrapping_add(self.y) as u16,
            Mode::Abs => self.fetch16(),
            Mode::AbsX => self.fetch16().wrapping_add(self.x as u16),
            Mode::AbsY => self.fetch16().wrapping_add(self.y as u16),
            Mode::IndX => {
                let zp = self.fetch().wrapping_add(self.x);
                self.rd16_zp(zp)
            }
            Mode::IndY => {
                let zp = self.fetch();
                self.rd16_zp(zp).wrapping_add(self.y as u16)
            }
            Mode::Imm => {
                let a = self.pc;
                self.pc = self.pc.wrapping_add(1);
                a
            }
        }
    }

    /// Execute one instruction. Returns false on the top-level RTS.
    pub fn step(&mut self) -> bool {
        if self.halted {
            return false;
        }
        self.steps += 1;
        let op = self.fetch();
        use Mode::*;
        // Common ALU groups (cc=01): ORA AND EOR ADC STA LDA CMP SBC
        if op & 0x03 == 0x01 {
            let mode = match (op >> 2) & 7 {
                0 => IndX,
                1 => Zp,
                2 => Imm,
                3 => Abs,
                4 => IndY,
                5 => ZpX,
                6 => AbsY,
                _ => AbsX,
            };
            let addr = self.ea(mode);
            self.cycles += 3;
            match op >> 5 {
                0 => {
                    self.a |= self.rd(addr);
                    self.set_zn(self.a)
                }
                1 => {
                    self.a &= self.rd(addr);
                    self.set_zn(self.a)
                }
                2 => {
                    self.a ^= self.rd(addr);
                    self.set_zn(self.a)
                }
                3 => self.adc(self.rd(addr)),
                4 => {
                    if mode == Imm {
                        panic!("illegal opcode ${:02X}", op);
                    }
                    self.wr(addr, self.a)
                }
                5 => {
                    self.a = self.rd(addr);
                    self.set_zn(self.a)
                }
                6 => self.cmp(self.a, self.rd(addr)),
                _ => self.sbc(self.rd(addr)),
            }
            return true;
        }

        self.cycles += 2;
        match op {
            // ── shifts / rotates / inc / dec on memory ──
            0x06 | 0x16 | 0x0E | 0x1E | 0x26 | 0x36 | 0x2E | 0x3E | 0x46 | 0x56 | 0x4E
            | 0x5E | 0x66 | 0x76 | 0x6E | 0x7E | 0xC6 | 0xD6 | 0xCE | 0xDE | 0xE6 | 0xF6
            | 0xEE | 0xFE => {
                let mode = match (op >> 2) & 7 {
                    1 => Zp,
                    3 => Abs,
                    5 => ZpX,
                    _ => AbsX,
                };
                let addr = self.ea(mode);
                let m = self.rd(addr);
                let r = match op >> 5 {
                    0 => {
                        self.c = m & 0x80 != 0;
                        m << 1
                    }
                    1 => {
                        let r = (m << 1) | self.c as u8;
                        self.c = m & 0x80 != 0;
                        r
                    }
                    2 => {
                        self.c = m & 1 != 0;
                        m >> 1
                    }
                    3 => {
                        let r = (m >> 1) | (self.c as u8) << 7;
                        self.c = m & 1 != 0;
                        r
                    }
                    6 => m.wrapping_sub(1),
                    _ => m.wrapping_add(1),
                };
                self.wr(addr, r);
                self.set_zn(r);
                self.cycles += 3;
            }
            0x0A => {
                self.c = self.a & 0x80 != 0;
                self.a <<= 1;
                self.set_zn(self.a)
            }
            0x2A => {
                let r = (self.a << 1) | self.c as u8;
                self.c = self.a & 0x80 != 0;
                self.a = r;
                self.set_zn(r)
            }
            0x4A => {
                self.c = self.a & 1 != 0;
                self.a >>= 1;
                self.set_zn(self.a)
            }
            0x6A => {
                let r = (self.a >> 1) | (self.c as u8) << 7;
                self.c = self.a & 1 != 0;
                self.a = r;
                self.set_zn(r)
            }
            // ── loads / stores X, Y ──
            0xA2 | 0xA6 | 0xB6 | 0xAE | 0xBE => {
                let mode = match op {
                    0xA2 => Imm,
                    0xA6 => Zp,
                    0xB6 => ZpY,
                    0xAE => Abs,
                    _ => AbsY,
                };
                let a = self.ea(mode);
                self.x = self.rd(a);
                self.set_zn(self.x)
            }
            0xA0 | 0xA4 | 0xB4 | 0xAC | 0xBC => {
                let mode = match op {
                    0xA0 => Imm,
                    0xA4 => Zp,
                    0xB4 => ZpX,
                    0xAC => Abs,
                    _ => AbsX,
                };
                let a = self.ea(mode);
                self.y = self.rd(a);
                self.set_zn(self.y)
            }
            0x86 | 0x96 | 0x8E => {
                let mode = match op {
                    0x86 => Zp,
                    0x96 => ZpY,
                    _ => Abs,
                };
                let a = self.ea(mode);
                self.wr(a, self.x)
            }
            0x84 | 0x94 | 0x8C => {
                let mode = match op {
                    0x84 => Zp,
                    0x94 => ZpX,
                    _ => Abs,
                };
                let a = self.ea(mode);
                self.wr(a, self.y)
            }
            // ── compares X / Y, BIT ──
            0xE0 | 0xE4 | 0xEC | 0xC0 | 0xC4 | 0xCC => {
                let mode = match op & 0x0C {
                    0x00 => Imm,
                    0x04 => Zp,
                    _ => Abs,
                };
                let a = self.ea(mode);
                let m = self.rd(a);
                let r = if op >= 0xE0 { self.x } else { self.y };
                self.cmp(r, m)
            }
            0x24 | 0x2C => {
                let mode = if op == 0x24 { Zp } else { Abs };
                let a = self.ea(mode);
                let m = self.rd(a);
                self.z = self.a & m == 0;
                self.n = m & 0x80 != 0;
                self.v = m & 0x40 != 0;
            }
            // ── transfers / register inc-dec ──
            0xAA => {
                self.x = self.a;
                self.set_zn(self.x)
            }
            0x8A => {
                self.a = self.x;
                self.set_zn(self.a)
            }
            0xA8 => {
                self.y = self.a;
                self.set_zn(self.y)
            }
            0x98 => {
                self.a = self.y;
                self.set_zn(self.a)
            }
            0xBA => {
                self.x = self.sp;
                self.set_zn(self.x)
            }
            0x9A => self.sp = self.x,
            0xE8 => {
                self.x = self.x.wrapping_add(1);
                self.set_zn(self.x)
            }
            0xCA => {
                self.x = self.x.wrapping_sub(1);
                self.set_zn(self.x)
            }
            0xC8 => {
                self.y = self.y.wrapping_add(1);
                self.set_zn(self.y)
            }
            0x88 => {
                self.y = self.y.wrapping_sub(1);
                self.set_zn(self.y)
            }
            // ── flags ──
            0x18 => self.c = false,
            0x38 => self.c = true,
            0x58 => self.i = false,
            0x78 => self.i = true,
            0xB8 => self.v = false,
            0xD8 => self.d = false,
            0xF8 => self.d = true,
            0xEA => {}
            // ── stack ──
            0x48 => self.push(self.a),
            0x68 => {
                self.a = self.pop();
                self.set_zn(self.a)
            }
            0x08 => {
                let p = self.status(true);
                self.push(p)
            }
            0x28 => {
                let p = self.pop();
                self.set_status(p)
            }
            // ── branches ──
            0x10 => self.branch(!self.n),
            0x30 => self.branch(self.n),
            0x50 => self.branch(!self.v),
            0x70 => self.branch(self.v),
            0x90 => self.branch(!self.c),
            0xB0 => self.branch(self.c),
            0xD0 => self.branch(!self.z),
            0xF0 => self.branch(self.z),
            // ── jumps ──
            0x4C => {
                let t = self.fetch16();
                if t == 0xEA81 && self.in_irq > 0 {
                    // KERNAL end of IRQ: pull Y/X/A, RTI
                    self.in_irq -= 1;
                    self.y = self.pop();
                    self.x = self.pop();
                    self.a = self.pop();
                    let p = self.pop();
                    self.set_status(p);
                    let lo = self.pop();
                    let hi = self.pop();
                    self.pc = u16::from_le_bytes([lo, hi]);
                    return true;
                }
                if self.is_rom(t) {
                    // JMP into ROM behaves like a tail call: run the trap, then RTS.
                    self.rom_call(t);
                    if (0xFFC0..=0xFFCF).contains(&t) {
                        self.mem[0x90] = self.st; // the KERNAL's status byte, as LDA $90 reads it
                    }
                    return self.do_rts();
                }
                self.pc = t;
                self.cycles += 1;
            }
            0x6C => {
                let p = self.fetch16();
                // 6502 page-wrap bug
                let hi_addr = (p & 0xFF00) | (p.wrapping_add(1) & 0x00FF);
                self.pc = u16::from_le_bytes([self.rd(p), self.rd(hi_addr)]);
            }
            0x20 => {
                let t = self.fetch16();
                self.cycles += 4;
                if self.is_rom(t) {
                    self.rom_call(t);
                    if (0xFFC0..=0xFFCF).contains(&t) {
                        self.mem[0x90] = self.st; // the KERNAL's status byte, as LDA $90 reads it
                    }
                } else {
                    let ret = self.pc.wrapping_sub(1);
                    self.push((ret >> 8) as u8);
                    self.push(ret as u8);
                    self.pc = t;
                    self.call_depth += 1;
                }
            }
            0x60 => return self.do_rts(),
            0x40 => {
                let p = self.pop();
                self.set_status(p);
                let lo = self.pop();
                let hi = self.pop();
                self.pc = u16::from_le_bytes([lo, hi]);
            }
            _ => panic!(
                "unsupported/illegal opcode ${:02X} at ${:04X}",
                op,
                self.pc.wrapping_sub(1)
            ),
        }
        true
    }

    fn do_rts(&mut self) -> bool {
        self.cycles += 4;
        // an empty stack is the top level too (the program reset SP with TXS)
        if self.call_depth == 0 || self.sp == 0xFF {
            assert!(
                self.basic_visible(),
                "program returned to BASIC with the BASIC ROM banked out ($01 = ${:02X})",
                self.mem[1]
            );
            return false;
        }
        let lo = self.pop();
        let hi = self.pop();
        self.pc = u16::from_le_bytes([lo, hi]).wrapping_add(1);
        self.call_depth -= 1;
        true
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Imm,
    Zp,
    ZpX,
    ZpY,
    Abs,
    AbsX,
    AbsY,
    IndX,
    IndY,
}

/// A compiled + executed program, with helpers to read variables back.
pub struct Run {
    pub res: CompileResult,
    pub cpu: Cpu,
}

impl Run {
    pub fn var_zp(&self, name: &str) -> u8 {
        self.var_entry(name).zp_addr
    }
    fn var_entry(&self, name: &str) -> &ultimate_basic::compiler::VarEntry {
        self.res
            .map
            .variables
            .iter()
            .find(|v| v.name == name)
            .unwrap_or_else(|| panic!("no variable '{}'", name))
    }
    /// Address of a variable: zero page, or its RAM home when it was spilled.
    pub fn var_addr(&self, name: &str) -> u16 {
        self.var_entry(name).addr()
    }
    pub fn byte(&self, name: &str) -> u8 {
        self.cpu.mem[self.var_addr(name) as usize]
    }
    pub fn word(&self, name: &str) -> u16 {
        let a = self.var_addr(name) as usize;
        u16::from_le_bytes([self.cpu.mem[a], self.cpu.mem[a + 1]])
    }
    pub fn mem(&self, addr: u16) -> u8 {
        self.cpu.mem[addr as usize]
    }
    pub fn output(&self) -> String {
        self.cpu.output.iter().map(|&b| b as char).collect()
    }
    /// Size of the generated machine code in bytes (without PRG header).
    pub fn code_size(&self) -> usize {
        self.res.prg.len() - 2
    }
}

pub fn compile_src(src: &str) -> CompileResult {
    let res = compile(
        src,
        &CompileOptions {
            basic_stub: false,
            explicit: false,
            basic_print: false,
        },
    );
    assert!(
        res.errors.is_empty(),
        "compile errors: {:?}\n--- source ---\n{}",
        res.errors,
        src
    );
    res
}

pub fn run_src(src: &str) -> Run {
    run_src_budget(src, 5_000_000)
}

pub fn run_src_budget(src: &str, max_steps: u64) -> Run {
    let res = compile_src(src);
    let mut cpu = Cpu::new(&res.prg);
    cpu.run(max_steps);
    Run { res, cpu }
}

/// Run with keyboard input for `input` (each line ends with CR).
pub fn run_src_with_input(src: &str, lines: &[&str]) -> Run {
    let res = compile_src(src);
    let mut cpu = Cpu::new(&res.prg);
    for l in lines {
        cpu.input.extend(l.bytes());
        cpu.input.push_back(0x0D);
    }
    cpu.run(5_000_000);
    Run { res, cpu }
}

/// Machine code (without PRG header) of a snippet.
pub fn code_of(src: &str) -> Vec<u8> {
    compile_src(src).prg[2..].to_vec()
}

pub fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}
