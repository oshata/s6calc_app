pub const MM_PER_INCH: f64 = 25.4;
pub const SQ_IN_PER_SQ_FT: f64 = 144.0;
pub const SQ_M_PER_SQ_IN: f64 = 0.00064516;
pub const CU_IN_PER_CU_YD: f64 = 46656.0;
pub const CU_M_PER_CU_IN: f64 = 0.000016387064;
pub const DEFAULT_OC_SPACING_IN: f64 = 16.0;

#[derive(Debug, Clone)]
pub struct ConstructionEngine {
    pub input: String,
    pub is_metric_default: bool,
}

impl Default for ConstructionEngine {
    fn default() -> Self {
        Self {
            input: "0".to_string(),
            is_metric_default: false,
        }
    }
}

fn is_output_result(s: &str) -> bool {
    s.ends_with("Sq Ft")
        || s.ends_with("Sq M")
        || s.ends_with("Cu Yd")
        || s.ends_with("Cu M")
        || s.ends_with("pcs")
}

impl ConstructionEngine {
    pub fn clear(&mut self) {
        self.input = "0".to_string();
    }

    pub fn append(&mut self, val: &str) {
        let is_result = is_output_result(&self.input);
        let is_op = matches!(val, "+" | "-" | "*" | "÷" | "/");
        let is_frac = is_fraction_button(val);

        if self.input == "0" || self.input == "Error" || (is_result && !is_op) {
            self.input = if is_frac {
                val.trim().to_string()
            } else if val == "." {
                "0.".to_string()
            } else {
                val.to_string()
            };
            return;
        }

        if is_result && is_op {
            self.input = format!("0{val}");
            return;
        }

        if is_frac {
            let frac = val.trim();
            if self.input.ends_with('"') && !self.input.contains('/') {
                let before = &self.input[..self.input.len() - 1];
                if before.chars().last().is_some_and(|c| c.is_ascii_digit()) {
                    self.input = format!("{before} {frac}");
                    return;
                }
            }
            if self
                .input
                .chars()
                .last()
                .is_some_and(|c| matches!(c, '+' | '-' | '*' | '÷' | '/' | '(' | ' '))
            {
                self.input.push_str(frac);
            } else {
                self.input.push(' ');
                self.input.push_str(frac);
            }
            return;
        }

        if self.input.ends_with('\'') && val.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            self.input.push(' ');
            self.input.push_str(val);
            return;
        }

        if (val == "'" && self.input.ends_with('\'')) || (val == "\"" && self.input.ends_with('"')) {
            return;
        }

        self.input.push_str(val);
    }

    pub fn backspace(&mut self) {
        if self.input == "Error" || is_output_result(&self.input) {
            self.input = "0".to_string();
            return;
        }
        self.input.pop();
        let trimmed = self.input.trim_end().to_string();
        self.input = if trimmed.is_empty() {
            "0".to_string()
        } else {
            trimmed
        };
    }

    pub fn toggle_sign(&mut self) {
        if self.input == "0" || self.input == "Error" || is_output_result(&self.input) {
            return;
        }
        if let Some(rest) = self.input.strip_prefix('-') {
            self.input = rest.to_string();
        } else {
            self.input.insert(0, '-');
        }
    }

    pub fn calculate(&mut self) -> Option<String> {
        let raw = self.input.clone();
        let is_metric = detect_metric(&raw, self.is_metric_default);
        match eval_to_inches(&raw) {
            Ok(val) => {
                let formatted = format_measurement(val, is_metric);
                let hist = format!("{raw} = {formatted}");
                self.input = formatted;
                Some(hist)
            }
            Err(_) => {
                self.input = "Error".to_string();
                None
            }
        }
    }

    pub fn calculate_sqft(&mut self) -> Option<String> {
        let raw = self.input.clone();
        match eval_to_inches(&raw) {
            Ok(val) => {
                let formatted = format!("{:.2} Sq Ft", val / SQ_IN_PER_SQ_FT);
                self.input = formatted.clone();
                Some(format!("SqFt: {raw} = {formatted}"))
            }
            Err(_) => {
                self.input = "Error".to_string();
                None
            }
        }
    }

    pub fn calculate_sqm(&mut self) -> Option<String> {
        let raw = self.input.clone();
        match eval_to_inches(&raw) {
            Ok(val) => {
                let formatted = format!("{:.3} Sq M", val * SQ_M_PER_SQ_IN);
                self.input = formatted.clone();
                Some(format!("SqM: {raw} = {formatted}"))
            }
            Err(_) => {
                self.input = "Error".to_string();
                None
            }
        }
    }

    pub fn calculate_cuyd(&mut self) -> Option<String> {
        let raw = self.input.clone();
        match eval_to_inches(&raw) {
            Ok(val) => {
                let formatted = format!("{:.3} Cu Yd", val / CU_IN_PER_CU_YD);
                self.input = formatted.clone();
                Some(format!("CuYd: {raw} = {formatted}"))
            }
            Err(_) => {
                self.input = "Error".to_string();
                None
            }
        }
    }

    pub fn calculate_cum(&mut self) -> Option<String> {
        let raw = self.input.clone();
        match eval_to_inches(&raw) {
            Ok(val) => {
                let formatted = format!("{:.3} Cu M", val * CU_M_PER_CU_IN);
                self.input = formatted.clone();
                Some(format!("CuM: {raw} = {formatted}"))
            }
            Err(_) => {
                self.input = "Error".to_string();
                None
            }
        }
    }

    pub fn calculate_oc(&mut self) -> Option<String> {
        let raw = self.input.clone();
        match eval_to_inches(&raw) {
            Ok(val) if val.is_finite() && val > 0.0 => {
                let explicit = has_explicit_division(&raw);
                let count = if explicit {
                    val.ceil() as i64 + 1
                } else {
                    (val / DEFAULT_OC_SPACING_IN).ceil() as i64 + 1
                };
                let label = if explicit {
                    "OC".to_string()
                } else {
                    format!("OC ({}\")", DEFAULT_OC_SPACING_IN as i64)
                };
                let formatted = format!("{count} pcs");
                self.input = formatted.clone();
                Some(format!("{label}: {raw} = {formatted}"))
            }
            _ => {
                self.input = "Error".to_string();
                None
            }
        }
    }
}

