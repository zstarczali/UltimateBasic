#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Literals
    Number(i16),
    StringLit(String),
    Ident(String),

    // Keywords
    Var,
    /// `let`: the parser turns it into `Var`
    Let,
    Dim, // `dim name as type` — BASIC-style typed declaration
    Sub,
    Fn,
    TypeKw,   // `type` — begin a struct-type definition block
    EndType,  // `endtype` — close a struct-type definition block
    Dot,      // `.` — struct field selector (arr[i].field)
    End,
    /// `end sub` / `end function`: the parser sees it as `End`, except that the
    /// body of such a routine knows its own end (a bare `end` there ends the
    /// program, as in QBasic).
    EndRoutine,
    /// `end if` / `end select` / `wend`: an `End` that closes a block (the
    /// parser sees `End`); a bare `end` is told apart from it in QBasic routines.
    EndBlock,
    /// Parser-only: a bare `end` alone on its line inside a QBasic routine.
    EndProgramMark,
    If,
    Then,
    Else,
    ElseIf, // QBasic `elseif`
    Do,     // QBasic `do … loop [until|while]`
    Loop,
    While,
    To,
    Step,
    Break,
    Print,
    Return,
    Call,
    Cls,
    Graphics,
    Display, // display on / display off — controls VIC DEN bit
    On,
    Off,
    Fast,
    Sys,
    Asm,
    StrToInt,
    NumStr,
    Color,
    Text,
    Border,
    Bg,
    Getch,
    Inkey,
    Waitkey, // waitkey() — CIA1 matrix scan, any key, works without CIA1 IRQ
    StrLen,  // len()
    Asc,     // asc()
    ReuDet,  // reudet() — inline REU detection, returns 0 or 1
    And,
    Or,
    Not,
    Bnot,  // bnot x — bitwise NOT: x XOR 255 (complement all bits)
    Clamp, // clamp(val, lo, hi) — clamp val to [lo, hi] range
    Xor,
    Shl,
    Shr,
    Wait,
    Delay,
    Raster,
    Sound,
    Sfx,   // sfx ch, freq, frames [, wave] — non-blocking SID effect
    Tune,  // tune [at addr] ... end — inline SID tracker tune (player + data)
    Org,   // org addr — continue the sub/fn code at addr (leaves a gap for data)
    Sprite,      // sprite id, x, y [, data_addr] / sprite on/off/color/multi
    SpriteHit,   // sprhit()   — $D01E sprite-sprite collision
    SpriteBgHit, // sprbghit() — $D01F sprite-background collision
    SpriteX,     // sprite_x(id) — read sprite X position ($D000 + id*2)
    SpriteY,     // sprite_y(id) — read sprite Y position ($D001 + id*2)
    BoxHit,      // box_hit(l1,t1,r1,b1,l2,t2,r2,b2) — software AABB collision
    SpriteFrame, // sprite_frame id, addr [, frame] — update sprite animation frame
    Map,         // map load/draw/set/color — character tile-map handling
    MapTile,     // map_tile(x,y) — read tile
    MapColor,    // map_color(x,y) — read map color
    Koala,       // koala load/show/hide — Koala Painter bitmap import
    Times,       // times N ... end — counted loop (N iterations), alias for loop N
    Sprdef,      // sprdef id ... end — align+embed sprite data, init $07F8+id
    Gosub,       // gosub label — JSR to a label (complement to 'return')
    Chardef,     // chardef id ... end — inline 8-byte charset definition (VIC char data)
    Charset,     // charset addr — set charset RAM base address (default $3800)
    Mplot,       // mplot x, y, color — multicolor bitmap pixel (2-bit color, 160×200)
    MLine,       // mline x1, y1, x2, y2, color — multicolor bitmap line
    MRect,       // mrect x1, y1, x2, y2, color — multicolor bitmap rectangle outline
    MCircle,     // mcircle x, y, radius, color — multicolor bitmap circle
    Music,       // music play/stop/pause/resume — SID music control via CIA1 timer IRQ
    Play,        // play — sub-keyword for music play [song]
    Stop,        // stop — sub-keyword for music stop
    Pause,       // pause — sub-keyword for music pause
    Resume,      // resume — sub-keyword for music resume
    OnErr,       // onerr goto label — where a failed disk command continues
    StrFn(String), // left$ / right$ / mid$
    StrN,        // str$(n) — convert 8-bit integer to 3-digit decimal string pointer
    Int,
    Str,
    Float,
    /// Decimal literal: Q8.8 value (e.g. 3.5 → 0x0380), exact value, and
    /// whether only floating point can hold it (`1E6`, `300.5`, `70000`).
    FixedLit(u16, f64, bool),
    /// `^` (power)
    Caret,
    Const,
    Label,
    Goto,
    Poke,
    Peek,
    Rnd,
    Abs,
    Min,
    Max,
    Sgn,
    Word,
    Array,
    ArrayWord,
    For,
    Next,
    Chr,
    Plot,
    Circle,
    Circle4, // circle4 x, y, r — midpoint circle in 80×50 block-pixel mode
    Gcls,
    Bye,
    Joy,
    MouseX,   // mouse_x()  — SID $D419 POT X (8-bit accumulated)
    MouseXHi, // mouse_x_hi() — MSB of 9-bit X position
    MouseY,   // mouse_y()  — SID $D41A POT Y
    MouseBtn, // mouse_btn() — CIA1 $DC00 fire+up bits, bit0=left, bit1=right
    Paint,    // paint x, y — 4-connected flood fill
    Line,
    Sin,
    Cos,
    Hex,
    Bin,
    Reu,
    Stash,
    Fetch,
    Multi,
    Flip,   // flip — swap double-buffer front/back
    Block,  // block pixel mode keyword
    Plot4,  // plot4 — 4×4 block pixel set/erase
    Sid,    // load sid "file.sid" — embed SID music; also: sid volume / sid stop
    Volume, // volume — used in sid volume N
    At,     // at — used in print at x, y, ...
    Incbin,
    Include,
    Data,
    Read,
    Load,
    Chain, // chain "FILE" [, device] — load and RUN another program (new in 1.5.9)
    Input,
    Fill,
    Memcopy,
    DrawMem,
    Irq,
    IrqExit, // irq_exit — emits JMP $EA81 (proper IRQ handler exit, replaces asm { JMP $EA81 })
    Save,
    Cursor,
    Repeat,
    Until,
    Erase,
    Expand,
    Priority,
    Mod,
    Peek16,                   // peek16(addr) — 16-bit memory read (lo at addr, hi at addr+1)
    Poke16,                   // poke16 addr, val — 16-bit memory write
    Open,                     // open channel, device, secondary [, "filename"]
    Close,                    // close channel — CLOSE ($FFC3)
    PrintHash,                // print# channel, ... — CHKOUT + CHROUT + CLRCHN
    AsmSource(String, usize), // asm { ... } — raw source + number of embedded newlines
    Inc,                      // inc var — INC zp
    Dec,                      // dec var — DEC zp
    Screen,                   // screen col, row, char [, color] — direct screen/color RAM poke
    Spc,                      // spc(n) — in print: print n spaces
    Semicolon, // ';' — statement separator (comments use # or rem; asm comments use ; inside asm blocks)
    Tab,       // tab(n) — in print: move cursor to column n
    Continue,  // continue — jump to next loop iteration
    Select,    // select expr / case val: / else: / end — multi-way branch
    Case,      // case val: — branch in select
    Val,       // val(s) — runtime string→int conversion (PETSCII decimal string)
    Nmi,       // nmi handler — NMI vector setup ($0318/$0319)
    NmiExit,   // nmi_exit — JMP $FE47 (proper NMI handler exit)
    CiaTimer,  // cia_timer period, handler — CIA1 timer A IRQ setup
    Scroll,    // scroll x n / scroll y n — fine scroll ($D016/$D011 bits 0-2)
    Speed,     // speed N / speed max / speed off — U64 CPU speed ($D031 bits 0-3)
    Badlines,  // badlines on / badlines off  — U64 badline timing ($D031 bit 7)
    Palette,   // palette "f.vpl" / palette i, $RRGGBB / palette i, r, g, b / palette reset — U64 palette (UCI)
    Turbo,     // turbo() — 1 if U64 turbo is active (bits 0-3 of $D031 != 0), else 0
    Lowercase, // lowercase — switch VIC-II to lowercase/uppercase charset (CHR$(14))
    Uppercase, // uppercase — switch VIC-II to uppercase/graphics charset (CHR$(142))
    Rect,      // rect x1,y1,x2,y2 — draw a rectangle outline in bitmap mode

    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    PlusEq,  // +=
    MinusEq, // -=
    MulEq,   // *=
    DivEq,   // /=
    Eq,
    NotEq,
    Lt,
    Gt,
    LtEq,
    GtEq,
    Assign,

    // Address / hex literal
    Addr(u16),

    // Punctuation
    Colon,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
    LBrace,
    RBrace,
    Newline,
    Eof,
}

