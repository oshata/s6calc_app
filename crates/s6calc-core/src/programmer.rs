#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharMode {
    None,
    Ascii,
    Unicode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgFunc {
    Nor,
    Not,
    Shl,
    Shr,
    Neg,
    Rol,
    Ror,
}

#[derive(Debug, Clone)]
pub struct ProgrammerEngine {
    pub input: String,
    pub base: u32,
    pub char_mode: CharMode,
    pub show_binary: bool,
}

impl Default for ProgrammerEngine {
    fn default() -> Self {
        Self {
            input: "0".to_string(),
            base: 10,
            char_mode: CharMode::None,
            show_binary: true,
        }
    }
}

impl ProgrammerEngine {
    pub fn current_value(&self) -> u32 {
        let clean: String = self
            .input
            .chars()
            .take_while(|c| c.is_ascii_hexdigit())
            .collect();
        if clean.is_empty() {
            return 0;
        }
        u64::from_str_radix(&clean, self.base).unwrap_or(0) as u32
    }

    pub fn set_base(&mut self, next_base: u32) {
        if !matches!(next_base, 8 | 10 | 16) {
            return;
        }
        let val = self.current_value();
        self.base = next_base;
        self.input = format_radix(val, self.base);
    }

    pub fn toggle_char_mode(&mut self, mode: CharMode) {
        if self.char_mode == mode {
            self.char_mode = CharMode::None;
        } else {
            self.char_mode = mode;
        }
    }

    pub fn toggle_binary(&mut self) {
        self.show_binary = !self.show_binary;
    }

    pub fn append(&mut self, val: &str) {
        // Guard digit validity for current base when single/hex digit
        if val.chars().all(|c| c.is_ascii_hexdigit()) {
            if val.chars().any(|c| c.to_digit(self.base).is_none()) {
                return;
            }
        }
        if self.input == "0" || self.input == "Error" {
            self.input = val.to_string();
        } else {
            self.input.push_str(val);
        }
    }

    pub fn clear(&mut self) {
        self.input = "0".to_string();
    }

    pub fn backspace(&mut self) {
        if self.input == "Error" || self.input.chars().count() <= 1 {
            self.input = "0".to_string();
        } else {
            self.input.pop();
        }
    }

    pub fn flip_bytes(&mut self, bits: u32) {
        let v = self.current_value();
        let flipped = match bits {
            8 => (v & 0xFFFF_0000) | ((v & 0x00FF) << 8) | ((v & 0xFF00) >> 8),
            16 => v.swap_bytes(),
            _ => v,
        };
        self.input = format_radix(flipped, self.base);
    }

    pub fn apply_func(&mut self, func: ProgFunc) {
        match func {
            ProgFunc::Nor => self.append("~|"),
            ProgFunc::Not => {
                let v = !self.current_value();
                self.input = format_radix(v, self.base);
            }
            ProgFunc::Neg => {
                let v = (-(self.current_value() as i32)) as u32;
                self.input = format_radix(v, self.base);
            }
            ProgFunc::Shl => {
                let v = self.current_value().wrapping_shl(1);
                self.input = format_radix(v, self.base);
            }
            ProgFunc::Shr => {
                let v = self.current_value().wrapping_shr(1);
                self.input = format_radix(v, self.base);
            }
            ProgFunc::Rol => {
                let v = self.current_value().rotate_left(1);
                self.input = format_radix(v, self.base);
            }
            ProgFunc::Ror => {
                let v = self.current_value().rotate_right(1);
                self.input = format_radix(v, self.base);
            }
        }
    }

    pub fn calculate(&mut self) -> Option<String> {
        let raw = self.input.clone();
        match eval_prog(&raw, self.base) {
            Ok(val) => {
                let result = format_radix(val, self.base);
                let hist = format!("{raw} = {result}");
                self.input = result;
                Some(hist)
            }
            Err(_) => {
                self.input = "Error".to_string();
                None
            }
        }
    }

