#[derive(Debug, Clone)]
pub struct GraphingEngine {
    pub eq_left: String,
    pub eq_right: String,
    pub x_min: String,
    pub x_max: String,
    pub y_min: String,
    pub y_max: String,
}

impl Default for GraphingEngine {
    fn default() -> Self {
        Self {
            eq_left: "y".to_string(),
            eq_right: "sin(x)*x".to_string(),
            x_min: "-10".to_string(),
            x_max: "10".to_string(),
            y_min: "-10".to_string(),
            y_max: "10".to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PlotBounds {
    pub x_min: f64,
    pub x_max: f64,
    pub y_min: f64,
    pub y_max: f64,
}

impl GraphingEngine {
    pub fn bounds(&self) -> PlotBounds {
        let x_min = self.x_min.trim().parse::<f64>().unwrap_or(-10.0);
        let mut x_max = self.x_max.trim().parse::<f64>().unwrap_or(10.0);
        let y_min = self.y_min.trim().parse::<f64>().unwrap_or(-10.0);
        let mut y_max = self.y_max.trim().parse::<f64>().unwrap_or(10.0);
        if !x_min.is_finite() || !x_max.is_finite() || x_min >= x_max {
            x_max = x_min + 1.0;
        }
        if !y_min.is_finite() || !y_max.is_finite() || y_min >= y_max {
            y_max = y_min + 1.0;
        }
        PlotBounds {
            x_min,
            x_max,
            y_min,
            y_max,
        }
    }

    pub fn is_x_of_y(&self) -> bool {
        self.eq_left.trim().eq_ignore_ascii_case("x")
    }

    /// Sample continuous polyline segments in math coordinates `(x, y)`.
    pub fn sample_segments(&self, steps: usize) -> Vec<Vec<(f64, f64)>> {
        let b = self.bounds();
        let x_func = self.is_x_of_y();
        let Ok(tokens) = tokenize_graph(&self.eq_right) else {
            return Vec::new();
        };

        let mut segments: Vec<Vec<(f64, f64)>> = Vec::new();
        let mut current: Vec<(f64, f64)> = Vec::new();
        let count = steps.max(10);

        for i in 0..=count {
            let t = i as f64 / count as f64;
            let (x, y) = if x_func {
                let y = b.y_max - t * (b.y_max - b.y_min);
                match eval_graph_tokens(&tokens, 0.0, y) {
                    Ok(x) => (x, y),
                    Err(_) => {
                        if current.len() > 1 {
                            segments.push(std::mem::take(&mut current));
                        } else {
                            current.clear();
                        }
                        continue;
                    }
                }
            } else {
                let x = b.x_min + t * (b.x_max - b.x_min);
                match eval_graph_tokens(&tokens, x, 0.0) {
                    Ok(y) => (x, y),
                    Err(_) => {
                        if current.len() > 1 {
                            segments.push(std::mem::take(&mut current));
                        } else {
                            current.clear();
                        }
                        continue;
                    }
                }
            };

            // Break segment on non-finite values or huge asymptote jumps
            let y_span = (b.y_max - b.y_min).abs().max(1.0);
            let x_span = (b.x_max - b.x_min).abs().max(1.0);
            if !x.is_finite() || !y.is_finite() {
                if current.len() > 1 {
                    segments.push(std::mem::take(&mut current));
                } else {
                    current.clear();
                }
                continue;
            }
            if let Some(&(px, py)) = current.last() {
                if (!x_func && (y - py).abs() > y_span * 4.0)
                    || (x_func && (x - px).abs() > x_span * 4.0)
                {
                    if current.len() > 1 {
                        segments.push(std::mem::take(&mut current));
                    } else {
                        current.clear();
                    }
                }
            }
            current.push((x, y));
        }

        if current.len() > 1 {
            segments.push(current);
        }
        segments
    }

    pub fn history_entry(&self) -> String {
        format!(
            "P: {} = {}\nX: {} to {}\nY: {} to {}",
            self.eq_left.trim(),
            self.eq_right.trim(),
            self.x_min.trim(),
            self.x_max.trim(),
            self.y_min.trim(),
            self.y_max.trim()
        )
    }

    pub fn restore_from_history(&mut self, raw: &str) -> bool {
        if !raw.starts_with("P: ") {
            return false;
        }
        let lines: Vec<&str> = raw.lines().collect();
        if let Some(first) = lines.first() {
            if let Some((l, r)) = first.trim_start_matches("P: ").split_once('=') {
                self.eq_left = l.trim().to_string();
                self.eq_right = r.trim().to_string();
            }
        }
        if let Some(xline) = lines.get(1) {
            if let Some((min, max)) = xline.trim_start_matches("X: ").split_once(" to ") {
                self.x_min = min.trim().to_string();
                self.x_max = max.trim().to_string();
            }
        }
        if let Some(yline) = lines.get(2) {
            if let Some((min, max)) = yline.trim_start_matches("Y: ").split_once(" to ") {
                self.y_min = min.trim().to_string();
                self.y_max = max.trim().to_string();
            }
        }
        true
    }
}

#[derive(Debug, Clone)]
enum GTok {
    Num(f64),
    VarX,
    VarY,
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
}

fn tokenize_graph(src: &str) -> Result<Vec<GTok>, &'static str> {
    let chars: Vec<char> = src.replace('×', "*").replace('÷', "/").chars().collect();
    let mut raw = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        match c {
            '+' => {
                raw.push(GTok::Plus);
                i += 1;
            }
            '-' => {
                raw.push(GTok::Minus);
                i += 1;
            }
            '*' => {
                if i + 1 < chars.len() && chars[i + 1] == '*' {
                    raw.push(GTok::Caret);
                    i += 2;
                } else {
                    raw.push(GTok::Star);
                    i += 1;
                }
            }
            '/' => {
                raw.push(GTok::Slash);
                i += 1;
            }
            '^' => {
                raw.push(GTok::Caret);
                i += 1;
            }
            '(' => {
                raw.push(GTok::LParen);
                i += 1;
            }
            ')' => {
                raw.push(GTok::RParen);
                i += 1;
            }
            'π' => {
                raw.push(GTok::Num(std::f64::consts::PI));
                i += 1;
            }
            '0'..='9' | '.' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                let s: String = chars[start..i].iter().collect();
                let v = s.parse::<f64>().map_err(|_| "invalid number")?;
                raw.push(GTok::Num(v));
            }
            'a'..='z' | 'A'..='Z' => {
                let start = i;
                while i < chars.len() && chars[i].is_ascii_alphabetic() {
                    i += 1;
                }
                let ident: String = chars[start..i].iter().collect();
                match ident.to_ascii_lowercase().as_str() {
                    "x" => raw.push(GTok::VarX),
                    "y" => raw.push(GTok::VarY),
                    "pi" => raw.push(GTok::Num(std::f64::consts::PI)),
                    "e" => raw.push(GTok::Num(std::f64::consts::E)),
                    other => raw.push(GTok::Ident(other.to_string())),
                }
            }
            _ => return Err("unexpected char"),
        }
    }