pub struct Lexer {
    input: Vec<char>,
    pos: usize,
    line: usize,
    errors: Vec<String>,
}

impl Lexer {
    pub fn new(src: &str) -> Self {
        Self {
            input: src.chars().collect(),
            pos: 0,
            line: 1,
            errors: vec![],
        }
    }

    pub fn errors(&self) -> &[String] {
        &self.errors
    }

    fn peek(&self) -> Option<char> {
        self.input.get(self.pos).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let c = self.input.get(self.pos).copied();
        self.pos += 1;
        c
    }

    fn skip_spaces(&mut self) {
        while matches!(self.peek(), Some(' ') | Some('\t') | Some('\r')) {
            self.advance();
        }
    }

    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = vec![];
        // the source spelling of each identifier / keyword token (`soft_words`)
        let mut words: Vec<Option<String>> = vec![];
        loop {
            self.skip_spaces();
            words.resize(tokens.len(), None);
            match self.peek() {
                None => {
                    tokens.push(Token::Eof);
                    break;
                }
                Some('\n') => {
                    self.advance();
                    tokens.push(Token::Newline);
                    self.line += 1;
                }
                // `#` and QBasic `'` start a comment to the end of the line
                Some('#') | Some('\'') => {
                    while !matches!(self.peek(), None | Some('\n')) {
                        self.advance();
                    }
                }
                Some(';') => {
                    self.advance(); // consume ';'
                    tokens.push(Token::Semicolon); // always a statement separator (like ':')
                }
                Some('"') => tokens.push(self.read_string()),
                Some('$') => tokens.push(self.read_hex()),
                Some('{') => {
                    self.advance();
                    tokens.push(Token::LBrace);
                }
                Some('}') => {
                    self.advance();
                    tokens.push(Token::RBrace);
                }
                Some(c) if c.is_ascii_digit() => tokens.push(self.read_number()),
                Some('.') if matches!(self.input.get(self.pos + 1), Some(c) if c.is_ascii_digit()) => {
                    tokens.push(self.read_number())
                }
                Some('^') => {
                    self.advance();
                    tokens.push(Token::Caret);
                }
                // `%01010101` binary literal (sprdef / chardef rows)
                Some('%') if matches!(self.input.get(self.pos + 1), Some('0') | Some('1')) => {
                    self.advance();
                    let mut v: u32 = 0;
                    while let Some(c @ ('0' | '1')) = self.peek() {
                        self.advance();
                        v = (v << 1 | (c == '1') as u32) & 0xFFFF;
                    }
                    tokens.push(if v > 0x7FFF { Token::Addr(v as u16) } else { Token::Number(v as i16) });
                }
                Some(c) if c.is_alphabetic() || c == '_' => {
                    let from = self.pos;
                    let token = self.read_ident();
                    if !matches!(token, Token::Newline | Token::AsmSource(..)) {
                        let to = self.pos.min(self.input.len());
                        words.push(Some(self.input[from..to].iter().collect::<String>().to_ascii_lowercase()));
                    }
                    tokens.push(token);
                }
                // `?` is PRINT, as in every BASIC
                Some('?') => {
                    self.advance();
                    tokens.push(Token::Print);
                }
                Some('+') => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token::PlusEq);
                    } else {
                        tokens.push(Token::Plus);
                    }
                }
                Some('-') => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token::MinusEq);
                    } else {
                        tokens.push(Token::Minus);
                    }
                }
                Some('*') => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token::MulEq);
                    } else {
                        tokens.push(Token::Star);
                    }
                }
                Some('/') => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token::DivEq);
                    } else {
                        tokens.push(Token::Slash);
                    }
                }
                Some('=') => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token::Eq);
                    } else {
                        tokens.push(Token::Assign);
                    }
                }
                Some('!') => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token::NotEq);
                    } else {
                        tokens.push(Token::Not);
                    }
                }
                Some('&') => {
                    self.advance();
                    if self.peek() == Some('&') {
                        self.advance();
                        tokens.push(Token::And);
                    } else if matches!(self.peek(), Some('h' | 'H' | 'b' | 'B')) {
                        // `&HFF`, `&B1010`
                        let radix = if matches!(self.advance(), Some('h' | 'H')) { 16 } else { 2 };
                        tokens.push(self.read_radix(radix, "&"));
                    } else {
                        self.errors.push(format!("line {}: '&' is not an operator (use 'and')", self.line));
                    }
                }
                Some('|') => {
                    self.advance();
                    if self.peek() == Some('|') {
                        self.advance();
                        tokens.push(Token::Or);
                    } else {
                        self.errors.push(format!("line {}: '|' is not an operator (use 'or')", self.line));
                    }
                }
                Some('<') => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token::LtEq);
                    } else if self.peek() == Some('>') {
                        self.advance();
                        tokens.push(Token::NotEq); // BASIC `<>`
                    } else {
                        tokens.push(Token::Lt);
                    }
                }
                Some('>') => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token::GtEq);
                    } else {
                        tokens.push(Token::Gt);
                    }
                }
                Some('[') => {
                    self.advance();
                    tokens.push(Token::LBracket);
                }
                Some(']') => {
                    self.advance();
                    tokens.push(Token::RBracket);
                }
                Some('(') => {
                    self.advance();
                    tokens.push(Token::LParen);
                }
                Some(')') => {
                    self.advance();
                    tokens.push(Token::RParen);
                }
                Some(',') => {
                    self.advance();
                    tokens.push(Token::Comma);
                }
                Some(':') => {
                    self.advance();
                    tokens.push(Token::Colon);
                }
                Some('.') => {
                    // `.` is only produced as its own token here when it does not
                    // start a numeric fractional part; `read_number` handles the
                    // `<digits>.<digits>` case for FixedLit literals.
                    self.advance();
                    tokens.push(Token::Dot);
                }
                Some(c) => {
                    self.advance();
                    self.errors
                        .push(format!("line {}: unknown character '{c}'", self.line));
                }
            }
        }
        words.resize(tokens.len(), None);
        super::soft_words::soften(&mut tokens, &words);
        normalize_basic_block_words(tokens)
    }

    fn read_string(&mut self) -> Token {
        self.advance(); // skip "
        let mut s = String::new();
        while let Some(c) = self.peek() {
            if c == '"' {
                self.advance();
                return Token::StringLit(s);
            }
            if c == '\n' || c == '\r' {
                break;
            }
            s.push(c);
            self.advance();
        }
        self.errors.push(format!("line {}: a string without its closing '\"'", self.line));
        Token::StringLit(s)
    }

    fn read_number(&mut self) -> Token {
        // `0xFF`
        if self.peek() == Some('0') && matches!(self.input.get(self.pos + 1), Some('x' | 'X')) {
            self.advance();
            self.advance();
            return self.read_radix(16, "0x");
        }
        let mut s = String::new();
        while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
            s.push(self.advance().unwrap());
        }
        let mut frac_s = String::new();
        let mut is_frac = false;
        // fractional part (`3.5`, `.5`)
        if self.peek() == Some('.')
            && matches!(self.input.get(self.pos + 1), Some(c) if c.is_ascii_digit())
        {
            self.advance(); // consume '.'
            is_frac = true;
            while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                frac_s.push(self.advance().unwrap());
            }
        }
        // exponent (`1E6`, `2.5e-3`) — floating point only
        let mut exp: Option<i32> = None;
        if matches!(self.peek(), Some('e') | Some('E')) {
            let n1 = self.input.get(self.pos + 1).copied();
            let n2 = self.input.get(self.pos + 2).copied();
            let digit_at = match n1 {
                Some(c) if c.is_ascii_digit() => Some(1),
                Some('+') | Some('-') if matches!(n2, Some(c) if c.is_ascii_digit()) => Some(2),
                _ => None,
            };
            if let Some(skip) = digit_at {
                self.advance(); // e
                let neg = skip == 2 && self.advance() == Some('-');
                let mut es = String::new();
                while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                    es.push(self.advance().unwrap());
                }
                let e: i32 = es.parse().unwrap_or(99);
                exp = Some(if neg { -e } else { e });
            }
        }
        if !is_frac && exp.is_none() {
            let val: u64 = s.parse().unwrap_or(u64::MAX);
            if val > 0xFFFF {
                // only floating point can hold it
                return Token::FixedLit(0xFFFF, val as f64, true);
            }
            return if val > 0x7FFF {
                Token::Addr(val as u16)
            } else {
                Token::Number(val as i16)
            };
        }
        let text = format!(
            "{}.{}e{}",
            if s.is_empty() { "0" } else { &s },
            if frac_s.is_empty() { "0" } else { &frac_s },
            exp.unwrap_or(0)
        );
        let v: f64 = text.parse().unwrap_or(0.0);
        let int_part: u64 = s.parse().unwrap_or(0);
        // Q8.8 (hi = integer part, lo = round(fraction × 256))
        let frac_val: f64 = format!("0.{}", if frac_s.is_empty() { "0" } else { &frac_s })
            .parse()
            .unwrap_or(0.0);
        let frac_byte = (frac_val * 256.0).round() as u64;
        let q88 = ((int_part & 0xFF) << 8) | (frac_byte & 0xFF);
        let real_only = exp.is_some() || int_part > 255;
        Token::FixedLit(q88 as u16, v, real_only)
    }

    fn read_hex(&mut self) -> Token {
        self.advance(); // skip '$'
        self.read_radix(16, "$")
    }

    /// Digits of a hexadecimal / binary literal after its prefix.
    fn read_radix(&mut self, radix: u32, prefix: &str) -> Token {
        let mut s = String::new();
        while matches!(self.peek(), Some(c) if c.is_digit(radix)) {
            s.push(self.advance().unwrap());
        }
        if s.is_empty() {
            let kind = if radix == 16 { "hexadecimal" } else { "binary" };
            self.errors.push(format!("line {}: expected {kind} digits after '{prefix}'", self.line));
            return Token::Number(0);
        }
        let wide = u64::from_str_radix(&s, radix).unwrap_or(u64::MAX);
        if wide > 0xFFFF {
            // like a decimal literal: only floating point (or `palette`'s $RRGGBB) can hold it
            return Token::FixedLit(0xFFFF, wide as f64, true);
        }
        let val = wide as u16;
        if val > 0x7FFF {
            Token::Addr(val)
        } else {
            Token::Number(val as i16)
        }
    }

    fn read_ident(&mut self) -> Token {
        let mut s = String::new();
        while matches!(self.peek(), Some(c) if c.is_alphanumeric() || c == '_') {
            s.push(self.advance().unwrap());
        }
        // Lowercase for case-insensitive keyword matching; also used for identifiers
        let sl = s.to_ascii_lowercase();
        // Special: "chr$" — BASIC-style char-by-code function
        if sl == "chr" && self.peek() == Some('$') {
            self.advance();
            return Token::Chr;
        }
        // Special: "str$" — integer to string conversion
        if sl == "str" && self.peek() == Some('$') {
            self.advance();
            return Token::StrN;
        }
        // left$ / right$ / mid$ — string functions (parsed as built-in calls)
        if matches!(sl.as_str(), "left" | "right" | "mid") && self.peek() == Some('$') {
            self.advance();
            return Token::StrFn(format!("{}$", sl));
        }
        // `name$`: a string name, as in every BASIC (`$` before a digit starts a hex number)
        if self.peek() == Some('$') && !matches!(self.input.get(self.pos + 1), Some(c) if c.is_alphanumeric() || *c == '_') {
            self.advance();
            return Token::Ident(format!("{sl}$"));
        }
        match sl.as_str() {
            "print" => {
                // print# (file print) — consume '#' immediately following with no space
                if self.peek() == Some('#') {
                    self.advance();
                    return Token::PrintHash;
                }
                Token::Print
            }
            "var" => Token::Var,
            "let" => Token::Let, // `var`, or an assignment when the variable exists (`scopes.rs`)
            "dim" => Token::Dim,
            "sub" => Token::Sub,
            "fn" => Token::Fn,
            "function" => Token::Fn, // QBasic spelling
            "type" => Token::TypeKw,
            "endtype" => Token::EndType,
            "end" => Token::End,
            "if" => Token::If,
            "then" => Token::Then,
            "else" => Token::Else,
            "elseif" => Token::ElseIf,
            "do" => Token::Do,
            "wend" => Token::EndBlock, // QBasic `while … wend` = `while … end`
            "endif" | "endselect" | "endwhile" => Token::EndBlock,
            "endsub" | "endfn" | "endfunction" => Token::EndRoutine,
            "loop" => Token::Loop,
            "while" => Token::While,
            "to" => Token::To,
            "step" => Token::Step,
            "break" => Token::Break,
            "continue" => Token::Continue,
            "select" => Token::Select,
            "case" => Token::Case,
            "val" => Token::Val,
            "nmi" => Token::Nmi,
            "nmi_exit" => Token::NmiExit,
            "cia_timer" => Token::CiaTimer,
            "scroll" => Token::Scroll,
            "speed" => Token::Speed,
            "badlines" => Token::Badlines,
            "palette" => Token::Palette,
            "turbo" => Token::Turbo,
            "lowercase" => Token::Lowercase,
            "uppercase" => Token::Uppercase,
            "rect" => Token::Rect,
            // "print" is handled above in the match (before the string match block)
            "return" => Token::Return,
            "call" => Token::Call,
            "cls" => Token::Cls,
            "graphics" => Token::Graphics,
            "display" => Token::Display,
            "on" => Token::On,
            "off" => Token::Off,
            "fast" => Token::Fast,
            "sys" => Token::Sys,
            "asm" => {
                // asm { ... } — capture block source verbatim for the inline assembler
                while matches!(self.peek(), Some(' ') | Some('\t')) {
                    self.advance();
                }
                if self.peek() == Some('{') {
                    self.advance(); // consume '{'
                    let mut src = String::new();
                    // braces opened inside the current comment: `; the { … } form`
                    let mut comment: Option<usize> = None;
                    loop {
                        match (self.peek(), comment) {
                            (Some('\n'), _) => comment = None,
                            (Some(';'), None) => comment = Some(0),
                            (Some('/'), None) if self.input.get(self.pos + 1) == Some(&'/') => comment = Some(0),
                            (Some('{'), Some(n)) => comment = Some(n + 1),
                            (Some('}'), Some(n)) if n > 0 => {
                                comment = Some(n - 1);
                                src.push('}');
                                self.advance();
                                continue;
                            }
                            _ => {}
                        }
                        match self.peek() {
                            None => {
                                self.errors.push(format!("line {}: 'asm {{' without '}}'", self.line));
                                break;
                            }
                            Some('}') => {
                                self.advance();
                                break;
                            }
                            Some(c) => {
                                src.push(c);
                                self.advance();
                            }
                        }
                    }
                    let nl_count = src.chars().filter(|&c| c == '\n').count();
                    self.line += nl_count; // keep lexer line counter accurate
                    Token::AsmSource(src, nl_count)
                } else {
                    Token::Asm // fall through: asm $EA, $EA raw-byte form
                }
            }
            "str_to_int" => Token::StrToInt,
            "numstr" => Token::NumStr,
            "color" => Token::Color,
            "text" => Token::Text,
            "border" => Token::Border,
            "bg" => Token::Bg,
            "getch" => Token::Getch,
            "inkey" => Token::Inkey,
            "waitkey" => Token::Waitkey,
            "len" => Token::StrLen,
            "asc" => Token::Asc,
            "reudet" | "reu_present" => Token::ReuDet,
            "and" => Token::And,
            "or" => Token::Or,
            "not" => Token::Not,
            "bnot" => Token::Bnot,
            "clamp" => Token::Clamp,
            "xor" => Token::Xor,
            "shl" => Token::Shl,
            "shr" => Token::Shr,
            "wait" => Token::Wait,
            "delay" => Token::Delay,
            "raster" => Token::Raster,
            "sound" => Token::Sound,
            "sfx" => Token::Sfx,
            "tune" => Token::Tune,
            "org" => Token::Org,
            "int" => Token::Int,
            "string" => Token::Str,
            "float" => Token::Float,
            "const" => Token::Const,
            "label" => Token::Label,
            "goto" => Token::Goto,
            "poke" => Token::Poke,
            "peek" => Token::Peek,
            "rnd" => Token::Rnd,
            "abs" => Token::Abs,
            "min" => Token::Min,
            "max" => Token::Max,
            "sgn" => Token::Sgn,
            "word" => Token::Word,
            "array" => Token::Array,
            "array_word" => Token::ArrayWord,
            "for" => Token::For,
            "next" => Token::Next,
            "plot" => Token::Plot,
            "circle" => Token::Circle,
            "circle4" => Token::Circle4,
            "gcls" => Token::Gcls,
            "bye" => Token::Bye,
            "joy" => Token::Joy,
            "mouse_x" => Token::MouseX,
            "mouse_x_hi" => Token::MouseXHi,
            "mouse_y" => Token::MouseY,
            "mouse_btn" => Token::MouseBtn,
            "paint" => Token::Paint,
            "line" => Token::Line,
            "sin" => Token::Sin,
            "cos" => Token::Cos,
            "hex" => Token::Hex,
            "bin" => Token::Bin,
            "reu" => Token::Reu,
            "stash" => Token::Stash,
            "fetch" => Token::Fetch,
            "multi" => Token::Multi,
            "flip" => Token::Flip,
            "block" => Token::Block,
            "plot4" => Token::Plot4,
            "exit" => Token::Bye,
            "incbin" => Token::Incbin,
            "include" => Token::Include,
            "data" => Token::Data,
            "read" => Token::Read,
            "load" => Token::Load,
            "chain" => Token::Chain,
            "sid" => Token::Sid,
            "input" => Token::Input,
            "fill" => Token::Fill,
            "memcopy" => Token::Memcopy,
            "drawmem" => Token::DrawMem,
            "irq" => Token::Irq,
            "irq_exit" => Token::IrqExit,
            "save" => Token::Save,
            "volume" => Token::Volume,
            "at" => Token::At,
            "cursor" => Token::Cursor,
            "repeat" => Token::Repeat,
            "until" => Token::Until,
            "erase" => Token::Erase,
            "expand" => Token::Expand,
            "priority" => Token::Priority,
            "mod" => Token::Mod,
            "peek16" => Token::Peek16,
            "poke16" => Token::Poke16,
            "open" => Token::Open,
            "close" => Token::Close,
            "sprite" => Token::Sprite,
            "sprhit" | "sprite_hit" => Token::SpriteHit, // (the manual's names, too)
            "sprbghit" | "sprite_bg_hit" => Token::SpriteBgHit,
            "sprite_x" => Token::SpriteX,
            "sprite_y" => Token::SpriteY,
            "box_hit" => Token::BoxHit,
            "sprite_frame" => Token::SpriteFrame,
            "map" => Token::Map,
            "map_tile" => Token::MapTile,
            "map_color" => Token::MapColor,
            "koala" => Token::Koala,
            "times" => Token::Times,
            "sprdef" => Token::Sprdef,
            "gosub" => Token::Gosub,
            "chardef" => Token::Chardef,
            "charset" => Token::Charset,
            "mplot" => Token::Mplot,
            "mline" => Token::MLine,
            "mrect" => Token::MRect,
            "mcircle" => Token::MCircle,
            "music" => Token::Music,
            "play" => Token::Play,
            "stop" => Token::Stop,
            "pause" => Token::Pause,
            "resume" => Token::Resume,
            "onerr" => Token::OnErr,
            "inc" => Token::Inc,
            "dec" => Token::Dec,
            "screen" => Token::Screen,
            "spc" => Token::Spc,
            "tab" => Token::Tab,
            "rem" => {
                while !matches!(self.peek(), None | Some('\n')) {
                    self.advance();
                }
                if self.peek() == Some('\n') {
                    self.advance();
                    self.line += 1;
                }
                Token::Newline
            }
            _ => Token::Ident(sl),
        }
    }
}

