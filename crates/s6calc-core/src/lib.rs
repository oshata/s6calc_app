pub mod construction;
pub mod converter;
pub mod graphing;
pub mod math;
pub mod programmer;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalcMode {
    Basic,
    Scientific,
    Programmer,
    Graphing,
    Convert,
    Construction,
}

impl CalcMode {
    pub const ALL: [CalcMode; 6] = [
        CalcMode::Basic,
        CalcMode::Scientific,
        CalcMode::Programmer,
        CalcMode::Graphing,
        CalcMode::Convert,
        CalcMode::Construction,
    ];

    pub fn label(self) -> &'static str {
        match self {
            CalcMode::Basic => "Basic",
            CalcMode::Scientific => "Scientific",
            CalcMode::Programmer => "Programming",
            CalcMode::Graphing => "Graphing",
            CalcMode::Convert => "Convert",
            CalcMode::Construction => "Construction",
        }
    }

    pub fn preferred_window_size(self) -> (f32, f32) {
        match self {
            CalcMode::Basic => (300.0, 460.0),
            CalcMode::Scientific => (640.0, 480.0),
            CalcMode::Programmer => (520.0, 560.0),
            CalcMode::Graphing => (380.0, 640.0),
            CalcMode::Convert => (310.0, 540.0),
            CalcMode::Construction => (640.0, 480.0),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    pub raw: String,
    pub mode: CalcMode,
}

impl HistoryEntry {
    pub fn display_text(&self) -> String {
        self.raw.replace('*', "×")
    }
}

pub fn format_number(val: f64) -> String {
    if !val.is_finite() {
        return "Error".to_string();
    }
    let cleaned = if val == 0.0 { 0.0 } else { val };
    let s = format!("{cleaned}");
    if s.len() <= 12 {
        return s;
    }
    if cleaned.abs() >= 1e12 || (cleaned != 0.0 && cleaned.abs() < 1e-6) {
        format!("{cleaned:.6e}")
    } else {
        let p = format!("{cleaned:.10}");
        p.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}