    // Insert implicit multiplication (e.g. 2x, 3sin(x), )x, )( )
    let mut out = Vec::with_capacity(raw.len());
    for tok in raw {
        if let Some(prev) = out.last() {
            let prev_val = matches!(
                prev,
                GTok::Num(_) | GTok::VarX | GTok::VarY | GTok::RParen
            );
            let next_val = matches!(
                tok,
                GTok::Num(_) | GTok::VarX | GTok::VarY | GTok::Ident(_) | GTok::LParen
            );
            if prev_val && next_val {
                out.push(GTok::Star);
            }
        }
        out.push(tok);
    }

    Ok(out)
}

fn eval_graph_tokens(tokens: &[GTok], x: f64, y: f64) -> Result<f64, &'static str> {
    if tokens.is_empty() {
        return Err("empty");
    }
    struct P<'a> {
        tokens: &'a [GTok],
        pos: usize,
        x: f64,
        y: f64,
    }
    impl<'a> P<'a> {
        fn peek(&self) -> Option<&GTok> {
            self.tokens.get(self.pos)
        }
        fn next(&mut self) -> Option<&GTok> {
            let t = self.tokens.get(self.pos);
            if t.is_some() {
                self.pos += 1;
            }
            t
        }
        fn parse_expr(&mut self) -> Result<f64, &'static str> {
            let mut l = self.parse_term()?;
            loop {
                match self.peek() {
                    Some(GTok::Plus) => {
                        self.next();
                        l += self.parse_term()?;
                    }
                    Some(GTok::Minus) => {
                        self.next();
                        l -= self.parse_term()?;
                    }
                    _ => break,
                }
            }
            Ok(l)
        }
        fn parse_term(&mut self) -> Result<f64, &'static str> {
            let mut l = self.parse_power()?;
            loop {
                match self.peek() {
                    Some(GTok::Star) => {
                        self.next();
                        l *= self.parse_power()?;
                    }
                    Some(GTok::Slash) => {
                        self.next();
                        let r = self.parse_power()?;
                        if r == 0.0 {
                            return Err("div0");
                        }
                        l /= r;
                    }
                    _ => break,
                }
            }
            Ok(l)
        }
        fn parse_power(&mut self) -> Result<f64, &'static str> {
            let base = self.parse_unary()?;
            if matches!(self.peek(), Some(GTok::Caret)) {
                self.next();
                let exp = self.parse_power()?;
                Ok(base.powf(exp))
            } else {
                Ok(base)
            }
        }
        fn parse_unary(&mut self) -> Result<f64, &'static str> {
            match self.peek() {
                Some(GTok::Plus) => {
                    self.next();
                    self.parse_unary()
                }
                Some(GTok::Minus) => {
                    self.next();
                    Ok(-self.parse_unary()?)
                }
                _ => self.parse_primary(),
            }
        }
        fn parse_primary(&mut self) -> Result<f64, &'static str> {
            match self.next().cloned() {
                Some(GTok::Num(v)) => Ok(v),
                Some(GTok::VarX) => Ok(self.x),
                Some(GTok::VarY) => Ok(self.y),
                Some(GTok::LParen) => {
                    let v = self.parse_expr()?;
                    match self.next() {
                        Some(GTok::RParen) => Ok(v),
                        _ => Err("parens"),
                    }
                }
                Some(GTok::Ident(name)) => {
                    if !matches!(self.next(), Some(GTok::LParen)) {
                        return Err("expected (");
                    }
                    let arg = self.parse_expr()?;
                    if !matches!(self.next(), Some(GTok::RParen)) {
                        return Err("expected )");
                    }
                    Ok(match name.as_str() {
                        "sin" => arg.sin(),
                        "cos" => arg.cos(),
                        "tan" => arg.tan(),
                        "asin" => arg.asin(),
                        "acos" => arg.acos(),
                        "atan" => arg.atan(),
                        "sinh" => arg.sinh(),
                        "cosh" => arg.cosh(),
                        "tanh" => arg.tanh(),
                        "sqrt" => arg.sqrt(),
                        "cbrt" => arg.cbrt(),
                        "abs" => arg.abs(),
                        "log" | "log10" => arg.log10(),
                        "ln" => arg.ln(),
                        "exp" => arg.exp(),
                        _ => return Err("unknown fn"),
                    })
                }
                _ => Err("unexpected"),
            }
        }
    }

    let mut p = P {
        tokens,
        pos: 0,
        x,
        y,
    };
    let v = p.parse_expr()?;
    if p.pos < p.tokens.len() || !v.is_finite() {
        return Err("invalid");
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graph_sampling_works() {
        let g = GraphingEngine {
            eq_right: "2x + 1".into(),
            ..Default::default()
        };
        let segs = g.sample_segments(100);
        assert_eq!(segs.len(), 1);
        let first = segs[0][0];
        assert!((first.1 - (2.0 * first.0 + 1.0)).abs() < 1e-9);
    }
}