    pub fn char_display(&self) -> String {
        let val = self.current_value();
        match self.char_mode {
            CharMode::None => String::new(),
            CharMode::Ascii => {
                let bytes = val.to_be_bytes();
                let chars: String = bytes
                    .iter()
                    .filter(|&&b| b != 0)
                    .map(|&b| {
                        if (32..=126).contains(&b) {
                            b as char
                        } else {
                            '.'
                        }
                    })
                    .collect();
                if chars.is_empty() {
                    "ASCII: (none)".to_string()
                } else {
                    format!("ASCII: {chars}")
                }
            }
            CharMode::Unicode => match char::from_u32(val) {
                Some(c) if !c.is_control() => format!("U+{val:04X}: {c}"),
                _ => format!("U+{val:04X}"),
            },
        }
    }

    pub fn binary_rows(&self) -> [String; 2] {
        let v = self.current_value();
        let bits = format!("{v:032b}");
        let group = |slice: &str| -> String {
            slice
                .as_bytes()
                .chunks(4)
                .map(|c| std::str::from_utf8(c).unwrap_or("0000"))
                .collect::<Vec<_>>()
                .join(" ")
        };
        [group(&bits[0..16]), group(&bits[16..32])]
    }
}

pub fn format_radix(val: u32, base: u32) -> String {
    match base {
        8 => format!("{val:o}"),
        16 => format!("{val:X}"),
        _ => format!("{val}"),
    }
}

#[derive(Debug, Clone)]
enum PTok {
    Num(i64),
    Plus,
    Minus,
    Star,
    Slash,
    Mod,
    And,
    Or,
    Nor,
    Xor,
    Shl,
    Shr,
    LParen,
    RParen,
}

fn tokenize_prog(src: &str, base: u32) -> Result<Vec<PTok>, &'static str> {
    let chars: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '<' && i + 1 < chars.len() && chars[i + 1] == '<' {
            out.push(PTok::Shl);
            i += 2;
            continue;
        }
        if c == '>' && i + 1 < chars.len() && chars[i + 1] == '>' {
            out.push(PTok::Shr);
            i += 2;
            continue;
        }
        if c == '~' && i + 1 < chars.len() && chars[i + 1] == '|' {
            out.push(PTok::Nor);
            i += 2;
            continue;
        }
        match c {
            '+' => {
                out.push(PTok::Plus);
                i += 1;
            }
            '-' => {
                out.push(PTok::Minus);
                i += 1;
            }
            '*' | '×' => {
                out.push(PTok::Star);
                i += 1;
            }
            '/' | '÷' => {
                out.push(PTok::Slash);
                i += 1;
            }
            '%' => {
                out.push(PTok::Mod);
                i += 1;
            }
            '&' => {
                out.push(PTok::And);
                i += 1;
            }
            '|' => {
                out.push(PTok::Or);
                i += 1;
            }
            '^' => {
                out.push(PTok::Xor);
                i += 1;
            }
            '(' => {
                out.push(PTok::LParen);
                i += 1;
            }
            ')' => {
                out.push(PTok::RParen);
                i += 1;
            }
            _ if c.is_ascii_hexdigit() => {
                let start = i;
                while i < chars.len() && chars[i].is_ascii_hexdigit() {
                    i += 1;
                }
                let s: String = chars[start..i].iter().collect();
                let v = i64::from_str_radix(&s, base).map_err(|_| "invalid digit for base")?;
                out.push(PTok::Num(v));
            }
            _ => return Err("unexpected token"),
        }
    }
    Ok(out)
}

