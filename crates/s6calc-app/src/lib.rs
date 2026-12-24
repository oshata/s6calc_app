use eframe::egui;
use s6calc_core::{
    construction::ConstructionEngine,
    converter::{ConvertCategory, ConverterEngine},
    graphing::GraphingEngine,
    math::{MathEngine, SciFunc},
    programmer::{CharMode, ProgFunc, ProgrammerEngine},
    CalcMode, HistoryEntry,
};

const BLACK: egui::Color32 = egui::Color32::BLACK;
const WHITE: egui::Color32 = egui::Color32::WHITE;
const RETRO_BLUE: egui::Color32 = egui::Color32::from_rgb(0x33, 0x55, 0xCC);
const BTN_GRAY: egui::Color32 = egui::Color32::from_rgb(0xE0, 0xE0, 0xE0);
const MUTED_GRAY: egui::Color32 = egui::Color32::from_rgb(0x66, 0x66, 0x66);
const AXIS_GRAY: egui::Color32 = egui::Color32::from_rgb(0xAA, 0xAA, 0xAA);

pub struct S6CalcApp {
    pub mode: CalcMode,
    pub math: MathEngine,
    pub prog: ProgrammerEngine,
    pub graph: GraphingEngine,
    pub conv: ConverterEngine,
    pub conv_input: String,
    pub constr: ConstructionEngine,
    pub history: Vec<HistoryEntry>,
    pub selected_history: Option<usize>,
    pub show_history: bool,
    pub show_menu: bool,
    pub show_about: bool,
    theme_configured: bool,
    last_resized_mode: Option<CalcMode>,
    last_history_open: bool,
}

impl Default for S6CalcApp {
    fn default() -> Self {
        Self {
            mode: CalcMode::Basic,
            math: MathEngine::default(),
            prog: ProgrammerEngine::default(),
            graph: GraphingEngine::default(),
            conv: ConverterEngine::default(),
            conv_input: "0".to_string(),
            constr: ConstructionEngine::default(),
            history: Vec::new(),
            selected_history: None,
            show_history: false,
            show_menu: false,
            show_about: false,
            theme_configured: false,
            last_resized_mode: None,
            last_history_open: false,
        }
    }
}

