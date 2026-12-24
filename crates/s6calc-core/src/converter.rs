use crate::math::eval_math;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConvertCategory {
    Angle,
    Area,
    Currency,
    Data,
    Energy,
    Force,
    Length,
    Power,
    Pressure,
    Speed,
    Temperature,
    Time,
    Volume,
    Weight,
}

impl ConvertCategory {
    pub const ALL: [ConvertCategory; 14] = [
        ConvertCategory::Angle,
        ConvertCategory::Area,
        ConvertCategory::Currency,
        ConvertCategory::Data,
        ConvertCategory::Energy,
        ConvertCategory::Force,
        ConvertCategory::Length,
        ConvertCategory::Power,
        ConvertCategory::Pressure,
        ConvertCategory::Speed,
        ConvertCategory::Temperature,
        ConvertCategory::Time,
        ConvertCategory::Volume,
        ConvertCategory::Weight,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ConvertCategory::Angle => "Angle",
            ConvertCategory::Area => "Area",
            ConvertCategory::Currency => "Currency",
            ConvertCategory::Data => "Data",
            ConvertCategory::Energy => "Energy",
            ConvertCategory::Force => "Force",
            ConvertCategory::Length => "Length",
            ConvertCategory::Power => "Power",
            ConvertCategory::Pressure => "Pressure",
            ConvertCategory::Speed => "Speed",
            ConvertCategory::Temperature => "Temperature",
            ConvertCategory::Time => "Time",
            ConvertCategory::Volume => "Volume",
            ConvertCategory::Weight => "Weight",
        }
    }

    pub fn units(self) -> &'static [(&'static str, f64)] {
        match self {
            ConvertCategory::Length => &[
                ("CM", 0.01),
                ("FT", 0.3048),
                ("IN", 0.0254),
                ("KM", 1000.0),
                ("M", 1.0),
                ("MI", 1609.34),
            ],
            ConvertCategory::Weight => &[
                ("G", 0.001),
                ("KG", 1.0),
                ("LB", 0.453592),
                ("OZ", 0.0283495),
            ],
            ConvertCategory::Area => &[
                ("AC", 4046.86),
                ("FT²", 0.092903),
                ("HA", 10000.0),
                ("KM²", 1_000_000.0),
                ("M²", 1.0),
                ("MI²", 2_589_988.11),
            ],
            ConvertCategory::Volume => &[
                ("CUP", 0.236588),
                ("GAL", 3.78541),
                ("L", 1.0),
                ("ML", 0.001),
                ("M³", 1000.0),
                ("PT", 0.473176),
                ("QT", 0.946353),
            ],
            ConvertCategory::Speed => &[
                ("KM/H", 0.277778),
                ("KNOT", 0.514444),
                ("M/S", 1.0),
                ("MPH", 0.44704),
            ],
            ConvertCategory::Temperature => &[("C", 1.0), ("F", 1.0), ("K", 1.0)],
            ConvertCategory::Time => &[
                ("DAY", 86400.0),
                ("HR", 3600.0),
                ("MIN", 60.0),
                ("S", 1.0),
                ("WK", 604800.0),
                ("YR", 31_536_000.0),
            ],
            ConvertCategory::Data => &[
                ("B", 1.0),
                ("GB", 1_073_741_824.0),
                ("KB", 1024.0),
                ("MB", 1_048_576.0),
                ("TB", 1_099_511_627_776.0),
            ],
            ConvertCategory::Energy => &[
                ("CAL", 4.184),
                ("EV", 1.60218e-19),
                ("J", 1.0),
                ("WH", 3600.0),
            ],
            ConvertCategory::Force => &[("KGF", 9.80665), ("LBF", 4.44822), ("N", 1.0)],
            ConvertCategory::Power => &[("HP", 745.7), ("KW", 1000.0), ("W", 1.0)],
            ConvertCategory::Pressure => &[
                ("ATM", 101325.0),
                ("BAR", 100000.0),
                ("PA", 1.0),
                ("PSI", 6894.76),
            ],
            ConvertCategory::Angle => &[("DEG", 1.0), ("GRAD", 0.9), ("RAD", 57.2958)],
            ConvertCategory::Currency => &[
                ("AUD", 0.665),
                ("CAD", 0.733),
                ("CHF", 1.095),
                ("CNY", 0.138),
                ("EUR", 1.082),
                ("GBP", 1.271),
                ("INR", 0.012),
                ("JPY", 0.00641),
                ("USD", 1.0),
            ],
        }
    }
}