fn is_fraction_button(val: &str) -> bool {
    let t = val.trim();
    if !t.ends_with('"') {
        return false;
    }
    let inner = &t[..t.len() - 1];
    if let Some((a, b)) = inner.split_once('/') {
        !a.is_empty()
            && !b.is_empty()
            && a.chars().all(|c| c.is_ascii_digit())
            && b.chars().all(|c| c.is_ascii_digit())
    } else {
        false
    }
}

fn detect_metric(s: &str, default_metric: bool) -> bool {
    let lower = s.to_ascii_lowercase();
    let has_metric = lower.contains("mm") || lower.contains("cm") || has_standalone_m(&lower);
    let has_imperial =
        lower.contains('\'') || lower.contains('"') || lower.contains("yrd") || lower.contains("yd");
    if has_metric && !has_imperial {
        true
    } else if has_imperial && !has_metric {
        false
    } else {
        default_metric
    }
}

fn has_standalone_m(lower: &str) -> bool {
    let bytes = lower.as_bytes();
    for i in 0..bytes.len() {
        if bytes[i] == b'm' && i > 0 && (bytes[i - 1].is_ascii_digit() || bytes[i - 1] == b'.') {
            let next_alpha = i + 1 < bytes.len() && bytes[i + 1].is_ascii_alphabetic();
            if !next_alpha {
                return true;
            }
        }
    }
    false
}

#[derive(Debug, Clone)]
enum CTok {
    Num(f64),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    LParen,
    RParen,
}

fn read_number(chars: &[char], i: &mut usize) -> Option<f64> {
    let start = *i;
    let mut seen_dot = false;
    while *i < chars.len() {
        let c = chars[*i];
        if c.is_ascii_digit() {
            *i += 1;
        } else if c == '.' && !seen_dot {
            seen_dot = true;
            *i += 1;
        } else {
            break;
        }
    }
    if *i == start {
        return None;
    }
    let s: String = chars[start..*i].iter().collect();
    s.parse::<f64>().ok()
}

fn skip_ws(chars: &[char], i: &mut usize) {
    while *i < chars.len() && chars[*i].is_whitespace() {
        *i += 1;
    }
}

fn read_fraction(chars: &[char], i: &mut usize) -> Option<f64> {
    let save = *i;
    let n_start = *i;
    while *i < chars.len() && chars[*i].is_ascii_digit() {
        *i += 1;
    }
    if *i == n_start || *i >= chars.len() || chars[*i] != '/' {
        *i = save;
        return None;
    }
    let num: f64 = chars[n_start..*i].iter().collect::<String>().parse().ok()?;
    *i += 1; // skip '/'
    let d_start = *i;
    while *i < chars.len() && chars[*i].is_ascii_digit() {
        *i += 1;
    }
    if *i == d_start {
        *i = save;
        return None;
    }
    let den: f64 = chars[d_start..*i].iter().collect::<String>().parse().ok()?;
    if den == 0.0 {
        *i = save;
        return None;
    }
    Some(num / den)
}