impl S6CalcApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }

    fn log_history(&mut self, raw: String, mode: CalcMode) {
        self.history.insert(0, HistoryEntry { raw, mode });
        if self.history.len() > 200 {
            self.history.pop();
        }
        self.selected_history = Some(0);
    }

    fn set_mode(&mut self, next: CalcMode) {
        self.mode = next;
        self.show_menu = false;
        if next == CalcMode::Convert {
            self.conv_input = "0".to_string();
        }
    }

    fn clear_active(&mut self) {
        match self.mode {
            CalcMode::Basic | CalcMode::Scientific => self.math.clear(),
            CalcMode::Programmer => self.prog.clear(),
            CalcMode::Graphing => self.graph.eq_right.clear(),
            CalcMode::Convert => self.conv_input = "0".to_string(),
            CalcMode::Construction => self.constr.clear(),
        }
    }

    fn backspace_active(&mut self) {
        match self.mode {
            CalcMode::Basic | CalcMode::Scientific => self.math.backspace(),
            CalcMode::Programmer => self.prog.backspace(),
            CalcMode::Graphing => {
                self.graph.eq_right.pop();
            }
            CalcMode::Convert => {
                if self.conv_input == "Error" || self.conv_input.chars().count() <= 1 {
                    self.conv_input = "0".to_string();
                } else {
                    self.conv_input.pop();
                }
            }
            CalcMode::Construction => self.constr.backspace(),
        }
    }

    fn append_active(&mut self, s: &str) {
        match self.mode {
            CalcMode::Basic | CalcMode::Scientific => self.math.append(s),
            CalcMode::Programmer => self.prog.append(s),
            CalcMode::Graphing => self.graph.eq_right.push_str(s),
            CalcMode::Convert => {
                if (self.conv_input == "0" || self.conv_input == "Error") && s != "." {
                    if matches!(s, "+" | "*" | "/" | "%") {
                        self.conv_input.push_str(s);
                    } else {
                        self.conv_input = s.to_string();
                    }
                } else {
                    self.conv_input.push_str(s);
                }
            }
            CalcMode::Construction => self.constr.append(s),
        }
    }

    fn toggle_sign_active(&mut self) {
        match self.mode {
            CalcMode::Basic | CalcMode::Scientific => self.math.toggle_sign(),
            CalcMode::Programmer => self.prog.apply_func(ProgFunc::Neg),
            CalcMode::Convert => {
                if let Some(rest) = self.conv_input.strip_prefix('-') {
                    self.conv_input = rest.to_string();
                } else if self.conv_input != "0" {
                    self.conv_input.insert(0, '-');
                }
            }
            CalcMode::Construction => self.constr.toggle_sign(),
            CalcMode::Graphing => {}
        }
    }

    fn calculate_active(&mut self) {
        match self.mode {
            CalcMode::Basic | CalcMode::Scientific => {
                if let Some(h) = self.math.calculate() {
                    self.log_history(h, self.mode);
                }
            }
            CalcMode::Programmer => {
                if let Some(h) = self.prog.calculate() {
                    self.log_history(h, CalcMode::Programmer);
                }
            }
            CalcMode::Graphing => {
                let h = self.graph.history_entry();
                self.log_history(h, CalcMode::Graphing);
            }
            CalcMode::Convert => {
                let (next_in, h) = self.conv.commit(&self.conv_input);
                self.conv_input = next_in;
                self.log_history(h, CalcMode::Convert);
            }
            CalcMode::Construction => {
                if let Some(h) = self.constr.calculate() {
                    self.log_history(h, CalcMode::Construction);
                }
            }
        }
    }

    fn restore_selected_history(&mut self) {
        let Some(idx) = self.selected_history else {
            return;
        };
        let Some(entry) = self.history.get(idx).cloned() else {
            return;
        };
        if entry.raw.starts_with("P: ") {
            if self.graph.restore_from_history(&entry.raw) {
                self.mode = CalcMode::Graphing;
            }
            return;
        }
        let expr = if let Some((_, rhs_check)) = entry.raw.split_once(": ") {
            rhs_check
                .split_once('=')
                .map(|(a, _)| a.trim().to_string())
                .unwrap_or_else(|| rhs_check.to_string())
        } else if let Some((lhs, _)) = entry.raw.split_once('=') {
            lhs.trim().to_string()
        } else {
            entry.raw.clone()
        };

        self.mode = entry.mode;
        match entry.mode {
            CalcMode::Basic | CalcMode::Scientific => self.math.input = expr,
            CalcMode::Programmer => self.prog.input = expr,
            CalcMode::Convert => {
                self.conv_input = expr
                    .split_whitespace()
                    .next()
                    .unwrap_or("0")
                    .to_string();
            }
            CalcMode::Construction => self.constr.input = expr,
            CalcMode::Graphing => {}
        }
    }

    fn configure_retro_style(&mut self, ctx: &egui::Context) {
        if self.theme_configured {
            return;
        }
        self.theme_configured = true;
        ctx.set_theme(egui::Theme::Light);
        let mut style = (*ctx.style_of(egui::Theme::Light)).clone();
        style.visuals = egui::Visuals::light();
        style.visuals.override_text_color = Some(BLACK);
        style.visuals.panel_fill = WHITE;
        style.visuals.window_fill = WHITE;
        style.visuals.extreme_bg_color = WHITE;
        style.visuals.widgets.noninteractive.bg_fill = WHITE;
        style.visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.5, BLACK);
        style.visuals.widgets.inactive.bg_fill = WHITE;
        style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(2.0, BLACK);
        style.visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.5, BLACK);
        style.visuals.widgets.hovered.bg_fill = BTN_GRAY;
        style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(2.0, BLACK);
        style.visuals.widgets.active.bg_fill = BLACK;
        style.visuals.widgets.active.fg_stroke = egui::Stroke::new(1.5, WHITE);
        style.visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::ZERO;
        style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::ZERO;
        style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::ZERO;
        style.visuals.widgets.active.corner_radius = egui::CornerRadius::ZERO;
        style.visuals.widgets.open.corner_radius = egui::CornerRadius::ZERO;
        style.visuals.window_corner_radius = egui::CornerRadius::ZERO;
        style.visuals.selection.bg_fill = BLACK;
        style.visuals.selection.stroke = egui::Stroke::new(1.0, WHITE);
        style.spacing.item_spacing = egui::vec2(6.0, 6.0);
        style.spacing.button_padding = egui::vec2(4.0, 4.0);
        ctx.set_style_of(egui::Theme::Light, style);
    }

    fn handle_keyboard(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let events = ctx.input(|i| i.events.clone());
        for ev in events {
            match ev {
                egui::Event::Text(text) => {
                    for ch in text.chars() {
                        match ch {
                            '0'..='9' => {
                                if self.mode == CalcMode::Programmer {
                                    if ch.to_digit(self.prog.base).is_some() {
                                        let s = ch.to_string();
                                        self.prog.append(&s);
                                    }
                                } else {
                                    let s = ch.to_string();
                                    self.append_active(&s);
                                }
                            }
                            'a'..='f' | 'A'..='F' if self.mode == CalcMode::Programmer => {
                                if self.prog.base == 16 {
                                    self.prog.append(&ch.to_ascii_uppercase().to_string());
                                }
                            }
                            '.' | '+' | '-' | '*' | '/' | '(' | ')' | '%' => {
                                self.append_active(&ch.to_string());
                            }
                            '\'' | '"' if self.mode == CalcMode::Construction => {
                                self.constr.append(&ch.to_string());
                            }
                            '=' => self.calculate_active(),
                            _ => {}
                        }
                    }
                }
                egui::Event::Key {
                    key, pressed: true, ..
                } => match key {
                    egui::Key::Enter => self.calculate_active(),
                    egui::Key::Backspace => self.backspace_active(),
                    egui::Key::Escape => self.clear_active(),
                    _ => {}
                },
                _ => {}
            }
        }
    }

    fn sync_desktop_window_size(&mut self, ctx: &egui::Context) {
        if cfg!(target_os = "ios") {
            return;
        }
        if self.last_resized_mode == Some(self.mode) && self.last_history_open == self.show_history {
            return;
        }
        self.last_resized_mode = Some(self.mode);
        self.last_history_open = self.show_history;
        let (w, h) = self.mode.preferred_window_size();
        let total_w = if self.show_history { w + 270.0 } else { w + 28.0 };
        let total_h = h + 36.0;
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(total_w, total_h)));
    }

    fn retro_button(
        &self,
        ui: &mut egui::Ui,
        label: &str,
        size: egui::Vec2,
        font_size: f32,
        active: bool,
        enabled: bool,
        tint: egui::Color32,
    ) -> bool {
        let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
        let is_down = enabled && resp.is_pointer_button_down_on();
        let is_hover = enabled && resp.hovered();

        let (bg, fg) = if !enabled {
            (egui::Color32::from_gray(235), MUTED_GRAY)
        } else if is_down || active {
            (BLACK, WHITE)
        } else if is_hover {
            (BTN_GRAY, BLACK)
        } else {
            (tint, BLACK)
        };

        let painter = ui.painter();
        let draw_rect = if is_down {
            rect.translate(egui::vec2(2.0, 2.0))
        } else {
            // Hard retro drop shadow
            let shadow = rect.translate(egui::vec2(2.0, 2.0));
            painter.rect_filled(shadow, 0.0, if enabled { BLACK } else { AXIS_GRAY });
            rect
        };

        painter.rect_filled(draw_rect, 0.0, bg);
        painter.rect_stroke(
            draw_rect,
            0.0,
            egui::Stroke::new(2.0, if enabled { BLACK } else { AXIS_GRAY }),
            egui::StrokeKind::Inside,
        );
        painter.text(
            draw_rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::monospace(font_size),
            fg,
        );

        enabled && resp.clicked()
    }

    fn paint_dither_background(painter: &egui::Painter, rect: egui::Rect, bg: egui::Color32, dot: egui::Color32, step: f32) {
        painter.rect_filled(rect, 0.0, bg);
        // Lightweight retro checkerboard dither capped so huge displays stay instant
        if rect.width() * rect.height() > 3_000_000.0 && step < 4.0 {
            return;
        }
        let mut y = rect.top();
        let mut row = 0usize;
        while y < rect.bottom() {
            let mut x = rect.left() + if row % 2 == 0 { 0.0 } else { step };
            while x < rect.right() {
                painter.rect_filled(
                    egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(step, step)),
                    0.0,
                    dot,
                );
                x += step * 2.0;
            }
            y += step;
            row += 1;
        }
    }

    fn draw_title_bar(&mut self, ui: &mut egui::Ui) {
        let bar_h = 30.0;
        let (rect, _resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), bar_h), egui::Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, 0.0, BLACK);

        // Left close/reset box + minimize indicator
        let box_sz = 14.0;
        let close_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left() + 8.0, rect.center().y - box_sz / 2.0),
            egui::vec2(box_sz, box_sz),
        );
        let close_resp = ui.interact(close_rect, ui.scope_id().with("close_btn"), egui::Sense::click());
        p.rect_stroke(close_rect, 0.0, egui::Stroke::new(2.0, WHITE), egui::StrokeKind::Inside);
        if close_resp.clicked() {
            if cfg!(not(target_os = "ios")) {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }

        let min_rect = egui::Rect::from_min_size(
            egui::pos2(close_rect.right() + 6.0, rect.center().y - box_sz / 2.0),
            egui::vec2(box_sz, box_sz),
        );
        let min_resp = ui.interact(min_rect, ui.scope_id().with("min_btn"), egui::Sense::click());
        p.rect_stroke(min_rect, 0.0, egui::Stroke::new(2.0, WHITE), egui::StrokeKind::Inside);
        p.line_segment(
            [
                egui::pos2(min_rect.left() + 3.0, min_rect.center().y),
                egui::pos2(min_rect.right() - 3.0, min_rect.center().y),
            ],
            egui::Stroke::new(2.0, WHITE),
        );
        if min_resp.clicked() && cfg!(not(target_os = "ios")) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }

        // Right mode menu button
        let menu_rect = egui::Rect::from_min_size(
            egui::pos2(rect.right() - 8.0 - box_sz, rect.center().y - box_sz / 2.0),
            egui::vec2(box_sz, box_sz),
        );
        let menu_resp = ui.interact(menu_rect, ui.scope_id().with("menu_btn"), egui::Sense::click());
        p.rect_filled(menu_rect, 0.0, if self.show_menu { WHITE } else { BLACK });
        p.rect_stroke(menu_rect, 0.0, egui::Stroke::new(2.0, WHITE), egui::StrokeKind::Inside);
        let menu_fg = if self.show_menu { BLACK } else { WHITE };
        for dy in [-3.5, 0.0, 3.5] {
            p.line_segment(
                [
                    egui::pos2(menu_rect.left() + 3.0, menu_rect.center().y + dy),
                    egui::pos2(menu_rect.right() - 3.0, menu_rect.center().y + dy),
                ],
                egui::Stroke::new(1.5, menu_fg),
            );
        }
        if menu_resp.clicked() {
            self.show_menu = !self.show_menu;
        }

        // Center title text
        p.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            format!("S6 Calc — {}", self.mode.label()),
            egui::FontId::monospace(14.0),
            WHITE,
        );
    }

    fn draw_mode_strip(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
            for m in CalcMode::ALL {
                let active = self.mode == m;
                let w = match m {
                    CalcMode::Construction => 88.0,
                    CalcMode::Programmer => 80.0,
                    CalcMode::Scientific => 74.0,
                    _ => 60.0,
                };
                if self.retro_button(ui, m.label(), egui::vec2(w, 24.0), 11.0, active, true, WHITE) {
                    self.set_mode(m);
                }
            }
            if self.retro_button(
                ui,
                "Hist",
                egui::vec2(46.0, 24.0),
                11.0,
                self.show_history,
                true,
                BTN_GRAY,
            ) {
                self.show_history = !self.show_history;
            }
        });
    }

    fn draw_display_box(&self, ui: &mut egui::Ui, text: &str, sub: Option<&str>) {
        egui::Frame::new()
            .fill(WHITE)
            .stroke(egui::Stroke::new(2.0, BLACK))
            .inner_margin(egui::Margin::same(10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let display = text.replace('*', "×");
                    let shown = if self.mode == CalcMode::Construction {
                        display
                    } else {
                        display.replace('/', "÷")
                    };
                    let font_size = if shown.len() > 20 {
                        18.0
                    } else if shown.len() > 14 {
                        22.0
                    } else {
                        28.0
                    };
                    ui.label(
                        egui::RichText::new(shown)
                            .monospace()
                            .strong()
                            .size(font_size)
                            .color(BLACK),
                    );
                });
                if let Some(sub_line) = sub {
                    if !sub_line.is_empty() {
                        ui.separator();
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(sub_line)
                                    .monospace()
                                    .size(12.0)
                                    .color(BLACK),
                            );
                        });
                    }
                }
            });
    }

    fn draw_basic_keys(&mut self, ui: &mut egui::Ui) {
        let rows: [[(&str, &str); 4]; 5] = [
            [("⌫", "bs"), ("AC", "ac"), ("%", "%"), ("÷", "/")],
            [("7", "7"), ("8", "8"), ("9", "9"), ("×", "*")],
            [("4", "4"), ("5", "5"), ("6", "6"), ("-", "-")],
            [("1", "1"), ("2", "2"), ("3", "3"), ("+", "+")],
            [("+/-", "sign"), ("0", "0"), (".", "."), ("=", "eq")],
        ];
        self.draw_key_grid(ui, &rows, 44.0, 15.0);
    }

    fn draw_scientific_keys(&mut self, ui: &mut egui::Ui) {
        let rows: [[(&str, &str); 10]; 5] = [
            [
                ("(", "("), (")", ")"), ("mc", "mc"), ("m+", "m+"), ("m-", "m-"),
                ("mr", "mr"), ("⌫", "bs"), ("AC", "ac"), ("%", "%"), ("÷", "/"),
            ],
            [
                ("2nd", "2nd"), ("x²", "sq"), ("x³", "cu"), ("xʸ", "^"), ("eˣ", "exp"),
                ("10ˣ", "pow10"), ("7", "7"), ("8", "8"), ("9", "9"), ("×", "*"),
            ],
            [
                ("1/x", "inv"), ("√x", "sqrt"), ("∛x", "cbrt"), ("π", "π"), ("ln", "ln"),
                ("log", "log10"), ("4", "4"), ("5", "5"), ("6", "6"), ("-", "-"),
            ],
            [
                ("x!", "fact"), ("sin", "sin"), ("cos", "cos"), ("tan", "tan"), ("e", "e"),
                ("EE", "E"), ("1", "1"), ("2", "2"), ("3", "3"), ("+", "+"),
            ],
            [
                (if self.math.use_radians { "Rad" } else { "Deg" }, "rad"),
                ("sinh", "sinh"), ("cosh", "cosh"), ("tanh", "tanh"), ("Rand", "rand"),
                ("=", "eq"), ("+/-", "sign"), ("0", "0"), (".", "."), ("=", "eq"),
            ],
        ];
        let gap = 6.0;
        let cols = 10.0;
        let w = ((ui.available_width() - gap * (cols - 1.0)) / cols).max(32.0);
        for row in rows {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (lbl, act) in row {
                    let active = (act == "2nd" && self.math.second_mode)
                        || (act == "rad" && !self.math.use_radians);
                    if self.retro_button(ui, lbl, egui::vec2(w, 42.0), 12.0, active, true, WHITE) {
                        self.exec_key(act);
                    }
                }
            });
        }
    }

    fn draw_programmer_view(&mut self, ui: &mut egui::Ui) {
        // Controls row
        ui.horizontal(|ui| {
            let ascii_on = self.prog.char_mode == CharMode::Ascii;
            let uni_on = self.prog.char_mode == CharMode::Unicode;
            if self.retro_button(ui, "ASCII", egui::vec2(54.0, 24.0), 11.0, ascii_on, true, WHITE) {
                self.prog.toggle_char_mode(CharMode::Ascii);
            }
            if self.retro_button(ui, "Unicode", egui::vec2(66.0, 24.0), 11.0, uni_on, true, WHITE) {
                self.prog.toggle_char_mode(CharMode::Unicode);
            }
            if self.retro_button(ui, "Binary", egui::vec2(56.0, 24.0), 11.0, self.prog.show_binary, true, WHITE) {
                self.prog.toggle_binary();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                for b in [16u32, 10, 8] {
                    if self.retro_button(
                        ui,
                        &b.to_string(),
                        egui::vec2(32.0, 24.0),
                        11.0,
                        self.prog.base == b,
                        true,
                        WHITE,
                    ) {
                        self.prog.set_base(b);
                    }
                }
            });
        });

        let sub = if self.prog.show_binary {
            let [r1, r2] = self.prog.binary_rows();
            let cd = self.prog.char_display();
            if cd.is_empty() {
                format!("{r1}\n{r2}")
            } else {
                format!("{cd}\n{r1}\n{r2}")
            }
        } else {
            self.prog.char_display()
        };
        let input = self.prog.input.clone();
        self.draw_display_box(ui, &input, if sub.is_empty() { None } else { Some(&sub) });
        ui.add_space(6.0);

        let rows: [[(&str, &str, bool); 7]; 6] = [
            [("⌫", "bs", true), ("(", "(", true), (")", ")", true), ("D", "D", self.prog.base == 16), ("E", "E", self.prog.base == 16), ("F", "F", self.prog.base == 16), ("AC", "ac", true)],
            [("AND", "&", true), ("OR", "|", true), ("XOR", "^", true), ("A", "A", self.prog.base == 16), ("B", "B", self.prog.base == 16), ("C", "C", self.prog.base == 16), ("÷", "/", true)],
            [("NOR", "p_nor", true), ("<<", "<<", true), (">>", ">>", true), ("7", "7", true), ("8", "8", self.prog.base >= 10), ("9", "9", self.prog.base >= 10), ("×", "*", true)],
            [("NOT", "p_not", true), ("X<<Y", "p_shl", true), ("X>>Y", "p_shr", true), ("4", "4", true), ("5", "5", true), ("6", "6", true), ("-", "-", true)],
            [("NEG", "p_neg", true), ("RoL", "p_rol", true), ("RoR", "p_ror", true), ("1", "1", true), ("2", "2", true), ("3", "3", true), ("+", "+", true)],
            [("mod", "%", true), ("flip8", "p_f8", true), ("flip16", "p_f16", true), ("FF", "FF", self.prog.base == 16), ("0", "0", true), ("00", "00", true), ("=", "eq", true)],
        ];
        let gap = 6.0;
        let cols = 7.0;
        let w = ((ui.available_width() - gap * (cols - 1.0)) / cols).max(36.0);
        for row in rows {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (lbl, act, en) in row {
                    if self.retro_button(ui, lbl, egui::vec2(w, 40.0), 12.0, false, en, WHITE) {
                        self.exec_key(act);
                    }
                }
            });
        }
    }

    fn draw_graphing_view(&mut self, ui: &mut egui::Ui) {
        let canvas_w = ui.available_width().min(360.0);
        let canvas_h = canvas_w * 0.85;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(canvas_w, canvas_h), egui::Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, 0.0, WHITE);
        p.rect_stroke(rect, 0.0, egui::Stroke::new(2.0, BLACK), egui::StrokeKind::Inside);

        let b = self.graph.bounds();
        let to_screen = |x: f64, y: f64| -> egui::Pos2 {
            let sx = rect.left() + ((x - b.x_min) / (b.x_max - b.x_min)) as f32 * rect.width();
            let sy = rect.bottom() - ((y - b.y_min) / (b.y_max - b.y_min)) as f32 * rect.height();
            egui::pos2(sx, sy)
        };

        // Axes (at 0 if visible, otherwise center)
        let origin_x = if b.x_min <= 0.0 && b.x_max >= 0.0 {
            to_screen(0.0, 0.0).x
        } else {
            rect.center().x
        };
        let origin_y = if b.y_min <= 0.0 && b.y_max >= 0.0 {
            to_screen(0.0, 0.0).y
        } else {
            rect.center().y
        };
        p.line_segment(
            [egui::pos2(rect.left(), origin_y), egui::pos2(rect.right(), origin_y)],
            egui::Stroke::new(1.5, AXIS_GRAY),
        );
        p.line_segment(
            [egui::pos2(origin_x, rect.top()), egui::pos2(origin_x, rect.bottom())],
            egui::Stroke::new(1.5, AXIS_GRAY),
        );

        let clipped = p.with_clip_rect(rect.shrink(1.0));
        for seg in self.graph.sample_segments(canvas_w as usize) {
            let pts: Vec<egui::Pos2> = seg.into_iter().map(|(x, y)| to_screen(x, y)).collect();
            clipped.add(egui::Shape::line(pts, egui::Stroke::new(2.0, BLACK)));
        }

        // Bounds inputs
        ui.horizontal(|ui| {
            ui.label("X:");
            ui.add(egui::TextEdit::singleline(&mut self.graph.x_min).desired_width(42.0));
            ui.label("to");
            ui.add(egui::TextEdit::singleline(&mut self.graph.x_max).desired_width(42.0));
            ui.label("Y:");
            ui.add(egui::TextEdit::singleline(&mut self.graph.y_min).desired_width(42.0));
            ui.label("to");
            ui.add(egui::TextEdit::singleline(&mut self.graph.y_max).desired_width(42.0));
        });

        // Equation row
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.graph.eq_left).desired_width(30.0));
            ui.label("=");
            ui.add_sized(
                egui::vec2(ui.available_width(), 24.0),
                egui::TextEdit::singleline(&mut self.graph.eq_right),
            );
        });

        let rows: [[(&str, &str); 5]; 5] = [
            [("x", "x"), ("(", "("), (")", ")"), ("⌫", "bs"), ("AC", "ac")],
            [("sin", "sin("), ("7", "7"), ("8", "8"), ("9", "9"), ("÷", "/")],
            [("cos", "cos("), ("4", "4"), ("5", "5"), ("6", "6"), ("×", "*")],
            [("tan", "tan("), ("1", "1"), ("2", "2"), ("3", "3"), ("-", "-")],
            [("^", "^"), ("0", "0"), (".", "."), ("PLOT", "eq"), ("+", "+")],
        ];
        let gap = 6.0;
        let w = ((ui.available_width() - gap * 4.0) / 5.0).max(38.0);
        for row in rows {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (lbl, act) in row {
                    let bg = if act == "eq" { BTN_GRAY } else { WHITE };
                    if self.retro_button(ui, lbl, egui::vec2(w, 38.0), 12.0, false, true, bg) {
                        self.exec_key(act);
                    }
                }
            });
        }
    }

    fn draw_convert_view(&mut self, ui: &mut egui::Ui) {
        egui::ComboBox::from_id_salt("conv_cat")
            .selected_text(self.conv.category.label())
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for cat in ConvertCategory::ALL {
                    if ui.selectable_label(self.conv.category == cat, cat.label()).clicked() {
                        self.conv.set_category(cat);
                    }
                }
            });

        let units = self.conv.category.units();
        ui.horizontal(|ui| {
            let half = (ui.available_width() - 48.0) / 2.0;
            egui::ComboBox::from_id_salt("conv_from")
                .selected_text(self.conv.from_unit())
                .width(half)
                .show_ui(ui, |ui| {
                    for (i, (u, _)) in units.iter().enumerate() {
                        if ui.selectable_label(self.conv.from_idx == i, *u).clicked() {
                            self.conv.from_idx = i;
                        }
                    }
                });
            if self.retro_button(ui, "⇅", egui::vec2(34.0, 26.0), 13.0, false, true, BTN_GRAY) {
                self.conv.swap();
            }
            egui::ComboBox::from_id_salt("conv_to")
                .selected_text(self.conv.to_unit())
                .width(half)
                .show_ui(ui, |ui| {
                    for (i, (u, _)) in units.iter().enumerate() {
                        if ui.selectable_label(self.conv.to_idx == i, *u).clicked() {
                            self.conv.to_idx = i;
                        }
                    }
                });
        });

        let in_txt = format!("{} {}", self.conv_input, self.conv.from_unit());
        let out_txt = self.conv.format_output(&self.conv_input);
        self.draw_display_box(ui, &in_txt, Some(&format!("OUT: {out_txt}")));
        ui.add_space(6.0);

        let rows: [[(&str, &str); 4]; 5] = [
            [("AC", "ac"), ("⌫", "bs"), ("%", "%"), ("÷", "/")],
            [("7", "7"), ("8", "8"), ("9", "9"), ("×", "*")],
            [("4", "4"), ("5", "5"), ("6", "6"), ("-", "-")],
            [("1", "1"), ("2", "2"), ("3", "3"), ("+", "+")],
            [("+/-", "sign"), ("0", "0"), (".", "."), ("=", "eq")],
        ];
        self.draw_key_grid(ui, &rows, 44.0, 15.0);
    }

    fn draw_construction_view(&mut self, ui: &mut egui::Ui) {
        let input = self.constr.input.clone();
        self.draw_display_box(ui, &input, None);
        ui.add_space(6.0);

        let rows: [[(&str, &str); 8]; 5] = [
            [("⌫", "bs"), ("yrd", "yrd"), ("1/32", " 1/32\""), ("O.C", "c_oc"), ("(", "("), (")", ")"), ("AC", "ac"), ("÷", "÷")],
            [("cuYd", "c_cuyd"), ("ft", "'"), ("1/16", " 1/16\""), ("pi", "π"), ("7", "7"), ("8", "8"), ("9", "9"), ("×", "*")],
            [("cuM", "c_cum"), ("in", "\""), ("1/8", " 1/8\""), ("%", "%"), ("4", "4"), ("5", "5"), ("6", "6"), ("-", "-")],
            [("sqFt", "c_sqft"), ("m", "m"), ("1/4", " 1/4\""), ("/", "/"), ("1", "1"), ("2", "2"), ("3", "3"), ("+", "+")],
            [("sqM", "c_sqm"), ("mm", "mm"), ("1/2", " 1/2\""), ("+/-", "sign"), ("00", "00"), ("0", "0"), (".", "."), ("=", "eq")],
        ];
        let gap = 6.0;
        let cols = 8.0;
        let w = ((ui.available_width() - gap * (cols - 1.0)) / cols).max(34.0);
        for row in rows {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (lbl, act) in row {
                    let tint = if act.starts_with("c_") { BTN_GRAY } else { WHITE };
                    if self.retro_button(ui, lbl, egui::vec2(w, 42.0), 12.0, false, true, tint) {
                        self.exec_key(act);
                    }
                }
            });
        }
    }

    fn draw_key_grid<const C: usize, const R: usize>(
        &mut self,
        ui: &mut egui::Ui,
        rows: &[[(&str, &str); C]; R],
        h: f32,
        font_size: f32,
    ) {
        let gap = 6.0;
        let w = ((ui.available_width() - gap * (C as f32 - 1.0)) / C as f32).max(36.0);
        for row in rows {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for &(lbl, act) in row {
                    if self.retro_button(ui, lbl, egui::vec2(w, h), font_size, false, true, WHITE) {
                        self.exec_key(act);
                    }
                }
            });
        }
    }

    fn exec_key(&mut self, act: &str) {
        match act {
            "ac" => self.clear_active(),
            "bs" => self.backspace_active(),
            "sign" => self.toggle_sign_active(),
            "eq" => self.calculate_active(),
            "mc" => self.math.memory_clear(),
            "mr" => self.math.memory_recall(),
            "m+" => self.math.memory_add(),
            "m-" => self.math.memory_sub(),
            "2nd" => self.math.second_mode = !self.math.second_mode,
            "rad" => self.math.use_radians = !self.math.use_radians,
            "rand" => self.math.append_random(),
            "sq" => {
                self.math.apply_sci(SciFunc::Square);
            }
            "cu" => {
                self.math.apply_sci(SciFunc::Cube);
            }
            "exp" => {
                self.math.apply_sci(SciFunc::Exp);
            }
            "pow10" => {
                self.math.apply_sci(SciFunc::Pow10);
            }
            "inv" => {
                self.math.apply_sci(SciFunc::Reciprocal);
            }
            "sqrt" => {
                self.math.apply_sci(SciFunc::Sqrt);
            }
            "cbrt" => {
                self.math.apply_sci(SciFunc::Cbrt);
            }
            "ln" => {
                self.math.apply_sci(SciFunc::Ln);
            }
            "log10" => {
                self.math.apply_sci(SciFunc::Log10);
            }
            "fact" => {
                self.math.apply_sci(SciFunc::Factorial);
            }
            "sin" => {
                self.math.apply_sci(SciFunc::Sin);
            }
            "cos" => {
                self.math.apply_sci(SciFunc::Cos);
            }
            "tan" => {
                self.math.apply_sci(SciFunc::Tan);
            }
            "sinh" => {
                self.math.apply_sci(SciFunc::Sinh);
            }
            "cosh" => {
                self.math.apply_sci(SciFunc::Cosh);
            }
            "tanh" => {
                self.math.apply_sci(SciFunc::Tanh);
            }
            "p_nor" => self.prog.apply_func(ProgFunc::Nor),
            "p_not" => self.prog.apply_func(ProgFunc::Not),
            "p_shl" => self.prog.apply_func(ProgFunc::Shl),
            "p_shr" => self.prog.apply_func(ProgFunc::Shr),
            "p_neg" => self.prog.apply_func(ProgFunc::Neg),
            "p_rol" => self.prog.apply_func(ProgFunc::Rol),
            "p_ror" => self.prog.apply_func(ProgFunc::Ror),
            "p_f8" => self.prog.flip_bytes(8),
            "p_f16" => self.prog.flip_bytes(16),
            "c_sqft" => {
                if let Some(h) = self.constr.calculate_sqft() {
                    self.log_history(h, CalcMode::Construction);
                }
            }
            "c_sqm" => {
                if let Some(h) = self.constr.calculate_sqm() {
                    self.log_history(h, CalcMode::Construction);
                }
            }
            "c_cuyd" => {
                if let Some(h) = self.constr.calculate_cuyd() {
                    self.log_history(h, CalcMode::Construction);
                }
            }
            "c_cum" => {
                if let Some(h) = self.constr.calculate_cum() {
                    self.log_history(h, CalcMode::Construction);
                }
            }
            "c_oc" => {
                if let Some(h) = self.constr.calculate_oc() {
                    self.log_history(h, CalcMode::Construction);
                }
            }
            other => self.append_active(other),
        }
    }

    fn draw_history_panel(&mut self, ui: &mut egui::Ui) {
        egui::Frame::new()
            .fill(WHITE)
            .stroke(egui::Stroke::new(2.0, BLACK))
            .show(ui, |ui| {
                ui.set_width(240.0);
                // Header
                let (hrect, _) =
                    ui.allocate_exact_size(egui::vec2(ui.available_width(), 28.0), egui::Sense::hover());
                ui.painter().rect_filled(hrect, 0.0, BLACK);
                ui.painter().text(
                    hrect.center(),
                    egui::Align2::CENTER_CENTER,
                    "History",
                    egui::FontId::monospace(14.0),
                    WHITE,
                );

                egui::Frame::new()
                    .fill(WHITE)
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .max_height(320.0)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                for (idx, entry) in self.history.iter().enumerate() {
                                    let selected = self.selected_history == Some(idx);
                                    let resp = ui.selectable_label(
                                        selected,
                                        egui::RichText::new(entry.display_text()).monospace().size(12.0),
                                    );
                                    if resp.clicked() {
                                        self.selected_history = Some(idx);
                                    }
                                }
                                if self.history.is_empty() {
                                    ui.label(
                                        egui::RichText::new("(empty)")
                                            .monospace()
                                            .size(12.0)
                                            .color(MUTED_GRAY),
                                    );
                                }
                            });
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            if self.retro_button(ui, "Restore", egui::vec2(104.0, 32.0), 12.0, false, true, WHITE) {
                                self.restore_selected_history();
                            }
                            if self.retro_button(ui, "Clear", egui::vec2(104.0, 32.0), 12.0, false, true, WHITE) {
                                if let Some(idx) = self.selected_history {
                                    if idx < self.history.len() {
                                        self.history.remove(idx);
                                    }
                                    self.selected_history = None;
                                } else {
                                    self.history.clear();
                                }
                            }
                        });
                    });
            });
    }
}