pub fn eval_prog(src: &str, base: u32) -> Result<u32, &'static str> {
    let tokens = tokenize_prog(src, base)?;
    if tokens.is_empty() {
        return Err("empty expression");
    }

    struct P {
        tokens: Vec<PTok>,
        pos: usize,
    }
    impl P {
        fn peek(&self) -> Option<&PTok> {
            self.tokens.get(self.pos)
        }
        fn next(&mut self) -> Option<PTok> {
            let t = self.tokens.get(self.pos).cloned();
            if t.is_some() {
                self.pos += 1;
            }
            t
        }
        fn parse_or(&mut self) -> Result<i64, &'static str> {
            let mut l = self.parse_xor()?;
            loop {
                match self.peek() {
                    Some(PTok::Or) => {
                        self.next();
                        l |= self.parse_xor()?;
                    }
                    Some(PTok::Nor) => {
                        self.next();
                        let r = self.parse_xor()?;
                        l = !(l | r);
                    }
                    _ => break,
                }
            }
            Ok(l)
        }
        fn parse_xor(&mut self) -> Result<i64, &'static str> {
            let mut l = self.parse_and()?;
            while matches!(self.peek(), Some(PTok::Xor)) {
                self.next();
                l ^= self.parse_and()?;
            }
            Ok(l)
        }
        fn parse_and(&mut self) -> Result<i64, &'static str> {
            let mut l = self.parse_shift()?;
            while matches!(self.peek(), Some(PTok::And)) {
                self.next();
                l &= self.parse_shift()?;
            }
            Ok(l)
        }
        fn parse_shift(&mut self) -> Result<i64, &'static str> {
            let mut l = self.parse_add()?;
            loop {
                match self.peek() {
                    Some(PTok::Shl) => {
                        self.next();
                        let r = (self.parse_add()? as u32) & 31;
                        l = ((l as u32).wrapping_shl(r)) as i64;
                    }
                    Some(PTok::Shr) => {
                        self.next();
                        let r = (self.parse_add()? as u32) & 31;
                        l = ((l as u32).wrapping_shr(r)) as i64;
                    }
                    _ => break,
                }
            }
            Ok(l)
        }
        fn parse_add(&mut self) -> Result<i64, &'static str> {
            let mut l = self.parse_mul()?;
            loop {
                match self.peek() {
                    Some(PTok::Plus) => {
                        self.next();
                        l = l.wrapping_add(self.parse_mul()?);
                    }
                    Some(PTok::Minus) => {
                        self.next();
                        l = l.wrapping_sub(self.parse_mul()?);
                    }
                    _ => break,
                }
            }
            Ok(l)
        }
        fn parse_mul(&mut self) -> Result<i64, &'static str> {
            let mut l = self.parse_unary()?;
            loop {
                match self.peek() {
                    Some(PTok::Star) => {
                        self.next();
                        l = l.wrapping_mul(self.parse_unary()?);
                    }
                    Some(PTok::Slash) => {
                        self.next();
                        let r = self.parse_unary()?;
                        if r == 0 {
                            return Err("division by zero");
                        }
                        l /= r;
                    }
                    Some(PTok::Mod) => {
                        self.next();
                        let r = self.parse_unary()?;
                        if r == 0 {
                            return Err("modulo by zero");
                        }
                        l %= r;
                    }
                    _ => break,
                }
            }
            Ok(l)
        }
        fn parse_unary(&mut self) -> Result<i64, &'static str> {
            match self.peek() {
                Some(PTok::Minus) => {
                    self.next();
                    Ok(-self.parse_unary()?)
                }
                Some(PTok::Plus) => {
                    self.next();
                    self.parse_unary()
                }
                _ => self.parse_primary(),
            }
        }
        fn parse_primary(&mut self) -> Result<i64, &'static str> {
            match self.next() {
                Some(PTok::Num(v)) => Ok(v),
                Some(PTok::LParen) => {
                    let v = self.parse_or()?;
                    match self.next() {
                        Some(PTok::RParen) => Ok(v),
                        _ => Err("mismatched parentheses"),
                    }
                }
                _ => Err("unexpected token"),
            }
        }
    }

    let mut p = P { tokens, pos: 0 };
    let v = p.parse_or()?;
    if p.pos < p.tokens.len() {
        return Err("trailing tokens");
    }
    Ok(v as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_and_bitwise() {
        let mut eng = ProgrammerEngine::default();
        eng.input = "255".into();
        eng.set_base(16);
        assert_eq!(eng.input, "FF");
        eng.set_base(8);
        assert_eq!(eng.input, "377");

        assert_eq!(eval_prog("F0 & 3C", 16).unwrap(), 0x30);
        assert_eq!(eval_prog("1 << 4", 10).unwrap(), 16);
        assert_eq!(eval_prog("0x0000".trim_start_matches("0x"), 16).unwrap(), 0);
    }

    #[test]
    fn flip_and_ascii() {
        let mut eng = ProgrammerEngine {
            input: "1234".into(),
            base: 16,
            char_mode: CharMode::Ascii,
            show_binary: true,
        };
        eng.flip_bytes(8);
        assert_eq!(eng.input, "3412");
        eng.input = "41".into();
        assert_eq!(eng.char_display(), "ASCII: A");
    }
}