fn tokenize_construction(src: &str) -> Result<Vec<CTok>, &'static str> {
    let norm = src
        .replace('×', "*")
        .replace("Math.PI", "π")
        .replace("pi", "π")
        .replace("PI", "π");
    let chars: Vec<char> = norm.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        skip_ws(&chars, &mut i);
        if i >= chars.len() {
            break;
        }
        let c = chars[i];
        match c {
            '+' => {
                out.push(CTok::Plus);
                i += 1;
            }
            '-' => {
                out.push(CTok::Minus);
                i += 1;
            }
            '*' => {
                out.push(CTok::Star);
                i += 1;
            }
            '/' | '÷' => {
                out.push(CTok::Slash);
                i += 1;
            }
            '%' => {
                out.push(CTok::Percent);
                i += 1;
            }
            '(' => {
                out.push(CTok::LParen);
                i += 1;
            }
            ')' => {
                out.push(CTok::RParen);
                i += 1;
            }
            'π' => {
                out.push(CTok::Num(std::f64::consts::PI));
                i += 1;
            }
            '0'..='9' | '.' => {
                let save_all = i;
                let num = read_number(&chars, &mut i).ok_or("invalid number")?;

                // 1) Yards: "yrd" / "yd"
                let ws_save = i;
                skip_ws(&chars, &mut i);
                if starts_with_ci(&chars, i, "yrd") {
                    i += 3;
                    out.push(CTok::Num(num * 36.0));
                    continue;
                }
                if starts_with_ci(&chars, i, "yd")
                    && !chars
                        .get(i + 2)
                        .is_some_and(|ch| ch.is_ascii_alphabetic())
                {
                    i += 2;
                    out.push(CTok::Num(num * 36.0));
                    continue;
                }
                i = ws_save;

                // 2) Metric: m / cm / mm (with compound "2m 500mm" / "1m 25cm 4mm")
                if starts_with_ci(&chars, i, "mm") {
                    i += 2;
                    out.push(CTok::Num(num / MM_PER_INCH));
                    continue;
                }
                if starts_with_ci(&chars, i, "cm") {
                    i += 2;
                    let mut total_mm = num * 10.0;
                    let s2 = i;
                    skip_ws(&chars, &mut i);
                    if let Some(n2) = read_number(&chars, &mut i) {
                        if starts_with_ci(&chars, i, "mm") {
                            i += 2;
                            total_mm += n2;
                        } else {
                            i = s2;
                        }
                    } else {
                        i = s2;
                    }
                    out.push(CTok::Num(total_mm / MM_PER_INCH));
                    continue;
                }
                if chars.get(i).is_some_and(|ch| ch.eq_ignore_ascii_case(&'m'))
                    && !chars
                        .get(i + 1)
                        .is_some_and(|ch| ch.is_ascii_alphabetic())
                {
                    i += 1;
                    let mut total_mm = num * 1000.0;
                    loop {
                        let s2 = i;
                        skip_ws(&chars, &mut i);
                        if let Some(n2) = read_number(&chars, &mut i) {
                            if starts_with_ci(&chars, i, "cm") {
                                i += 2;
                                total_mm += n2 * 10.0;
                                continue;
                            }
                            if starts_with_ci(&chars, i, "mm") {
                                i += 2;
                                total_mm += n2;
                                continue;
                            }
                        }
                        i = s2;
                        break;
                    }
                    out.push(CTok::Num(total_mm / MM_PER_INCH));
                    continue;
                }

                // 3) Feet: 10' [inches] [frac]["]
                if chars.get(i) == Some(&'\'') {
                    i += 1;
                    let mut total_in = num * 12.0;
                    let s2 = i;
                    skip_ws(&chars, &mut i);
                    if let Some(frac) = read_fraction(&chars, &mut i) {
                        // Look ahead: only treat as inch fraction if followed by " OR not an explicit division
                        total_in += frac;
                        if chars.get(i) == Some(&'"') {
                            i += 1;
                        }
                    } else if let Some(in_num) = read_number(&chars, &mut i) {
                        // Check optional fraction after whole inches
                        let s3 = i;
                        skip_ws(&chars, &mut i);
                        if let Some(frac) = read_fraction(&chars, &mut i) {
                            total_in += in_num + frac;
                            if chars.get(i) == Some(&'"') {
                                i += 1;
                            }
                        } else if chars.get(s3) == Some(&'"') {
                            i = s3 + 1;
                            total_in += in_num;
                        } else {
                            // Ensure it's not followed by '/' (like "10' / 2" or "10' + 2")
                            i = s3;
                            total_in += in_num;
                        }
                    } else {
                        i = s2;
                    }
                    out.push(CTok::Num(total_in));
                    continue;
                }

                // 4) Standalone fraction with inch mark: 3/4"
                if chars.get(i) == Some(&'/') {
                    let s_frac = save_all;
                    i = s_frac;
                    if let Some(frac) = read_fraction(&chars, &mut i) {
                        if chars.get(i) == Some(&'"') {
                            i += 1;
                            out.push(CTok::Num(frac));
                            continue;
                        }
                    }
                    i = s_frac;
                    let bare = read_number(&chars, &mut i).ok_or("invalid number")?;
                    out.push(CTok::Num(bare));
                    continue;
                }

                // 5) Mixed inches + fraction + ": 6 5/16"
                let s_mix = i;
                skip_ws(&chars, &mut i);
                if let Some(frac) = read_fraction(&chars, &mut i) {
                    if chars.get(i) == Some(&'"') {
                        i += 1;
                        out.push(CTok::Num(num + frac));
                        continue;
                    }
                }
                i = s_mix;

                // 6) Plain inches: 12"
                if chars.get(i) == Some(&'"') {
                    i += 1;
                    out.push(CTok::Num(num));
                    continue;
                }

                // 7) Bare number
                out.push(CTok::Num(num));
            }
            _ => return Err("unexpected character"),
        }
    }

    Ok(out)
}

