use crate::format_number;

#[derive(Debug, Clone)]
pub struct MathEngine {
    pub input: String,
    pub memory: f64,
    pub use_radians: bool,
    pub second_mode: bool,
    rng_state: u64,
}

impl Default for MathEngine {
    fn default() -> Self {
        Self {
            input: "0".to_string(),
            memory: 0.0,
            use_radians: true,
            second_mode: false,
            rng_state: 0x5EED_C0DE_1234_5678,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SciFunc {
    Square,
    Cube,
    Exp,
    Pow10,
    Reciprocal,
    Sqrt,
    Cbrt,
    Ln,
    Log10,
    Factorial,
    Sin,
    Cos,
    Tan,
    Sinh,
    Cosh,
    Tanh,
}

impl MathEngine {
    pub fn clear(&mut self) {
        self.input = "0".to_string();
    }

    pub fn append(&mut self, val: &str) {
        if (self.input == "0" || self.input == "Error") && val != "." {
            if matches!(val, "+" | "*" | "/" | "^" | "%") {
                self.input.push_str(val);
            } else {
                self.input = val.to_string();
            }
        } else {
            self.input.push_str(val);
        }
    }

    pub fn backspace(&mut self) {
        if self.input == "Error" || self.input.chars().count() <= 1 {
            self.input = "0".to_string();
        } else {
            self.input.pop();
        }
    }

    pub fn toggle_sign(&mut self) {
        if self.input == "0" || self.input == "Error" {
            return;
        }
        match eval_math(&self.input) {
            Ok(v) => self.input = format_number(-v),
            Err(_) => self.input = "Error".to_string(),
        }
    }

    pub fn append_random(&mut self) {
        // Deterministic xorshift64* (no external rand crate needed)
        let mut x = self.rng_state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng_state = x;
        let frac = ((x.wrapping_mul(0x2545_F491_4F6C_DD1D)) >> 11) as f64 / ((1u64 << 53) as f64);
        self.input = format_number((frac * 1_000_000.0).round() / 1_000_000.0);
    }

    pub fn memory_clear(&mut self) {
        self.memory = 0.0;
    }

    pub fn memory_recall(&mut self) {
        self.input = format_number(self.memory);
    }

    pub fn memory_add(&mut self) {
        if let Ok(v) = eval_math(&self.input) {
            self.memory += v;
        }
    }

    pub fn memory_sub(&mut self) {
        if let Ok(v) = eval_math(&self.input) {
            self.memory -= v;
        }
    }

    pub fn apply_sci(&mut self, func: SciFunc) -> Option<String> {
        let Ok(x) = eval_math(&self.input) else {
            self.input = "Error".to_string();
            return None;
        };
        let to_rad = |a: f64| if self.use_radians { a } else { a.to_radians() };
        let from_rad = |a: f64| if self.use_radians { a } else { a.to_degrees() };

        let res = match func {
            SciFunc::Square => x * x,
            SciFunc::Cube => x * x * x,
            SciFunc::Exp => x.exp(),
            SciFunc::Pow10 => 10.0_f64.powf(x),
            SciFunc::Reciprocal => {
                if x == 0.0 {
                    f64::NAN
                } else {
                    1.0 / x
                }
            }
            SciFunc::Sqrt => x.sqrt(),
            SciFunc::Cbrt => x.cbrt(),
            SciFunc::Ln => {
                if self.second_mode {
                    x.exp()
                } else {
                    x.ln()
                }
            }
            SciFunc::Log10 => {
                if self.second_mode {
                    10.0_f64.powf(x)
                } else {
                    x.log10()
                }
            }
            SciFunc::Factorial => factorial(x),
            SciFunc::Sin => {
                if self.second_mode {
                    from_rad(x.asin())
                } else {
                    to_rad(x).sin()
                }
            }
            SciFunc::Cos => {
                if self.second_mode {
                    from_rad(x.acos())
                } else {
                    to_rad(x).cos()
                }
            }
            SciFunc::Tan => {
                if self.second_mode {
                    from_rad(x.atan())
                } else {
                    to_rad(x).tan()
                }
            }
            SciFunc::Sinh => {
                if self.second_mode {
                    x.asinh()
                } else {
                    x.sinh()
                }
            }
            SciFunc::Cosh => {
                if self.second_mode {
                    x.acosh()
                } else {
                    x.cosh()
                }
            }
            SciFunc::Tanh => {
                if self.second_mode {
                    x.atanh()
                } else {
                    x.tanh()
                }
            }
        };

        if !res.is_finite() {
            self.input = "Error".to_string();
            return None;
        }
        let formatted = format_number(res);
        self.input = formatted.clone();
        Some(formatted)
    }

    pub fn calculate(&mut self) -> Option<String> {
        let raw = self.input.clone();
        let trimmed = raw
            .trim()
            .trim_end_matches(|c| matches!(c, '+' | '-' | '*' | '/' | '×' | '÷' | '^'));
        match eval_math(trimmed) {
            Ok(val) => {
                let result = format_number(val);
                let history = format!("{raw} = {result}");
                self.input = result;
                Some(history)
            }
            Err(_) => {
                self.input = "Error".to_string();
                None
            }
        }
    }
}

fn factorial(x: f64) -> f64 {
    if !x.is_finite() || x < 0.0 || x.fract() != 0.0 || x > 170.0 {
        return f64::NAN;
    }
    let n = x as u64;
    let mut acc = 1.0_f64;
    for i in 2..=n {
        acc *= i as f64;
    }
    acc
}

#[derive(Debug, Clone)]
enum Tok {
    Num(f64),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    Percent,
    LParen,
    RParen,
}

fn tokenize_math(src: &str) -> Result<Vec<Tok>, &'static str> {
    let normalized = src
        .replace('×', "*")
        .replace('÷', "/")
        .replace("**", "^")
        .replace("Math.PI", "π")
        .replace("Math.E", "e");

    let chars: Vec<char> = normalized.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        match c {
            '+' => {
                out.push(Tok::Plus);
                i += 1;
            }
            '-' => {
                out.push(Tok::Minus);
                i += 1;
            }
            '*' => {
                out.push(Tok::Star);
                i += 1;
            }
            '/' => {
                out.push(Tok::Slash);
                i += 1;
            }
            '^' => {
                out.push(Tok::Caret);
                i += 1;
            }
            '%' => {
                out.push(Tok::Percent);
                i += 1;
            }
            '(' => {
                out.push(Tok::LParen);
                i += 1;
            }
            ')' => {
                out.push(Tok::RParen);
                i += 1;
            }
            'π' => {
                out.push(Tok::Num(std::f64::consts::PI));
                i += 1;
            }
            '0'..='9' | '.' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                // Scientific notation e.g. 1e-5 or 2E+3
                if i < chars.len() && matches!(chars[i], 'e' | 'E') {
                    let save = i;
                    i += 1;
                    if i < chars.len() && matches!(chars[i], '+' | '-') {
                        i += 1;
                    }
                    let exp_start = i;
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                    if i == exp_start {
                        i = save;
                    }
                }
                let s: String = chars[start..i].iter().collect();
                let v = s.parse::<f64>().map_err(|_| "invalid number")?;
                out.push(Tok::Num(v));
            }
            'a'..='z' | 'A'..='Z' => {
                let start = i;
                while i < chars.len() && chars[i].is_ascii_alphabetic() {
                    i += 1;
                }
                let ident: String = chars[start..i].iter().collect();
                match ident.to_ascii_lowercase().as_str() {
                    "pi" => out.push(Tok::Num(std::f64::consts::PI)),
                    "e" => out.push(Tok::Num(std::f64::consts::E)),
                    _ => return Err("unknown identifier"),
                }
            }
            _ => return Err("unexpected character"),
        }
    }