/// QBasic-style two-word block keywords:
/// - `end sub` / `end function` / `end if` / `end select` → plain `end`
///   (the word after `end` is dropped, every block already closes on `end`)
/// - `end while` / `end for` / `end loop` (closing the statement) → `end`
/// - `exit sub` / `exit function` → `return` (`exit` alone is still `bye`)
/// - `exit do` / `exit for` / `exit while` → `break`
fn normalize_basic_block_words(tokens: Vec<Token>) -> Vec<Token> {
    let mut out: Vec<Token> = Vec::with_capacity(tokens.len());
    let mut tokens = tokens.into_iter().peekable();
    while let Some(t) = tokens.next() {
        let ends_stmt = matches!(tokens.peek(), None | Some(Token::Newline | Token::Colon | Token::Eof));
        match (out.last(), &t) {
            (Some(Token::End), Token::Sub | Token::Fn) => {
                *out.last_mut().unwrap() = Token::EndRoutine;
                continue;
            }
            (Some(Token::End), Token::TypeKw) => {
                *out.last_mut().unwrap() = Token::EndType;
                continue;
            }
            (Some(Token::End), Token::While | Token::For | Token::Loop) if ends_stmt => {
                *out.last_mut().unwrap() = Token::EndBlock;
                continue;
            }
            (Some(Token::End), Token::If | Token::Select) => {
                *out.last_mut().unwrap() = Token::EndBlock;
                continue;
            }
            (Some(Token::Bye), Token::Sub | Token::Fn) => {
                *out.last_mut().unwrap() = Token::Return;
                continue;
            }
            // `exit do` / `exit for` / `exit while` → `break`
            (Some(Token::Bye), Token::Do | Token::For | Token::While) => {
                *out.last_mut().unwrap() = Token::Break;
                continue;
            }
            _ => out.push(t),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokenize(src: &str) -> Vec<Token> {
        Lexer::new(src).tokenize()
    }

    // ── Operators ────────────────────────────────────────────────────────

    #[test]
    fn plus() {
        assert_eq!(tokenize("+"), vec![Token::Plus, Token::Eof]);
    }
    #[test]
    fn minus() {
        assert_eq!(tokenize("-"), vec![Token::Minus, Token::Eof]);
    }
    #[test]
    fn star() {
        assert_eq!(tokenize("*"), vec![Token::Star, Token::Eof]);
    }
    #[test]
    fn slash() {
        assert_eq!(tokenize("/"), vec![Token::Slash, Token::Eof]);
    }
    #[test]
    fn eq() {
        assert_eq!(tokenize("=="), vec![Token::Eq, Token::Eof]);
    }
    #[test]
    fn not_eq() {
        assert_eq!(tokenize("!="), vec![Token::NotEq, Token::Eof]);
    }
    #[test]
    fn lt() {
        assert_eq!(tokenize("<"), vec![Token::Lt, Token::Eof]);
    }
    #[test]
    fn gt() {
        assert_eq!(tokenize(">"), vec![Token::Gt, Token::Eof]);
    }
    #[test]
    fn lt_eq() {
        assert_eq!(tokenize("<="), vec![Token::LtEq, Token::Eof]);
    }
    #[test]
    fn gt_eq() {
        assert_eq!(tokenize(">="), vec![Token::GtEq, Token::Eof]);
    }
    #[test]
    fn assign() {
        assert_eq!(tokenize("="), vec![Token::Assign, Token::Eof]);
    }
    #[test]
    fn and_op() {
        assert_eq!(tokenize("&&"), vec![Token::And, Token::Eof]);
    }
    #[test]
    fn or_op() {
        assert_eq!(tokenize("||"), vec![Token::Or, Token::Eof]);
    }
    #[test]
    fn not_op() {
        assert_eq!(tokenize("!"), vec![Token::Not, Token::Eof]);
    }

    // ── Punctuation ──────────────────────────────────────────────────────

    #[test]
    fn colon() {
        assert_eq!(tokenize(":"), vec![Token::Colon, Token::Eof]);
    }
    #[test]
    fn lparen() {
        assert_eq!(tokenize("("), vec![Token::LParen, Token::Eof]);
    }
    #[test]
    fn rparen() {
        assert_eq!(tokenize(")"), vec![Token::RParen, Token::Eof]);
    }
    #[test]
    fn comma() {
        assert_eq!(tokenize(","), vec![Token::Comma, Token::Eof]);
    }
    #[test]
    fn lbrace() {
        assert_eq!(tokenize("{"), vec![Token::LBrace, Token::Eof]);
    }
    #[test]
    fn rbrace() {
        assert_eq!(tokenize("}"), vec![Token::RBrace, Token::Eof]);
    }

    // ── Keywords ─────────────────────────────────────────────────────────

    #[test]
    fn kw_var() {
        assert_eq!(tokenize("var")[0], Token::Var);
        assert_eq!(tokenize("LET")[0], Token::Let);
        assert_eq!(tokenize("DIM")[0], Token::Dim);
        assert_eq!(tokenize("FUNCTION")[0], Token::Fn);
        assert_eq!(tokenize("end sub"), vec![Token::EndRoutine, Token::Eof]);
        assert_eq!(tokenize("END FUNCTION"), vec![Token::EndRoutine, Token::Eof]);
        assert_eq!(tokenize("end if"), vec![Token::EndBlock, Token::Eof]);
        assert_eq!(tokenize("wend"), vec![Token::EndBlock, Token::Eof]);
        assert_eq!(tokenize("exit sub"), vec![Token::Return, Token::Eof]);
        assert_eq!(tokenize("exit function"), vec![Token::Return, Token::Eof]);
        assert_eq!(tokenize("exit")[0], Token::Bye);
        assert_eq!(tokenize("exit do"), vec![Token::Break, Token::Eof]);
        assert_eq!(tokenize("exit for"), vec![Token::Break, Token::Eof]);
        assert_eq!(tokenize("a <> b")[1], Token::NotEq);
        assert_eq!(tokenize("wend")[0], Token::EndBlock);
        assert_eq!(tokenize("elseif")[0], Token::ElseIf);
        assert_eq!(tokenize("x = 1 ' comment"), tokenize("x = 1"));
        // `as` and BASIC type names stay identifiers (context keywords)
        assert_eq!(tokenize("as")[0], Token::Ident("as".into()));
        assert_eq!(tokenize("INTEGER")[0], Token::Ident("integer".into()));
    }
    #[test]
    fn kw_sub() {
        assert_eq!(tokenize("sub")[0], Token::Sub);
    }
    #[test]
    fn kw_end() {
        assert_eq!(tokenize("end")[0], Token::End);
    }
    #[test]
    fn kw_if() {
        assert_eq!(tokenize("if")[0], Token::If);
    }
    #[test]
    fn kw_then() {
        assert_eq!(tokenize("then")[0], Token::Then);
    }
    #[test]
    fn kw_else() {
        assert_eq!(tokenize("else")[0], Token::Else);
    }
    #[test]
    fn kw_loop() {
        assert_eq!(tokenize("loop")[0], Token::Loop);
    }
    #[test]
    fn kw_while() {
        assert_eq!(tokenize("while")[0], Token::While);
    }
    #[test]
    fn kw_to() {
        assert_eq!(tokenize("to")[0], Token::To);
    }
    #[test]
    fn kw_step() {
        assert_eq!(tokenize("step")[0], Token::Step);
    }
    #[test]
    fn kw_break() {
        assert_eq!(tokenize("break")[0], Token::Break);
    }
    #[test]
    fn kw_print() {
        assert_eq!(tokenize("print")[0], Token::Print);
    }
    #[test]
    fn kw_return() {
        assert_eq!(tokenize("return")[0], Token::Return);
    }
    #[test]
    fn kw_call() {
        assert_eq!(tokenize("call")[0], Token::Call);
    }
    #[test]
    fn kw_cls() {
        assert_eq!(tokenize("cls")[0], Token::Cls);
    }
    #[test]
    fn kw_sys() {
        assert_eq!(tokenize("sys")[0], Token::Sys);
    }
    #[test]
    fn kw_asm() {
        assert_eq!(tokenize("asm")[0], Token::Asm);
    }
    #[test]
    fn kw_color() {
        assert_eq!(tokenize("color")[0], Token::Color);
    }
    #[test]
    fn kw_text() {
        assert_eq!(tokenize("text")[0], Token::Text);
    }
    #[test]
    fn kw_border() {
        assert_eq!(tokenize("border")[0], Token::Border);
    }
    #[test]
    fn kw_bg() {
        assert_eq!(tokenize("bg")[0], Token::Bg);
    }
    #[test]
    fn kw_getch() {
        assert_eq!(tokenize("getch")[0], Token::Getch);
    }
    #[test]
    fn kw_and() {
        assert_eq!(tokenize("and")[0], Token::And);
    }
    #[test]
    fn kw_or() {
        assert_eq!(tokenize("or")[0], Token::Or);
    }
    #[test]
    fn kw_not() {
        assert_eq!(tokenize("not")[0], Token::Not);
    }
    #[test]
    fn kw_int() {
        assert_eq!(tokenize("int")[0], Token::Int);
    }
    #[test]
    fn kw_string() {
        assert_eq!(tokenize("string")[0], Token::Str);
    }
    #[test]
    fn kw_float() {
        assert_eq!(tokenize("float")[0], Token::Float);
    }
    #[test]
    fn kw_speed() {
        assert_eq!(tokenize("speed")[0], Token::Speed);
    }
    #[test]
    fn kw_badlines() {
        assert_eq!(tokenize("badlines")[0], Token::Badlines);
        assert_eq!(tokenize("palette")[0], Token::Palette);
        assert_eq!(tokenize("$3050C0")[0], Token::FixedLit(0xFFFF, 3166400.0, true));
    }
    #[test]
    fn kw_turbo() {
        assert_eq!(tokenize("turbo")[0], Token::Turbo);
    }
    #[test]
    fn kw_graphics() {
        assert_eq!(tokenize("graphics")[0], Token::Graphics);
    }
    #[test]
    fn kw_on() {
        assert_eq!(tokenize("on")[0], Token::On);
    }
    #[test]
    fn kw_off() {
        assert_eq!(tokenize("off")[0], Token::Off);
    }
    #[test]
    fn kw_fast() {
        assert_eq!(tokenize("fast")[0], Token::Fast);
    }
    #[test]
    fn kw_str_to_int() {
        assert_eq!(tokenize("str_to_int")[0], Token::StrToInt);
    }
    #[test]
    fn kw_numstr() {
        assert_eq!(tokenize("numstr")[0], Token::NumStr);
    }
    #[test]
    fn kw_const() {
        assert_eq!(tokenize("const")[0], Token::Const);
    }
    #[test]
    fn kw_label() {
        assert_eq!(tokenize("label")[0], Token::Label);
    }
    #[test]
    fn kw_goto() {
        assert_eq!(tokenize("goto")[0], Token::Goto);
    }
    #[test]
    fn kw_poke() {
        assert_eq!(tokenize("poke")[0], Token::Poke);
    }
    #[test]
    fn kw_peek() {
        assert_eq!(tokenize("peek")[0], Token::Peek);
    }
    #[test]
    fn kw_rnd() {
        assert_eq!(tokenize("rnd")[0], Token::Rnd);
    }
    #[test]
    fn kw_abs() {
        assert_eq!(tokenize("abs")[0], Token::Abs);
    }
    #[test]
    fn kw_min() {
        assert_eq!(tokenize("min")[0], Token::Min);
    }
    #[test]
    fn kw_max() {
        assert_eq!(tokenize("max")[0], Token::Max);
    }
    #[test]
    fn kw_sgn() {
        assert_eq!(tokenize("sgn")[0], Token::Sgn);
    }
    #[test]
    fn kw_word() {
        assert_eq!(tokenize("word")[0], Token::Word);
    }
    #[test]
    fn kw_array() {
        assert_eq!(tokenize("array")[0], Token::Array);
    }
    #[test]
    fn kw_for() {
        assert_eq!(tokenize("for")[0], Token::For);
    }
    #[test]
    fn kw_next() {
        assert_eq!(tokenize("next")[0], Token::Next);
    }
    #[test]
    fn kw_plot() {
        assert_eq!(tokenize("plot")[0], Token::Plot);
    }
    #[test]
    fn kw_circle() {
        assert_eq!(tokenize("circle")[0], Token::Circle);
    }
    #[test]
    fn kw_circle4() {
        assert_eq!(tokenize("circle4")[0], Token::Circle4);
    }
    #[test]
    fn kw_joy() {
        assert_eq!(tokenize("joy")[0], Token::Joy);
    }
    #[test]
    fn kw_line() {
        assert_eq!(tokenize("line")[0], Token::Line);
    }
    #[test]
    fn kw_sin() {
        assert_eq!(tokenize("sin")[0], Token::Sin);
    }
    #[test]
    fn kw_cos() {
        assert_eq!(tokenize("cos")[0], Token::Cos);
    }
    #[test]
    fn kw_hex() {
        assert_eq!(tokenize("hex")[0], Token::Hex);
    }
    #[test]
    fn kw_bin() {
        assert_eq!(tokenize("bin")[0], Token::Bin);
    }
    #[test]
    fn kw_reu() {
        assert_eq!(tokenize("reu")[0], Token::Reu);
    }
    #[test]
    fn kw_reudet() {
        assert_eq!(tokenize("reudet")[0], Token::ReuDet);
        assert_eq!(tokenize("reu_present")[0], Token::ReuDet);
    }
    #[test]
    fn kw_gcls() {
        assert_eq!(tokenize("gcls")[0], Token::Gcls);
    }
    #[test]
    fn kw_bye() {
        assert_eq!(tokenize("bye")[0], Token::Bye);
    }
    #[test]
    fn kw_exit() {
        assert_eq!(tokenize("exit")[0], Token::Bye);
    }
    #[test]
    fn kw_incbin() {
        assert_eq!(tokenize("incbin")[0], Token::Incbin);
    }
    #[test]
    fn kw_include() {
        assert_eq!(tokenize("include")[0], Token::Include);
    }
    #[test]
    fn kw_data() {
        assert_eq!(tokenize("data")[0], Token::Data);
    }
    #[test]
    fn kw_read() {
        assert_eq!(tokenize("read")[0], Token::Read);
    }
    #[test]
    fn rem_skips_to_eol() {
        let toks = tokenize("rem ignored text\nvar x = 1");
        // rem consumes line and emits Newline; next tokens are var x = 1
        assert!(
            toks.iter().any(|t| t == &Token::Var),
            "var should follow rem line"
        );
    }
    #[test]
    fn semicolon_is_statement_separator() {
        let toks = tokenize("42 ; 99");
        assert_eq!(toks[0], Token::Number(42));
        assert_eq!(toks[1], Token::Semicolon);
        assert!(toks.iter().any(|t| t == &Token::Number(99)));
    }
    #[test]
    fn kw_chr_dollar() {
        assert_eq!(tokenize("chr$")[0], Token::Chr);
    }
    #[test]
    fn chr_dollar_no_ident_after() {
        // "chr$" followed by '(' should tokenize as Chr + LParen
        let toks = tokenize("chr$(65)");
        assert_eq!(toks[0], Token::Chr);
        assert_eq!(toks[1], Token::LParen);
    }
    #[test]
    fn lbracket() {
        assert_eq!(tokenize("["), vec![Token::LBracket, Token::Eof]);
    }
    #[test]
    fn rbracket() {
        assert_eq!(tokenize("]"), vec![Token::RBracket, Token::Eof]);
    }

    // ── Numbers ──────────────────────────────────────────────────────────

    #[test]
    fn number_simple() {
        assert_eq!(tokenize("42")[0], Token::Number(42));
    }
    #[test]
    fn number_zero() {
        assert_eq!(tokenize("0")[0], Token::Number(0));
    }
    #[test]
    fn number_negative() {
        // minus is a separate token
        assert_eq!(
            tokenize("-5"),
            vec![Token::Minus, Token::Number(5), Token::Eof]
        );
    }

    // ── Hex numbers ──────────────────────────────────────────────────────

    #[test]
    fn hex_small() {
        assert_eq!(tokenize("$FF")[0], Token::Number(0xFF));
    }
    #[test]
    fn hex_addr() {
        // Values > 0x7FFF produce Addr token
        // $D020 = 53280, which is > 0x7FFF.
        assert_eq!(tokenize("$D020")[0], Token::Addr(0xD020));
    }
    #[test]
    fn hex_border() {
        // $0286 = 646, small number
        assert_eq!(tokenize("$0286")[0], Token::Number(0x0286));
    }

    // ── Identifiers ──────────────────────────────────────────────────────

    #[test]
    fn ident_simple() {
        assert_eq!(tokenize("hello")[0], Token::Ident("hello".into()));
    }
    #[test]
    fn ident_with_underscore() {
        assert_eq!(tokenize("my_var")[0], Token::Ident("my_var".into()));
    }

    // ── String literals ─────────────────────────────────────────────────

    #[test]
    fn string_lit() {
        assert_eq!(
            tokenize("\"hello\""),
            vec![Token::StringLit("hello".into()), Token::Eof]
        );
    }
    #[test]
    fn empty_string() {
        assert_eq!(
            tokenize("\"\""),
            vec![Token::StringLit("".into()), Token::Eof]
        );
    }

    // ── Comments ─────────────────────────────────────────────────────────
    #[test]
    fn comment_ignored() {
        assert_eq!(
            tokenize("# comment\n42"),
            vec![Token::Newline, Token::Number(42), Token::Eof]
        );
    }
    #[test]
    fn comment_at_end() {
        assert_eq!(tokenize("42# comment"), vec![Token::Number(42), Token::Eof]);
    }
    // ── Multi-token ──────────────────────────────────────────────────────

    #[test]
    fn multi_token_statement() {
        let tokens = tokenize("var x = 5");
        assert_eq!(
            tokens,
            vec![
                Token::Var,
                Token::Ident("x".into()),
                Token::Assign,
                Token::Number(5),
                Token::Eof,
            ]
        );
    }

    #[test]
    fn print_with_args() {
        let tokens = tokenize("print \"Hi\", 42");
        assert_eq!(
            tokens,
            vec![
                Token::Print,
                Token::StringLit("Hi".into()),
                Token::Comma,
                Token::Number(42),
                Token::Eof,
            ]
        );
    }

    #[test]
    fn for_loop_tokens() {
        let tokens = tokenize("loop i = 1 to 5 step 2");
        assert_eq!(
            tokens,
            vec![
                Token::Loop,
                Token::Ident("i".into()),
                Token::Assign,
                Token::Number(1),
                Token::To,
                Token::Number(5),
                Token::Step,
                Token::Number(2),
                Token::Eof,
            ]
        );
    }

    #[test]
    fn color_border_tokens() {
        let tokens = tokenize("color border 2");
        assert_eq!(
            tokens,
            vec![Token::Color, Token::Border, Token::Number(2), Token::Eof,]
        );
    }

    #[test]
    fn typed_var_tokens() {
        let tokens = tokenize("var s: string = \"hi\"");
        assert_eq!(
            tokens,
            vec![
                Token::Var,
                Token::Ident("s".into()),
                Token::Colon,
                Token::Str,
                Token::Assign,
                Token::StringLit("hi".into()),
                Token::Eof,
            ]
        );
    }

    #[test]
    fn asm_block_tokens() {
        // asm { ... } is now captured as a single AsmSource token
        let tokens = tokenize("asm { $A9 $07 }");
        assert!(
            matches!(&tokens[0], Token::AsmSource(s, _) if s.contains("$A9")),
            "asm block should produce AsmSource token, got {:?}",
            tokens
        );
        assert_eq!(tokens[1], Token::Eof);
    }

    #[test]
    fn newline_separates() {
        let tokens = tokenize("var x = 1\nvar y = 2");
        assert_eq!(
            tokens,
            vec![
                Token::Var,
                Token::Ident("x".into()),
                Token::Assign,
                Token::Number(1),
                Token::Newline,
                Token::Var,
                Token::Ident("y".into()),
                Token::Assign,
                Token::Number(2),
                Token::Eof,
            ]
        );
    }
}