fn starts_with_ci(chars: &[char], idx: usize, word: &str) -> bool {
    let wb: Vec<char> = word.chars().collect();
    if idx + wb.len() > chars.len() {
        return false;
    }
    for (k, w) in wb.iter().enumerate() {
        if !chars[idx + k].eq_ignore_ascii_case(w) {
            return false;
        }
    }
    true
}

pub fn has_explicit_division(src: &str) -> bool {
    tokenize_construction(src)
        .map(|toks| toks.iter().any(|t| matches!(t, CTok::Slash)))
        .unwrap_or(false)
}

pub fn eval_to_inches(src: &str) -> Result<f64, &'static str> {
    let tokens = tokenize_construction(src)?;
    if tokens.is_empty() {
        return Err("empty expression");
    }

    struct P {
        tokens: Vec<CTok>,
        pos: usize,
    }
    impl P {
        fn peek(&self) -> Option<&CTok> {
            self.tokens.get(self.pos)
        }
        fn next(&mut self) -> Option<CTok> {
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
                    Some(CTok::Plus) => {
                        self.next();
                        let mut right = self.parse_term()?;
                        if matches!(self.peek(), Some(CTok::Percent)) {
                            self.next();
                            right = left * (right / 100.0);
                        }
                        left += right;
                    }
                    Some(CTok::Minus) => {
                        self.next();
                        let mut right = self.parse_term()?;
                        if matches!(self.peek(), Some(CTok::Percent)) {
                            self.next();
                            right = left * (right / 100.0);
                        }
                        left -= right;
                    }
                    _ => break,
                }
            }
            Ok(left)
        }
        fn parse_term(&mut self) -> Result<f64, &'static str> {
            let mut left = self.parse_unary()?;
            loop {
                match self.peek() {
                    Some(CTok::Star) => {
                        self.next();
                        let mut right = self.parse_unary()?;
                        if matches!(self.peek(), Some(CTok::Percent)) {
                            self.next();
                            right /= 100.0;
                        }
                        left *= right;
                    }
                    Some(CTok::Slash) => {
                        self.next();
                        let mut right = self.parse_unary()?;
                        if matches!(self.peek(), Some(CTok::Percent)) {
                            self.next();
                            right /= 100.0;
                        }
                        if right == 0.0 {
                            return Err("division by zero");
                        }
                        left /= right;
                    }
                    _ => break,
                }
            }
            Ok(left)
        }
        fn parse_unary(&mut self) -> Result<f64, &'static str> {
            match self.peek() {
                Some(CTok::Plus) => {
                    self.next();
                    self.parse_unary()
                }
                Some(CTok::Minus) => {
                    self.next();
                    Ok(-self.parse_unary()?)
                }
                _ => self.parse_primary(),
            }
        }
        fn parse_primary(&mut self) -> Result<f64, &'static str> {
            match self.next() {
                Some(CTok::Num(v)) => Ok(v),
                Some(CTok::LParen) => {
                    let v = self.parse_expr()?;
                    match self.next() {
                        Some(CTok::RParen) => Ok(v),
                        _ => Err("mismatched parentheses"),
                    }
                }
                _ => Err("unexpected token"),
            }
        }
    }

    let len = tokens.len();
    let mut p = P { tokens, pos: 0 };
    let mut res = p.parse_expr()?;
    if matches!(p.peek(), Some(CTok::Percent)) && len == 2 {
        p.next();
        res /= 100.0;
    }
    if p.pos < p.tokens.len() || !res.is_finite() {
        return Err("invalid expression");
    }
    Ok(res)
}

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a.abs().max(1)
}