impl eframe::App for S6CalcApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.configure_retro_style(&ctx);
        self.handle_keyboard(&ctx);
        self.sync_desktop_window_size(&ctx);

        let bg_rect = ui.max_rect();
        Self::paint_dither_background(
            ui.painter(),
            bg_rect,
            RETRO_BLUE,
            egui::Color32::from_rgba_unmultiplied(0, 0, 0, 64),
            4.0,
        );

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(egui::Color32::TRANSPARENT).inner_margin(egui::Margin::same(10)))
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    // Main calculator window frame
                    egui::Frame::new()
                        .fill(WHITE)
                        .stroke(egui::Stroke::new(2.0, BLACK))
                        .show(ui, |ui| {
                            let (w, _) = self.mode.preferred_window_size();
                            let target_w = if cfg!(target_os = "ios") {
                                ui.available_width()
                            } else {
                                w.min(ui.available_width())
                            };
                            ui.set_width(target_w);

                            self.draw_title_bar(ui);

                            if self.show_menu {
                                egui::Frame::new()
                                    .fill(WHITE)
                                    .stroke(egui::Stroke::new(2.0, BLACK))
                                    .inner_margin(egui::Margin::same(6))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        self.draw_mode_strip(ui);
                                        if self.retro_button(
                                            ui,
                                            "About S6 Calc",
                                            egui::vec2(120.0, 24.0),
                                            11.0,
                                            false,
                                            true,
                                            BTN_GRAY,
                                        ) {
                                            self.show_about = true;
                                            self.show_menu = false;
                                        }
                                    });
                            }

                            egui::Frame::new()
                                .fill(WHITE)
                                .inner_margin(egui::Margin::same(12))
                                .show(ui, |ui| {
                                    if cfg!(target_os = "ios") {
                                        self.draw_mode_strip(ui);
                                        ui.add_space(6.0);
                                    }

                                    match self.mode {
                                        CalcMode::Basic => {
                                            let input = self.math.input.clone();
                                            self.draw_display_box(ui, &input, None);
                                            ui.add_space(8.0);
                                            self.draw_basic_keys(ui);
                                        }
                                        CalcMode::Scientific => {
                                            let input = self.math.input.clone();
                                            let sub = if self.math.memory != 0.0 {
                                                Some(format!("M: {}", self.math.memory))
                                            } else {
                                                None
                                            };
                                            self.draw_display_box(ui, &input, sub.as_deref());
                                            ui.add_space(8.0);
                                            self.draw_scientific_keys(ui);
                                        }
                                        CalcMode::Programmer => self.draw_programmer_view(ui),
                                        CalcMode::Graphing => self.draw_graphing_view(ui),
                                        CalcMode::Convert => self.draw_convert_view(ui),
                                        CalcMode::Construction => self.draw_construction_view(ui),
                                    }
                                });
                        });

                    if self.show_history {
                        ui.add_space(8.0);
                        self.draw_history_panel(ui);
                    }
                });
            });

        if self.show_about {
            egui::Window::new("About S6 Calc")
                .collapsible(false)
                .resizable(false)
                .show(&ctx, |ui| {
                    ui.label(egui::RichText::new("S6 Calc v2.0.0").monospace().strong().size(16.0));
                    ui.label(egui::RichText::new("Pure-Rust Native (egui / eframe)").monospace());
                    ui.label(egui::RichText::new("By Luke Rose 2026 — MIT License").monospace());
                    if ui.button("OK").clicked() {
                        self.show_about = false;
                    }
                });
        }
    }
}

pub fn run_native_app() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("S6 Calc")
            .with_inner_size([328.0, 496.0])
            .with_resizable(true),
        ..Default::default()
    };
    eframe::run_native(
        "S6 Calc",
        options,
        Box::new(|cc| Ok(Box::new(S6CalcApp::new(cc)))),
    )
}

#[cfg(target_os = "ios")]
#[no_mangle]
pub extern "C" fn s6calc_run_ios() {
    let _ = eframe::run_native(
        "S6 Calc",
        eframe::NativeOptions::default(),
        Box::new(|cc| Ok(Box::new(S6CalcApp::new(cc)))),
    );
}