#[derive(Debug, Clone)]
pub struct ConverterEngine {
    pub category: ConvertCategory,
    pub from_idx: usize,
    pub to_idx: usize,
}

impl Default for ConverterEngine {
    fn default() -> Self {
        Self {
            category: ConvertCategory::Length,
            from_idx: 0,
            to_idx: 1,
        }
    }
}

impl ConverterEngine {
    pub fn set_category(&mut self, cat: ConvertCategory) {
        self.category = cat;
        self.from_idx = 0;
        self.to_idx = if cat.units().len() > 1 { 1 } else { 0 };
    }

    pub fn from_unit(&self) -> &'static str {
        let u = self.category.units();
        u.get(self.from_idx).unwrap_or(&u[0]).0
    }

    pub fn to_unit(&self) -> &'static str {
        let u = self.category.units();
        u.get(self.to_idx).unwrap_or(&u[0]).0
    }

    pub fn swap(&mut self) {
        std::mem::swap(&mut self.from_idx, &mut self.to_idx);
    }

    pub fn convert_value(&self, val: f64) -> f64 {
        let units = self.category.units();
        let (from_name, from_factor) = units.get(self.from_idx).copied().unwrap_or(units[0]);
        let (to_name, to_factor) = units.get(self.to_idx).copied().unwrap_or(units[0]);

        if self.category == ConvertCategory::Temperature {
            let celsius = match from_name {
                "F" => (val - 32.0) * 5.0 / 9.0,
                "K" => val - 273.15,
                _ => val,
            };
            match to_name {
                "F" => celsius * 9.0 / 5.0 + 32.0,
                "K" => celsius + 273.15,
                _ => celsius,
            }
        } else {
            (val * from_factor) / to_factor
        }
    }

    pub fn format_output(&self, input: &str) -> String {
        let cleaned = input
            .trim()
            .trim_end_matches(|c| matches!(c, '+' | '-' | '*' | '/' | '×' | '÷'));
        let val = if cleaned.is_empty() {
            0.0
        } else {
            eval_math(cleaned).unwrap_or_else(|_| input.trim().parse::<f64>().unwrap_or(0.0))
        };
        let to_name = self.to_unit();
        if !val.is_finite() {
            return format!("0.00 {to_name}");
        }
        let out = self.convert_value(val);
        let formatted = if self.category == ConvertCategory::Currency {
            let prec = if out.abs() >= 10.0 { 2 } else { 3 };
            format!("{out:.prec$}")
        } else if out != 0.0 && out.abs() < 0.0001 {
            format!("{out:.4e}")
        } else {
            let s = format!("{out:.4}");
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        };
        format!("{formatted} {to_name}")
    }

    pub fn commit(&self, input: &str) -> (String, String) {
        let cleaned = input
            .trim()
            .trim_end_matches(|c| matches!(c, '+' | '-' | '*' | '/' | '×' | '÷'));
        let val = eval_math(cleaned).unwrap_or_else(|_| input.trim().parse::<f64>().unwrap_or(0.0));
        let res = self.format_output(input);
        let hist = format!("{val} {} = {res}", self.from_unit());
        (crate::format_number(val), hist)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length_and_temp() {
        let mut c = ConverterEngine::default();
        c.set_category(ConvertCategory::Length);
        c.from_idx = 1; // FT
        c.to_idx = 2; // IN
        assert!((c.convert_value(1.0) - 12.0).abs() < 1e-6);

        c.set_category(ConvertCategory::Temperature);
        c.from_idx = 0; // C
        c.to_idx = 1; // F
        assert!((c.convert_value(100.0) - 212.0).abs() < 1e-6);
    }
}