pub fn format_measurement(val: f64, is_metric: bool) -> String {
    if !val.is_finite() {
        return "Error".to_string();
    }
    if is_metric {
        let total_mm = (val.abs() * MM_PER_INCH).round() as i64;
        if total_mm == 0 {
            return "0mm".to_string();
        }
        let sign = if val < 0.0 { "-" } else { "" };
        let m = total_mm / 1000;
        let mm = total_mm % 1000;
        let mut parts = Vec::new();
        if m > 0 {
            parts.push(format!("{m}m"));
        }
        if mm > 0 {
            parts.push(format!("{mm}mm"));
        }
        return format!("{sign}{}", parts.join(" "));
    }

    let total_32 = (val.abs() * 32.0).round() as i64;
    if total_32 == 0 {
        return "0\"".to_string();
    }
    let sign = if val < 0.0 { "-" } else { "" };
    let total_in = total_32 / 32;
    let rem_32 = total_32 % 32;
    let feet = total_in / 12;
    let whole_in = total_in % 12;

    let frac_str = if rem_32 > 0 {
        let c = gcd(rem_32, 32);
        format!("{}/{}", rem_32 / c, 32 / c)
    } else {
        String::new()
    };

    let mut parts = Vec::new();
    if feet > 0 {
        parts.push(format!("{feet}'"));
    }
    if whole_in > 0 && !frac_str.is_empty() {
        parts.push(format!("{whole_in} {frac_str}\""));
    } else if whole_in > 0 {
        parts.push(format!("{whole_in}\""));
    } else if !frac_str.is_empty() {
        parts.push(format!("{frac_str}\""));
    }

    format!("{sign}{}", parts.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-6, "{a} != {b}");
    }

    #[test]
    fn fractions_and_compounds() {
        approx(eval_to_inches("1/2\"").unwrap(), 0.5);
        approx(eval_to_inches("3/4\"").unwrap(), 0.75);
        approx(eval_to_inches("6 5/16\"").unwrap(), 6.3125);
        approx(eval_to_inches("10' 3/8\"").unwrap(), 120.375);
        approx(eval_to_inches("10' 6 3/4\"").unwrap(), 126.75);
        approx(eval_to_inches("5' 6\" + 2' 9\"").unwrap(), 99.0);
        approx(eval_to_inches("10' 3/8\" - 1/2\"").unwrap(), 119.875);
        approx(eval_to_inches("20' ÷ 16\"").unwrap(), 15.0);
        approx(eval_to_inches("100' + 10%").unwrap(), 1320.0);
        approx(eval_to_inches("2m 500mm").unwrap(), 2500.0 / 25.4);
        approx(eval_to_inches("2yrd").unwrap(), 72.0);
    }

    #[test]
    fn formatting_and_oc() {
        assert_eq!(format_measurement(99.0, false), "8' 3\"");
        assert_eq!(format_measurement(126.75, false), "10' 6 3/4\"");
        assert_eq!(format_measurement(11.999, false), "1'");
        assert_eq!(format_measurement(-33.0, false), "-2' 9\"");
        assert_eq!(format_measurement(2500.0 / 25.4, true), "2m 500mm");
        assert_eq!(format_measurement(-1500.0 / 25.4, true), "-1m 500mm");

        assert!(!has_explicit_division("10' 3/8\""));
        assert!(has_explicit_division("20' ÷ 16\""));

        let mut c = ConstructionEngine::default();
        c.input = "20'".into();
        c.calculate_oc();
        assert_eq!(c.input, "16 pcs");
    }
}