    Ok(out)
}

pub fn eval_math(src: &str) -> Result<f64, &'static str> {
    let tokens = tokenize_math(src)?;
    if tokens.is_empty() {
        return Err("empty expression");
    }

    struct Parser {
        tokens: Vec<Tok>,
        pos: usize,
    }

    impl Parser {
        fn peek(&self) -> Option<&Tok> {
            self.tokens.get(self.pos)
        }
        fn next(&mut self) -> Option<Tok> {
            let t = self.tokens.get(self.pos).cloned();
            if t.is_some() {
                self.pos += 1;
            }
            t
        }
        fn parse_expr(&mut self) -> Result<f64, &'static str> {
            let mut left = self.parse_term()?;
            loop {
                match self.peek() {
                    Some(Tok::Plus) => {
                        self.next();
                        let right = self.parse_term()?;
                        left += right;
                    }
                    Some(Tok::Minus) => {
                        self.next();
                        let right = self.parse_term()?;
                        left -= right;
                    }
                    _ => break,
                }
            }
            Ok(left)
        }
        fn parse_term(&mut self) -> Result<f64, &'static str> {
            let mut left = self.parse_power()?;
            loop {
                match self.peek() {
                    Some(Tok::Star) => {
                        self.next();
                        left *= self.parse_power()?;
                    }
                    Some(Tok::Slash) => {
                        self.next();
                        let r = self.parse_power()?;
                        if r == 0.0 {
                            return Err("division by zero");
                        }
                        left /= r;
                    }
                    _ => break,
                }
            }
            Ok(left)
        }
        fn parse_power(&mut self) -> Result<f64, &'static str> {
            let base = self.parse_unary()?;
            if matches!(self.peek(), Some(Tok::Caret)) {
                self.next();
                let exp = self.parse_power()?;
                Ok(base.powf(exp))
            } else {
                Ok(base)
            }
        }
        fn parse_unary(&mut self) -> Result<f64, &'static str> {
            match self.peek() {
                Some(Tok::Plus) => {
                    self.next();
                    self.parse_unary()
                }
                Some(Tok::Minus) => {
                    self.next();
                    Ok(-self.parse_unary()?)
                }
                _ => self.parse_postfix(),
            }
        }
        fn parse_postfix(&mut self) -> Result<f64, &'static str> {
            let mut v = self.parse_primary()?;
            while matches!(self.peek(), Some(Tok::Percent)) {
                self.next();
                v /= 100.0;
            }
            Ok(v)
        }
        fn parse_primary(&mut self) -> Result<f64, &'static str> {
            match self.next() {
                Some(Tok::Num(v)) => Ok(v),
                Some(Tok::LParen) => {
                    let v = self.parse_expr()?;
                    match self.next() {
                        Some(Tok::RParen) => Ok(v),
                        _ => Err("mismatched parentheses"),
                    }
                }
                _ => Err("unexpected token"),
            }
        }
    }

    let mut parser = Parser { tokens, pos: 0 };
    let val = parser.parse_expr()?;
    if parser.pos < parser.tokens.len() {
        return Err("trailing tokens");
    }
    if !val.is_finite() {
        return Err("non-finite result");
    }
    Ok(val)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_and_precedence() {
        assert_eq!(eval_math("2 + 3 * 4").unwrap(), 14.0);
        assert_eq!(eval_math("(2 + 3) * 4").unwrap(), 20.0);
        assert_eq!(eval_math("2^3^2").unwrap(), 512.0);
        assert_eq!(eval_math("50%").unwrap(), 0.5);
        assert_eq!(eval_math("200 * 15%").unwrap(), 30.0);
        assert!((eval_math("2 * π").unwrap() - std::f64::consts::TAU).abs() < 1e-12);
        assert!(eval_math("10 / 0").is_err());
    }

    #[test]
    fn sci_funcs() {
        let mut m = MathEngine::default();
        m.input = "5".into();
        m.apply_sci(SciFunc::Factorial);
        assert_eq!(m.input, "120");
        m.input = "9".into();
        m.apply_sci(SciFunc::Sqrt);
        assert_eq!(m.input, "3");
    }
}
