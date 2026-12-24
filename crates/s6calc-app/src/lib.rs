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
const RETRO_BLUE_DARK: egui::Color32 = egui::Color32::from_rgb(0x22, 0x3A, 0x99);
const BTN_GRAY: egui::Color32 = egui::Color32::from_rgb(0xE0, 0xE0, 0xE0);
const MUTED_GRAY: egui::Color32 = egui::Color32::from_rgb(0x55, 0x55, 0x55);
const AXIS_GRAY: egui::Color32 = egui::Color32::from_rgb(0xAA, 0xAA, 0xAA);

const CARD_SHADOW: f32 = 6.0;
const BTN_SHADOW: f32 = 3.0;
const BORDER_W: f32 = 2.0;
const TITLE_BAR_H: f32 = 28.0;
const BODY_PAD: f32 = 16.0;
const HISTORY_W: f32 = 260.0;
const HISTORY_GAP: f32 = 10.0;

const CARD_RADIUS: egui::CornerRadius = egui::CornerRadius {
    nw: 8,
    ne: 8,
    sw: 0,
    se: 0,
};
const TITLE_RADIUS: egui::CornerRadius = egui::CornerRadius {
    nw: 6,
    ne: 6,
    sw: 0,
    se: 0,
};

#[cfg(not(target_os = "ios"))]
struct SnapshotRunner {
    dir: std::path::PathBuf,
    step: usize,
    wait_frames: u32,
    in_flight: bool,
    done: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

#[cfg(not(target_os = "ios"))]
impl SnapshotRunner {
    const SHOTS: [(&'static str, CalcMode, bool, bool); 8] = [
        ("basic", CalcMode::Basic, false, false),
        ("basic_menu", CalcMode::Basic, false, true),
        ("basic_history", CalcMode::Basic, true, false),
        ("scientific", CalcMode::Scientific, false, false),
        ("programmer", CalcMode::Programmer, false, false),
        ("graphing", CalcMode::Graphing, false, false),
        ("convert", CalcMode::Convert, false, false),
        ("construction", CalcMode::Construction, false, false),
    ];

    fn from_env() -> Option<Self> {
        let dir = std::env::var_os("S6CALC_SNAPSHOT_DIR")?;
        let path = std::path::PathBuf::from(dir);
        let _ = std::fs::create_dir_all(&path);
        Some(Self {
            dir: path,
            step: 0,
            wait_frames: 0,
            in_flight: false,
            done: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
        })
    }
}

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
    bw_dither_tex: Option<egui::TextureHandle>,
    blue_dither_tex: Option<egui::TextureHandle>,
    last_resized_mode: Option<CalcMode>,
    last_history_open: bool,
    last_menu_rect: egui::Rect,
    #[cfg(not(target_os = "ios"))]
    snapshot: Option<SnapshotRunner>,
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
            bw_dither_tex: None,
            blue_dither_tex: None,
            last_resized_mode: None,
            last_history_open: false,
            last_menu_rect: egui::Rect::NOTHING,
            #[cfg(not(target_os = "ios"))]
            snapshot: None,
        }
    }
}

impl S6CalcApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        #[cfg(not(target_os = "ios"))]
        let mut app = Self::default();
        #[cfg(target_os = "ios")]
        let app = Self::default();
        #[cfg(not(target_os = "ios"))]
        if let Some(runner) = SnapshotRunner::from_env() {
            app.snapshot = Some(runner);
            app.history = vec![
                HistoryEntry {
                    raw: "12 * 8 = 96".to_string(),
                    mode: CalcMode::Basic,
                },
                HistoryEntry {
                    raw: "42 + 58 = 100".to_string(),
                    mode: CalcMode::Basic,
                },
            ];
            app.selected_history = Some(0);
        }
        app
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
        style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(BORDER_W, BLACK);
        style.visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.5, BLACK);
        style.visuals.widgets.hovered.bg_fill = BTN_GRAY;
        style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(BORDER_W, BLACK);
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
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(4.0, 4.0);
        ctx.set_style_of(egui::Theme::Light, style);
    }

    fn ensure_dither_textures(&mut self, ctx: &egui::Context) {
        let opts = egui::TextureOptions {
            magnification: egui::TextureFilter::Nearest,
            minification: egui::TextureFilter::Nearest,
            wrap_mode: egui::TextureWrapMode::Repeat,
            mipmap_mode: None,
        };
        if self.bw_dither_tex.is_none() {
            let mut pixels = Vec::with_capacity(16);
            for y in 0..4 {
                for x in 0..4 {
                    let is_black = ((x / 2) + (y / 2)) % 2 == 0;
                    pixels.push(if is_black { BLACK } else { WHITE });
                }
            }
            let img = egui::ColorImage::new([4, 4], pixels);
            self.bw_dither_tex = Some(ctx.load_texture("os9_bw_dither", img, opts));
        }
        if self.blue_dither_tex.is_none() {
            let mut pixels = Vec::with_capacity(16);
            for y in 0..4 {
                for x in 0..4 {
                    let is_dark = ((x / 2) + (y / 2)) % 2 == 0;
                    pixels.push(if is_dark { RETRO_BLUE_DARK } else { RETRO_BLUE });
                }
            }
            let img = egui::ColorImage::new([4, 4], pixels);
            self.blue_dither_tex = Some(ctx.load_texture("os9_blue_dither", img, opts));
        }
    }

    fn paint_tiled_dither(
        painter: &egui::Painter,
        rect: egui::Rect,
        tex: &egui::TextureHandle,
    ) {
        if rect.width() <= 0.0 || rect.height() <= 0.0 {
            return;
        }
        let uv = egui::Rect::from_min_max(
            egui::pos2(0.0, 0.0),
            egui::pos2(rect.width() / 4.0, rect.height() / 4.0),
        );
        painter.image(tex.id(), rect, uv, WHITE);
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
                    egui::Key::Escape => {
                        if self.show_menu {
                            self.show_menu = false;
                        } else if self.show_about {
                            self.show_about = false;
                        } else {
                            self.clear_active();
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }

    fn step_snapshot(&mut self, ctx: &egui::Context) {
        #[cfg(not(target_os = "ios"))]
        {
            use std::sync::atomic::Ordering;
            let Some(runner) = self.snapshot.as_mut() else {
                return;
            };
            if runner.step >= SnapshotRunner::SHOTS.len() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
            if runner.in_flight {
                if runner.done.load(Ordering::SeqCst) {
                    runner.in_flight = false;
                    runner.done.store(false, Ordering::SeqCst);
                    runner.wait_frames = 0;
                    runner.step += 1;
                    if runner.step >= SnapshotRunner::SHOTS.len() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        return;
                    }
                    let (_, next_mode, next_hist, next_menu) = SnapshotRunner::SHOTS[runner.step];
                    self.mode = next_mode;
                    self.show_history = next_hist;
                    self.show_menu = next_menu;
                }
                ctx.request_repaint();
                return;
            }
            let (name, mode, show_hist, show_menu) = SnapshotRunner::SHOTS[runner.step];
            self.mode = mode;
            self.show_history = show_hist;
            self.show_menu = show_menu;
            if runner.wait_frames < 6 {
                runner.wait_frames += 1;
                ctx.request_repaint();
                return;
            }
            runner.in_flight = true;
            runner.done.store(false, Ordering::SeqCst);
            let done_flag = runner.done.clone();
            let out_path = runner.dir.join(format!("{name}.pam"));
            let ctx_cb = ctx.clone();
            ctx.request_screenshot(move |img| {
                let w = img.width();
                let h = img.height();
                let header = format!(
                    "P7\nWIDTH {w}\nHEIGHT {h}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n"
                );
                let mut bytes = Vec::with_capacity(header.len() + img.as_raw().len());
                bytes.extend_from_slice(header.as_bytes());
                bytes.extend_from_slice(img.as_raw());
                let _ = std::fs::write(out_path, bytes);
                done_flag.store(true, Ordering::SeqCst);
                ctx_cb.request_repaint();
            });
            ctx.request_repaint();
        }
        #[cfg(target_os = "ios")]
        let _ = ctx;
    }

    fn sync_desktop_window_size(&mut self, ctx: &egui::Context) {
        if cfg!(target_os = "ios") {
            return;
        }
        if self.last_resized_mode == Some(self.mode)
            && self.last_history_open == self.show_history
        {
            return;
        }
        self.last_resized_mode = Some(self.mode);
        self.last_history_open = self.show_history;
        let (w, h) = self.mode.preferred_window_size();
        let total_w = if self.show_history {
            w + HISTORY_GAP + HISTORY_W + CARD_SHADOW
        } else {
            w + CARD_SHADOW
        };
        let total_h = h + CARD_SHADOW;
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
            total_w, total_h,
        )));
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
            (egui::Color32::from_gray(236), egui::Color32::from_gray(165))
        } else if is_down || active {
            (BLACK, WHITE)
        } else if is_hover {
            (BTN_GRAY, BLACK)
        } else {
            (tint, BLACK)
        };

        let painter = ui.painter();
        let draw_rect = if is_down {
            rect.translate(egui::vec2(BTN_SHADOW, BTN_SHADOW))
        } else {
            let shadow_off = if enabled { BTN_SHADOW } else { 1.0 };
            let shadow = rect.translate(egui::vec2(shadow_off, shadow_off));
            painter.rect_filled(
                shadow,
                egui::CornerRadius::ZERO,
                if enabled { BLACK } else { AXIS_GRAY },
            );
            rect
        };

        painter.rect_filled(draw_rect, egui::CornerRadius::ZERO, bg);
        painter.rect_stroke(
            draw_rect,
            egui::CornerRadius::ZERO,
            egui::Stroke::new(BORDER_W, if enabled { BLACK } else { AXIS_GRAY }),
            egui::StrokeKind::Inside,
        );
        if label == "⌫" {
            // Vector backspace icon (works identically without font glyph fallback on iOS/Linux/macOS)
            let c = draw_rect.center();
            let s = (font_size * 0.45).clamp(4.5, 7.0);
            let pts = vec![
                egui::pos2(c.x - s * 1.3, c.y),
                egui::pos2(c.x - s * 0.5, c.y - s * 0.85),
                egui::pos2(c.x + s * 1.2, c.y - s * 0.85),
                egui::pos2(c.x + s * 1.2, c.y + s * 0.85),
                egui::pos2(c.x - s * 0.5, c.y + s * 0.85),
            ];
            painter.add(egui::Shape::closed_line(pts, egui::Stroke::new(1.5, fg)));
            let x_off = s * 0.35;
            let xs = s * 0.38;
            painter.line_segment(
                [egui::pos2(c.x + x_off - xs, c.y - xs), egui::pos2(c.x + x_off + xs, c.y + xs)],
                egui::Stroke::new(1.5, fg),
            );
            painter.line_segment(
                [egui::pos2(c.x + x_off + xs, c.y - xs), egui::pos2(c.x + x_off - xs, c.y + xs)],
                egui::Stroke::new(1.5, fg),
            );
        } else {
            painter.text(
                draw_rect.center(),
                egui::Align2::CENTER_CENTER,
                label,
                egui::FontId::monospace(font_size),
                fg,
            );
        }

        enabled && resp.clicked()
    }

    fn draw_card_chrome(
        painter: &egui::Painter,
        card_rect: egui::Rect,
        dither_tex: Option<&egui::TextureHandle>,
    ) {
        // 6px hard black offset shadow
        let shadow_rect = card_rect.translate(egui::vec2(CARD_SHADOW, CARD_SHADOW));
        painter.rect_filled(shadow_rect, CARD_RADIUS, BLACK);

        // White backing behind rounded top corners & outer frame
        painter.rect_filled(card_rect, CARD_RADIUS, WHITE);

        // Checkerboard dither inside body below title bar
        let body_rect = egui::Rect::from_min_max(
            egui::pos2(card_rect.left() + BORDER_W, card_rect.top() + TITLE_BAR_H + BORDER_W),
            egui::pos2(card_rect.right() - BORDER_W, card_rect.bottom() - BORDER_W),
        );
        if let Some(tex) = dither_tex {
            Self::paint_tiled_dither(painter, body_rect, tex);
        }

        // Crisp 2px outer border
        painter.rect_stroke(
            card_rect,
            CARD_RADIUS,
            egui::Stroke::new(BORDER_W, BLACK),
            egui::StrokeKind::Inside,
        );
    }

    fn draw_title_bar(&mut self, ui: &mut egui::Ui, width: f32) -> egui::Rect {
        let bar_h = TITLE_BAR_H + BORDER_W;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, bar_h), egui::Sense::hover());
        let p = ui.painter();
        let bar_fill_rect = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 1.0, rect.top() + 1.0),
            egui::pos2(rect.right() - 1.0, rect.bottom() - 1.0),
        );
        p.rect_filled(bar_fill_rect, TITLE_RADIUS, BLACK);
        // Bottom separator line
        p.line_segment(
            [
                egui::pos2(rect.left(), rect.bottom() - 1.0),
                egui::pos2(rect.right(), rect.bottom() - 1.0),
            ],
            egui::Stroke::new(BORDER_W, BLACK),
        );

        let box_sz = 14.0;
        let center_y = rect.top() + TITLE_BAR_H * 0.5 + 1.0;

        // Left close box (empty white-bordered square)
        let close_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left() + 10.0, center_y - box_sz * 0.5),
            egui::vec2(box_sz, box_sz),
        );
        let close_resp = ui.interact(
            close_rect,
            ui.scope_id().with("os9_close_btn"),
            egui::Sense::click(),
        );
        let close_down = close_resp.is_pointer_button_down_on();
        p.rect_filled(
            close_rect,
            egui::CornerRadius::ZERO,
            if close_down { WHITE } else { BLACK },
        );
        p.rect_stroke(
            close_rect,
            egui::CornerRadius::ZERO,
            egui::Stroke::new(BORDER_W, WHITE),
            egui::StrokeKind::Inside,
        );
        if close_resp.clicked() && cfg!(not(target_os = "ios")) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }

        // Left minimize box (short white bar near top-left/center, matching s6_calc.png)
        let min_rect = egui::Rect::from_min_size(
            egui::pos2(close_rect.right() + 6.0, center_y - box_sz * 0.5),
            egui::vec2(box_sz, box_sz),
        );
        let min_resp = ui.interact(
            min_rect,
            ui.scope_id().with("os9_min_btn"),
            egui::Sense::click(),
        );
        let min_down = min_resp.is_pointer_button_down_on();
        p.rect_filled(
            min_rect,
            egui::CornerRadius::ZERO,
            if min_down { WHITE } else { BLACK },
        );
        p.rect_stroke(
            min_rect,
            egui::CornerRadius::ZERO,
            egui::Stroke::new(BORDER_W, WHITE),
            egui::StrokeKind::Inside,
        );
        let dash_color = if min_down { BLACK } else { WHITE };
        p.line_segment(
            [
                egui::pos2(min_rect.left() + 3.0, min_rect.top() + 4.0),
                egui::pos2(min_rect.left() + 9.0, min_rect.top() + 4.0),
            ],
            egui::Stroke::new(1.5, dash_color),
        );
        if min_resp.clicked() && cfg!(not(target_os = "ios")) {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }

        // Right menu box (clean empty white-bordered square, matching s6_calc.png)
        let menu_rect = egui::Rect::from_min_size(
            egui::pos2(rect.right() - 10.0 - box_sz, center_y - box_sz * 0.5),
            egui::vec2(box_sz, box_sz),
        );
        let menu_resp = ui.interact(
            menu_rect,
            ui.scope_id().with("os9_menu_btn"),
            egui::Sense::click(),
        );
        let menu_active = self.show_menu || menu_resp.is_pointer_button_down_on();
        p.rect_filled(
            menu_rect,
            egui::CornerRadius::ZERO,
            if menu_active { WHITE } else { BLACK },
        );
        p.rect_stroke(
            menu_rect,
            egui::CornerRadius::ZERO,
            egui::Stroke::new(BORDER_W, WHITE),
            egui::StrokeKind::Inside,
        );
        if menu_resp.clicked() {
            self.show_menu = !self.show_menu;
        }

        // Draggable title region (strictly between min_rect and menu_rect)
        let drag_rect = egui::Rect::from_min_max(
            egui::pos2(min_rect.right() + 4.0, rect.top()),
            egui::pos2(menu_rect.left() - 4.0, rect.bottom()),
        );
        let drag_resp = ui.interact(
            drag_rect,
            ui.scope_id().with("os9_title_drag"),
            egui::Sense::click_and_drag(),
        );
        if cfg!(not(target_os = "ios"))
            && drag_resp.drag_started_by(egui::PointerButton::Primary)
        {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }

        // Centered bold white monospace title
        p.text(
            egui::pos2(rect.center().x, center_y),
            egui::Align2::CENTER_CENTER,
            "S6 Calc",
            egui::FontId::monospace(16.0),
            WHITE,
        );

        menu_rect
    }

    fn draw_mode_dropdown(&mut self, ctx: &egui::Context, menu_rect: egui::Rect) {
        if !self.show_menu {
            return;
        }
        let menu_w = 160.0;
        let row_h = 28.0;
        let items_count = CalcMode::ALL.len() + 2; // 6 modes + History + About
        let divider_h = 2.0;
        let total_h = items_count as f32 * row_h + divider_h + BORDER_W * 2.0;
        let menu_pos = egui::pos2((menu_rect.right() - menu_w).max(4.0), menu_rect.bottom() + 4.0);
        let area_rect = egui::Rect::from_min_size(menu_pos, egui::vec2(menu_w, total_h));

        let mut clicked_any = false;
        let area_resp = egui::Area::new(egui::Id::unique("os9_mode_menu"))
            .order(egui::Order::Foreground)
            .fade_in(false)
            .fixed_pos(menu_pos)
            .show(ctx, |ui| {
                let (outer_rect, _) =
                    ui.allocate_exact_size(egui::vec2(menu_w, total_h), egui::Sense::hover());
                let p = ui.painter();
                // 3px hard black drop shadow
                p.rect_filled(
                    outer_rect.translate(egui::vec2(3.0, 3.0)),
                    egui::CornerRadius::ZERO,
                    BLACK,
                );
                // White fill + 2px black border
                p.rect_filled(outer_rect, egui::CornerRadius::ZERO, WHITE);
                p.rect_stroke(
                    outer_rect,
                    egui::CornerRadius::ZERO,
                    egui::Stroke::new(BORDER_W, BLACK),
                    egui::StrokeKind::Inside,
                );

                let mut y = outer_rect.top() + BORDER_W;
                let inner_l = outer_rect.left() + BORDER_W;
                let inner_w = outer_rect.width() - BORDER_W * 2.0;

                for mode in CalcMode::ALL {
                    let r = egui::Rect::from_min_size(egui::pos2(inner_l, y), egui::vec2(inner_w, row_h));
                    let resp = ui.interact(
                        r,
                        ui.scope_id().with(("menu_mode", mode.label())),
                        egui::Sense::click(),
                    );
                    let hovered = resp.hovered();
                    if hovered {
                        p.rect_filled(r, egui::CornerRadius::ZERO, BLACK);
                    }
                    let label = if self.mode == mode {
                        format!("> {}", mode.label())
                    } else {
                        mode.label().to_string()
                    };
                    p.text(
                        egui::pos2(r.left() + 10.0, r.center().y),
                        egui::Align2::LEFT_CENTER,
                        label,
                        egui::FontId::monospace(13.0),
                        if hovered { WHITE } else { BLACK },
                    );
                    p.line_segment(
                        [egui::pos2(r.left(), r.bottom()), egui::pos2(r.right(), r.bottom())],
                        egui::Stroke::new(1.0, BLACK),
                    );
                    if resp.clicked() {
                        self.set_mode(mode);
                        clicked_any = true;
                    }
                    y += row_h;
                }

                // 2px solid black divider
                let div_rect = egui::Rect::from_min_size(egui::pos2(inner_l, y), egui::vec2(inner_w, divider_h));
                p.rect_filled(div_rect, egui::CornerRadius::ZERO, BLACK);
                y += divider_h;

                // History toggle row
                let hr = egui::Rect::from_min_size(egui::pos2(inner_l, y), egui::vec2(inner_w, row_h));
                let hresp = ui.interact(hr, ui.scope_id().with("menu_history"), egui::Sense::click());
                let hhov = hresp.hovered();
                if hhov {
                    p.rect_filled(hr, egui::CornerRadius::ZERO, BLACK);
                }
                let hlabel = if self.show_history { "✓ History" } else { "History" };
                p.text(
                    egui::pos2(hr.left() + 10.0, hr.center().y),
                    egui::Align2::LEFT_CENTER,
                    hlabel,
                    egui::FontId::monospace(13.0),
                    if hhov { WHITE } else { BLACK },
                );
                p.line_segment(
                    [egui::pos2(hr.left(), hr.bottom()), egui::pos2(hr.right(), hr.bottom())],
                    egui::Stroke::new(1.0, BLACK),
                );
                if hresp.clicked() {
                    self.show_history = !self.show_history;
                    self.show_menu = false;
                    clicked_any = true;
                }
                y += row_h;

                // About row
                let ar = egui::Rect::from_min_size(egui::pos2(inner_l, y), egui::vec2(inner_w, row_h));
                let aresp = ui.interact(ar, ui.scope_id().with("menu_about"), egui::Sense::click());
                let ahov = aresp.hovered();
                if ahov {
                    p.rect_filled(ar, egui::CornerRadius::ZERO, BLACK);
                }
                p.text(
                    egui::pos2(ar.left() + 10.0, ar.center().y),
                    egui::Align2::LEFT_CENTER,
                    "About S6 Calc",
                    egui::FontId::monospace(13.0),
                    if ahov { WHITE } else { BLACK },
                );
                if aresp.clicked() {
                    self.show_about = true;
                    self.show_menu = false;
                    clicked_any = true;
                }
            });

        // Close dropdown when clicking outside menu & toggle button
        if !clicked_any && ctx.input(|i| i.pointer.primary_clicked()) {
            if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
                if !area_rect.contains(pos)
                    && !area_resp.response.rect.contains(pos)
                    && !menu_rect.contains(pos)
                {
                    self.show_menu = false;
                }
            }
        }
    }

    fn draw_about_modal(&mut self, ctx: &egui::Context, card_rect: egui::Rect) {
        if !self.show_about {
            return;
        }
        let mw = 230.0_f32.min((card_rect.width() - 16.0).max(180.0));
        let mh = 132.0;
        let pos = egui::pos2(
            card_rect.center().x - mw * 0.5,
            card_rect.center().y - mh * 0.5,
        );
        egui::Area::new(egui::Id::unique("os9_about_modal"))
            .order(egui::Order::Foreground)
            .fade_in(false)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(mw, mh), egui::Sense::hover());
                let p = ui.painter();
                p.rect_filled(
                    rect.translate(egui::vec2(4.0, 4.0)),
                    egui::CornerRadius::ZERO,
                    BLACK,
                );
                p.rect_filled(rect, egui::CornerRadius::ZERO, WHITE);
                p.rect_stroke(
                    rect,
                    egui::CornerRadius::ZERO,
                    egui::Stroke::new(BORDER_W, BLACK),
                    egui::StrokeKind::Inside,
                );

                let inner = rect.shrink(12.0);
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(inner)
                        .layout(egui::Layout::top_down(egui::Align::Center)),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.label(
                            egui::RichText::new("S6 Calc v2.0.0")
                                .monospace()
                                .strong()
                                .size(15.0)
                                .color(BLACK),
                        );
                        ui.label(
                            egui::RichText::new("Pure-Rust Native")
                                .monospace()
                                .size(12.0)
                                .color(BLACK),
                        );
                        ui.label(
                            egui::RichText::new("By Luke Rose 2026 — MIT")
                                .monospace()
                                .size(11.0)
                                .color(MUTED_GRAY),
                        );
                        ui.add_space(8.0);
                        if self.retro_button(ui, "OK", egui::vec2(80.0, 30.0), 13.0, false, true, WHITE) {
                            self.show_about = false;
                        }
                    },
                );
            });
    }

    fn draw_display_box(&self, ui: &mut egui::Ui, text: &str, sub: Option<&str>) {
        let w = ui.available_width();
        let display = text.replace('*', "×");
        let shown = if self.mode == CalcMode::Construction {
            display
        } else {
            display.replace('/', "÷")
        };
        let font_size = if shown.len() > 20 {
            14.0
        } else if shown.len() > 14 {
            18.0
        } else if shown.len() > 10 {
            22.0
        } else {
            28.0
        };
        let has_sub = sub.is_some_and(|s| !s.is_empty());
        let min_h = if has_sub { 68.0 } else { 54.0 };

        egui::Frame::new()
            .fill(WHITE)
            .stroke(egui::Stroke::new(BORDER_W, BLACK))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_min_width((w - 20.0 - BORDER_W * 2.0).max(40.0));
                ui.set_width((w - 20.0 - BORDER_W * 2.0).max(40.0));
                ui.set_min_height(min_h - 16.0);
                ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    if let Some(sub_line) = sub {
                        if !sub_line.is_empty() {
                            ui.label(
                                egui::RichText::new(sub_line)
                                    .monospace()
                                    .size(11.0)
                                    .color(MUTED_GRAY),
                            );
                        }
                    }
                    ui.label(
                        egui::RichText::new(shown)
                            .monospace()
                            .strong()
                            .size(font_size)
                            .color(BLACK),
                    );
                });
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
        self.draw_key_grid(ui, &rows, 44.0, 15.0, 8.0);
    }

    fn flat_toggle_button(
        &self,
        ui: &mut egui::Ui,
        label: &str,
        size: egui::Vec2,
        font_size: f32,
        active: bool,
    ) -> bool {
        let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
        let is_down = resp.is_pointer_button_down_on();
        let is_hover = resp.hovered();
        let (bg, fg) = if is_down || active {
            (BLACK, WHITE)
        } else if is_hover {
            (BTN_GRAY, BLACK)
        } else {
            (WHITE, BLACK)
        };
        let p = ui.painter();
        p.rect_filled(rect, egui::CornerRadius::ZERO, bg);
        p.rect_stroke(
            rect,
            egui::CornerRadius::ZERO,
            egui::Stroke::new(BORDER_W, BLACK),
            egui::StrokeKind::Inside,
        );
        p.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::monospace(font_size),
            fg,
        );
        resp.clicked()
    }

    fn draw_scientific_keys(&mut self, ui: &mut egui::Ui) {
        let rows: [[(&str, &str); 10]; 5] = [
            [
                ("(", "("), (")", ")"), ("mc", "mc"), ("m+", "m+"), ("m-", "m-"),
                ("mr", "mr"), ("⌫", "bs"), ("AC", "ac"), ("%", "%"), ("÷", "/"),
            ],
            [
                ("2nd", "2nd"), ("x²", "sq"), ("x³", "cu"), ("x^y", "^"), ("e^x", "exp"),
                ("10^x", "pow10"), ("7", "7"), ("8", "8"), ("9", "9"), ("×", "*"),
            ],
            [
                ("1/x", "inv"), ("√x", "sqrt"), ("∛x", "cbrt"), ("y√x", "^(1/"), ("ln", "ln"),
                ("log₁₀", "log10"), ("4", "4"), ("5", "5"), ("6", "6"), ("-", "-"),
            ],
            [
                ("x!", "fact"), ("sin", "sin"), ("cos", "cos"), ("tan", "tan"), ("e", "e"),
                ("EE", "E"), ("1", "1"), ("2", "2"), ("3", "3"), ("+", "+"),
            ],
            [
                (if self.math.use_radians { "Rad" } else { "Deg" }, "rad"),
                ("sinh", "sinh"), ("cosh", "cosh"), ("tanh", "tanh"), ("π", "π"),
                ("Rand", "rand"), ("+/-", "sign"), ("0", "0"), (".", "."), ("=", "eq"),
            ],
        ];
        let avail_w = ui.available_width();
        let compact = avail_w < 440.0;
        let gap = if compact { 4.0 } else { 8.0 };
        let cols = 10.0;
        let font_sz = if compact { 9.5 } else { 12.0 };
        let btn_h = if compact { 40.0 } else { 44.0 };
        let w = ((avail_w - gap * (cols - 1.0) - BTN_SHADOW) / cols)
            .floor()
            .max(24.0);
        for row in rows {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (lbl, act) in row {
                    let active = (act == "2nd" && self.math.second_mode)
                        || (act == "rad" && !self.math.use_radians);
                    if self.retro_button(ui, lbl, egui::vec2(w, btn_h), font_sz, active, true, WHITE) {
                        self.exec_key(act);
                    }
                }
            });
        }
    }

    fn draw_programmer_view(&mut self, ui: &mut egui::Ui) {
        let box_w = ui.available_width();
        let inner_w = (box_w - 20.0 - BORDER_W * 2.0).max(80.0);
        let input_text = self.prog.input.clone();
        let char_disp = self.prog.char_display();
        let show_bin = self.prog.show_binary;
        let bin_rows = self.prog.binary_rows();

        egui::Frame::new()
            .fill(WHITE)
            .stroke(egui::Stroke::new(BORDER_W, BLACK))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(inner_w);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;

                    // Control strip inside top of white display card
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let ascii_on = self.prog.char_mode == CharMode::Ascii;
                        let uni_on = self.prog.char_mode == CharMode::Unicode;
                        if self.flat_toggle_button(ui, "ASCII", egui::vec2(48.0, 22.0), 11.0, ascii_on) {
                            self.prog.toggle_char_mode(CharMode::Ascii);
                        }
                        if self.flat_toggle_button(ui, "Unicode", egui::vec2(60.0, 22.0), 11.0, uni_on) {
                            self.prog.toggle_char_mode(CharMode::Unicode);
                        }
                        if self.flat_toggle_button(ui, "Binary", egui::vec2(52.0, 22.0), 11.0, show_bin) {
                            self.prog.toggle_binary();
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            for b in [16u32, 10, 8] {
                                if self.flat_toggle_button(
                                    ui,
                                    &b.to_string(),
                                    egui::vec2(28.0, 22.0),
                                    11.0,
                                    self.prog.base == b,
                                ) {
                                    self.prog.set_base(b);
                                }
                            }
                        });
                    });

                    // Main numeric readout
                    ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                        let shown = input_text.replace('*', "×").replace('/', "÷");
                        let font_sz = if shown.len() > 20 { 16.0 } else if shown.len() > 14 { 20.0 } else { 26.0 };
                        ui.label(
                            egui::RichText::new(shown)
                                .monospace()
                                .strong()
                                .size(font_sz)
                                .color(BLACK),
                        );
                    });

                    // Dotted divider line
                    let (div_rect, _) =
                        ui.allocate_exact_size(egui::vec2(ui.available_width(), 2.0), egui::Sense::hover());
                    ui.painter().line_segment(
                        [div_rect.left_center(), div_rect.right_center()],
                        egui::Stroke::new(1.0, MUTED_GRAY),
                    );

                    // Char + binary readout
                    if !char_disp.is_empty() {
                        ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                            ui.label(
                                egui::RichText::new(char_disp)
                                    .monospace()
                                    .strong()
                                    .size(12.0)
                                    .color(BLACK),
                            );
                        });
                    }
                    if show_bin {
                        for row_txt in bin_rows {
                            ui.label(
                                egui::RichText::new(row_txt)
                                    .monospace()
                                    .strong()
                                    .size(10.5)
                                    .color(BLACK),
                            );
                        }
                    }
                });
            });

        ui.add_space(4.0);

        let rows: [[(&str, &str, bool); 7]; 6] = [
            [("⌫", "bs", true), ("(", "(", true), (")", ")", true), ("D", "D", self.prog.base == 16), ("E", "E", self.prog.base == 16), ("F", "F", self.prog.base == 16), ("AC", "ac", true)],
            [("AND", "&", true), ("OR", "|", true), ("XOR", "^", true), ("A", "A", self.prog.base == 16), ("B", "B", self.prog.base == 16), ("C", "C", self.prog.base == 16), ("÷", "/", true)],
            [("NOR", "p_nor", true), ("<<", "<<", true), (">>", ">>", true), ("7", "7", true), ("8", "8", self.prog.base >= 10), ("9", "9", self.prog.base >= 10), ("×", "*", true)],
            [("NOT", "p_not", true), ("X<<Y", "p_shl", true), ("X>>Y", "p_shr", true), ("4", "4", true), ("5", "5", true), ("6", "6", true), ("-", "-", true)],
            [("NEG", "p_neg", true), ("RoL", "p_rol", true), ("RoR", "p_ror", true), ("1", "1", true), ("2", "2", true), ("3", "3", true), ("+", "+", true)],
            [("mod", "%", true), ("flip8", "p_f8", true), ("flip16", "p_f16", true), ("FF", "FF", self.prog.base == 16), ("0", "0", true), ("00", "00", true), ("=", "eq", true)],
        ];
        let avail_w = ui.available_width();
        let compact = avail_w < 440.0;
        let gap = if compact { 4.0 } else { 8.0 };
        let cols = 7.0;
        let font_sz = if compact { 10.0 } else { 12.0 };
        let w = ((avail_w - gap * (cols - 1.0) - BTN_SHADOW) / cols)
            .floor()
            .max(30.0);
        for row in rows {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (lbl, act, en) in row {
                    if self.retro_button(ui, lbl, egui::vec2(w, 40.0), font_sz, false, en, WHITE) {
                        self.exec_key(act);
                    }
                }
            });
        }
    }

    fn draw_graphing_view(&mut self, ui: &mut egui::Ui) {
        let canvas_w = ui.available_width();
        let canvas_h = (canvas_w * 0.85).min(258.0);
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(canvas_w, canvas_h), egui::Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, egui::CornerRadius::ZERO, WHITE);
        p.rect_stroke(
            rect,
            egui::CornerRadius::ZERO,
            egui::Stroke::new(BORDER_W, BLACK),
            egui::StrokeKind::Inside,
        );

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

        let clipped = p.with_clip_rect(rect.shrink(2.0));
        for seg in self.graph.sample_segments(canvas_w as usize) {
            let pts: Vec<egui::Pos2> = seg.into_iter().map(|(x, y)| to_screen(x, y)).collect();
            clipped.add(egui::Shape::line(pts, egui::Stroke::new(2.0, BLACK)));
        }

        // Compact bounds row in crisp white framed bar
        let bar_w = ui.available_width();
        egui::Frame::new()
            .fill(WHITE)
            .stroke(egui::Stroke::new(BORDER_W, BLACK))
            .inner_margin(egui::Margin::symmetric(6, 3))
            .show(ui, |ui| {
                ui.set_width((bar_w - 12.0 - BORDER_W * 2.0).max(80.0));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.label(egui::RichText::new("X:").monospace().strong().size(11.0).color(BLACK));
                    ui.add(egui::TextEdit::singleline(&mut self.graph.x_min).desired_width(36.0));
                    ui.label(egui::RichText::new("to").monospace().size(11.0).color(BLACK));
                    ui.add(egui::TextEdit::singleline(&mut self.graph.x_max).desired_width(36.0));
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new("Y:").monospace().strong().size(11.0).color(BLACK));
                    ui.add(egui::TextEdit::singleline(&mut self.graph.y_min).desired_width(36.0));
                    ui.label(egui::RichText::new("to").monospace().size(11.0).color(BLACK));
                    ui.add(egui::TextEdit::singleline(&mut self.graph.y_max).desired_width(36.0));
                });
            });

        // Equation row
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.add_sized(
                egui::vec2(32.0, 26.0),
                egui::TextEdit::singleline(&mut self.graph.eq_left),
            );
            let (eq_rect, _) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::hover());
            let ep = ui.painter();
            ep.rect_filled(eq_rect, egui::CornerRadius::ZERO, WHITE);
            ep.rect_stroke(
                eq_rect,
                egui::CornerRadius::ZERO,
                egui::Stroke::new(BORDER_W, BLACK),
                egui::StrokeKind::Inside,
            );
            ep.text(
                eq_rect.center(),
                egui::Align2::CENTER_CENTER,
                "=",
                egui::FontId::monospace(14.0),
                BLACK,
            );
            ui.add_sized(
                egui::vec2(ui.available_width(), 26.0),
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
        let gap = 8.0;
        let w = ((ui.available_width() - gap * 4.0 - BTN_SHADOW) / 5.0)
            .floor()
            .max(38.0);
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
        let full_w = ui.available_width();
        egui::ComboBox::from_id_salt("conv_cat")
            .selected_text(self.conv.category.label())
            .width(full_w)
            .show_ui(ui, |ui| {
                for cat in ConvertCategory::ALL {
                    if ui
                        .selectable_label(self.conv.category == cat, cat.label())
                        .clicked()
                    {
                        self.conv.set_category(cat);
                    }
                }
            });

        let units = self.conv.category.units();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let half = ((full_w - 46.0) * 0.5).max(60.0);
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
            if self.retro_button(ui, "⇅", egui::vec2(32.0, 26.0), 13.0, false, true, BTN_GRAY) {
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

        // IN / divider / OUT white display panel
        let in_txt = self.conv_input.replace('*', "×").replace('/', "÷");
        let out_txt = self.conv.format_output(&self.conv_input);
        let inner_w = (full_w - 20.0 - BORDER_W * 2.0).max(80.0);
        egui::Frame::new()
            .fill(WHITE)
            .stroke(egui::Stroke::new(BORDER_W, BLACK))
            .inner_margin(egui::Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.set_width(inner_w);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    let row_w = ui.available_width();
                    let (in_rect, _) = ui.allocate_exact_size(egui::vec2(row_w, 34.0), egui::Sense::hover());
                    let p = ui.painter();
                    p.text(
                        egui::pos2(in_rect.left(), in_rect.top()),
                        egui::Align2::LEFT_TOP,
                        "IN",
                        egui::FontId::monospace(10.0),
                        BLACK,
                    );
                    let in_font = if in_txt.len() > 14 { 14.0 } else if in_txt.len() > 10 { 18.0 } else { 22.0 };
                    p.text(
                        egui::pos2(in_rect.right(), in_rect.bottom()),
                        egui::Align2::RIGHT_BOTTOM,
                        &in_txt,
                        egui::FontId::monospace(in_font),
                        BLACK,
                    );

                    let (dr, _) = ui.allocate_exact_size(
                        egui::vec2(row_w, 2.0),
                        egui::Sense::hover(),
                    );
                    ui.painter().rect_filled(dr, egui::CornerRadius::ZERO, BLACK);

                    let (out_rect, _) = ui.allocate_exact_size(egui::vec2(row_w, 34.0), egui::Sense::hover());
                    let p = ui.painter();
                    p.text(
                        egui::pos2(out_rect.left(), out_rect.top()),
                        egui::Align2::LEFT_TOP,
                        "OUT",
                        egui::FontId::monospace(10.0),
                        BLACK,
                    );
                    let out_font = if out_txt.len() > 14 { 14.0 } else if out_txt.len() > 10 { 18.0 } else { 22.0 };
                    p.text(
                        egui::pos2(out_rect.right(), out_rect.bottom()),
                        egui::Align2::RIGHT_BOTTOM,
                        &out_txt,
                        egui::FontId::monospace(out_font),
                        MUTED_GRAY,
                    );
                });
            });

        ui.add_space(4.0);

        let rows: [[(&str, &str); 4]; 5] = [
            [("AC", "ac"), ("⌫", "bs"), ("%", "%"), ("÷", "/")],
            [("7", "7"), ("8", "8"), ("9", "9"), ("×", "*")],
            [("4", "4"), ("5", "5"), ("6", "6"), ("-", "-")],
            [("1", "1"), ("2", "2"), ("3", "3"), ("+", "+")],
            [("+/-", "sign"), ("0", "0"), (".", "."), ("=", "eq")],
        ];
        self.draw_key_grid(ui, &rows, 44.0, 15.0, 8.0);
    }

    fn draw_construction_view(&mut self, ui: &mut egui::Ui) {
        let input = self.constr.input.clone();
        self.draw_display_box(ui, &input, None);
        ui.add_space(7.0);

        let rows: [[(&str, &str); 8]; 5] = [
            [("⌫", "bs"), ("yrd", "yrd"), ("1/32", " 1/32\""), ("O.C", "c_oc"), ("(", "("), (")", ")"), ("AC", "ac"), ("÷", "÷")],
            [("cuYd", "c_cuyd"), ("ft", "'"), ("1/16", " 1/16\""), ("pi", "π"), ("7", "7"), ("8", "8"), ("9", "9"), ("×", "*")],
            [("cuM", "c_cum"), ("in", "\""), ("1/8", " 1/8\""), ("%", "%"), ("4", "4"), ("5", "5"), ("6", "6"), ("-", "-")],
            [("sqFt", "c_sqft"), ("m", "m"), ("1/4", " 1/4\""), ("/", "/"), ("1", "1"), ("2", "2"), ("3", "3"), ("+", "+")],
            [("sqM", "c_sqm"), ("mm", "mm"), ("1/2", " 1/2\""), ("+/-", "sign"), ("00", "00"), ("0", "0"), (".", "."), ("=", "eq")],
        ];
        let avail_w = ui.available_width();
        let compact = avail_w < 440.0;
        let gap = if compact { 4.0 } else { 8.0 };
        let cols = 8.0;
        let font_sz = if compact { 10.0 } else { 12.0 };
        let w = ((avail_w - gap * (cols - 1.0) - BTN_SHADOW) / cols)
            .floor()
            .max(28.0);
        for row in rows {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (lbl, act) in row {
                    let tint = if act.starts_with("c_") { BTN_GRAY } else { WHITE };
                    if self.retro_button(ui, lbl, egui::vec2(w, 44.0), font_sz, false, true, tint) {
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
        gap: f32,
    ) {
        let w = ((ui.available_width() - gap * (C as f32 - 1.0) - BTN_SHADOW) / C as f32)
            .floor()
            .max(36.0);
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

    fn draw_history_card(&mut self, ui: &mut egui::Ui, hist_rect: egui::Rect) {
        Self::draw_card_chrome(ui.painter(), hist_rect, self.bw_dither_tex.as_ref());

        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(hist_rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
            |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                // History title bar
                let bar_h = TITLE_BAR_H + BORDER_W;
                let (hrect, _) =
                    ui.allocate_exact_size(egui::vec2(hist_rect.width(), bar_h), egui::Sense::hover());
                let p = ui.painter();
                let bar_fill = egui::Rect::from_min_max(
                    egui::pos2(hrect.left() + 1.0, hrect.top() + 1.0),
                    egui::pos2(hrect.right() - 1.0, hrect.bottom() - 1.0),
                );
                p.rect_filled(bar_fill, TITLE_RADIUS, BLACK);
                let center_y = hrect.top() + TITLE_BAR_H * 0.5 + 1.0;

                // Right close box on History title bar
                let box_sz = 14.0;
                let close_rect = egui::Rect::from_min_size(
                    egui::pos2(hrect.right() - 10.0 - box_sz, center_y - box_sz * 0.5),
                    egui::vec2(box_sz, box_sz),
                );
                let close_resp = ui.interact(
                    close_rect,
                    ui.scope_id().with("hist_close_btn"),
                    egui::Sense::click(),
                );
                let close_down = close_resp.is_pointer_button_down_on();
                p.rect_filled(
                    close_rect,
                    egui::CornerRadius::ZERO,
                    if close_down { WHITE } else { BLACK },
                );
                p.rect_stroke(
                    close_rect,
                    egui::CornerRadius::ZERO,
                    egui::Stroke::new(BORDER_W, WHITE),
                    egui::StrokeKind::Inside,
                );
                if close_resp.clicked() {
                    self.show_history = false;
                }

                p.text(
                    egui::pos2(hrect.center().x, center_y),
                    egui::Align2::CENTER_CENTER,
                    "History",
                    egui::FontId::monospace(16.0),
                    WHITE,
                );

                // History inner body
                let inner_rect = egui::Rect::from_min_max(
                    egui::pos2(hist_rect.left() + BORDER_W + BODY_PAD, hist_rect.top() + bar_h + BODY_PAD),
                    egui::pos2(hist_rect.right() - BORDER_W - BODY_PAD, hist_rect.bottom() - BORDER_W - BODY_PAD),
                );
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(inner_rect)
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                    |ui| {
                        let footer_h = 44.0 + BTN_SHADOW;
                        let list_h = (inner_rect.height() - footer_h - 10.0).max(80.0);

                        egui::Frame::new()
                            .fill(WHITE)
                            .stroke(egui::Stroke::new(BORDER_W, BLACK))
                            .inner_margin(egui::Margin::same(8))
                            .show(ui, |ui| {
                                ui.set_width((inner_rect.width() - 16.0 - BORDER_W * 2.0).max(80.0));
                                ui.set_min_height(list_h - 16.0 - BORDER_W * 2.0);
                                egui::ScrollArea::vertical()
                                    .max_height(list_h - 16.0 - BORDER_W * 2.0)
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        for (idx, entry) in self.history.iter().enumerate() {
                                            let selected = self.selected_history == Some(idx);
                                            let text = entry.display_text();
                                            let row_w = ui.available_width();
                                            let (r, resp) = ui.allocate_exact_size(
                                                egui::vec2(row_w, 26.0),
                                                egui::Sense::click(),
                                            );
                                            let p = ui.painter();
                                            if selected {
                                                p.rect_filled(r, egui::CornerRadius::ZERO, BLACK);
                                            }
                                            p.text(
                                                egui::pos2(r.right() - 6.0, r.center().y),
                                                egui::Align2::RIGHT_CENTER,
                                                &text,
                                                egui::FontId::monospace(12.0),
                                                if selected { WHITE } else { BLACK },
                                            );
                                            if !selected {
                                                p.line_segment(
                                                    [
                                                        egui::pos2(r.left() + 2.0, r.bottom()),
                                                        egui::pos2(r.right() - 2.0, r.bottom()),
                                                    ],
                                                    egui::Stroke::new(1.0, egui::Color32::from_gray(204)),
                                                );
                                            }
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
                            });

                        ui.add_space(10.0);
                        let btn_w = ((inner_rect.width() - 10.0 - BTN_SHADOW) * 0.5).floor();
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;
                            if self.retro_button(ui, "Restore", egui::vec2(btn_w, 44.0), 13.0, false, true, WHITE) {
                                self.restore_selected_history();
                            }
                            if self.retro_button(ui, "Clear", egui::vec2(btn_w, 44.0), 13.0, false, true, WHITE) {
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
                    },
                );
            },
        );
    }

    fn draw_calculator_card(&mut self, ui: &mut egui::Ui, calc_rect: egui::Rect) -> egui::Rect {
        Self::draw_card_chrome(ui.painter(), calc_rect, self.bw_dither_tex.as_ref());

        let mut menu_rect = egui::Rect::NOTHING;
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(calc_rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
            |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                menu_rect = self.draw_title_bar(ui, calc_rect.width());

                let bar_h = TITLE_BAR_H + BORDER_W;
                let body_pad = if cfg!(target_os = "ios") && calc_rect.width() < 460.0 {
                    10.0
                } else {
                    BODY_PAD
                };
                let body_inner_rect = egui::Rect::from_min_max(
                    egui::pos2(calc_rect.left() + BORDER_W + body_pad, calc_rect.top() + bar_h + body_pad),
                    egui::pos2(calc_rect.right() - BORDER_W - body_pad, calc_rect.bottom() - BORDER_W - body_pad),
                );
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(body_inner_rect)
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                    |ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                        match self.mode {
                            CalcMode::Basic => {
                                let input = self.math.input.clone();
                                self.draw_display_box(ui, &input, None);
                                ui.add_space(7.0);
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
                                ui.add_space(7.0);
                                self.draw_scientific_keys(ui);
                            }
                            CalcMode::Programmer => self.draw_programmer_view(ui),
                            CalcMode::Graphing => self.draw_graphing_view(ui),
                            CalcMode::Convert => self.draw_convert_view(ui),
                            CalcMode::Construction => self.draw_construction_view(ui),
                        }
                    },
                );
            },
        );
        menu_rect
    }
}

impl eframe::App for S6CalcApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        if cfg!(target_os = "ios") {
            [
                0x33 as f32 / 255.0,
                0x55 as f32 / 255.0,
                0xCC as f32 / 255.0,
                1.0,
            ]
        } else {
            [0.0, 0.0, 0.0, 0.0]
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.configure_retro_style(&ctx);
        self.ensure_dither_textures(&ctx);
        self.handle_keyboard(&ctx);
        self.step_snapshot(&ctx);
        self.sync_desktop_window_size(&ctx);

        let mut calc_rect_drawn = egui::Rect::NOTHING;

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(egui::Color32::TRANSPARENT).inner_margin(egui::Margin::ZERO))
            .show(ui, |ui| {
                if cfg!(target_os = "ios") {
                    if let Some(blue_tex) = self.blue_dither_tex.as_ref() {
                        Self::paint_tiled_dither(ui.painter(), ui.max_rect(), blue_tex);
                    }
                    let screen = ui.max_rect();
                    let safe_top = screen.top() + 72.0;
                    let safe_bottom = screen.bottom() - 36.0;
                    let safe_h = (safe_bottom - safe_top).max(360.0);
                    let safe_w = (screen.width() - 20.0).max(260.0);
                    let (pref_w, pref_h) = self.mode.preferred_window_size();
                    let calc_w = match self.mode {
                        CalcMode::Basic | CalcMode::Convert => safe_w.min(340.0),
                        _ => pref_w.min(safe_w),
                    };
                    let calc_h = if self.show_history {
                        pref_h.min((safe_h * 0.62).max(380.0))
                    } else if self.mode == CalcMode::Scientific && calc_w < 440.0 {
                        356.0
                    } else {
                        pref_h.min(safe_h)
                    };
                    let top_y = if self.show_history {
                        safe_top
                    } else {
                        safe_top + ((safe_h - calc_h) * 0.45).max(0.0)
                    };
                    let calc_rect = egui::Rect::from_min_size(
                        egui::pos2(screen.center().x - calc_w * 0.5 - CARD_SHADOW * 0.5, top_y),
                        egui::vec2(calc_w, calc_h),
                    );
                    calc_rect_drawn = calc_rect;
                    self.last_menu_rect = self.draw_calculator_card(ui, calc_rect);
                    if self.show_history {
                        let hist_h = (safe_bottom - calc_rect.bottom() - 14.0).max(160.0);
                        let hist_rect = egui::Rect::from_min_size(
                            egui::pos2(calc_rect.left(), calc_rect.bottom() + 14.0),
                            egui::vec2(calc_w, hist_h),
                        );
                        self.draw_history_card(ui, hist_rect);
                    }
                } else {
                    let (calc_w, calc_h) = self.mode.preferred_window_size();
                    let origin = ui.max_rect().min;
                    let calc_rect = egui::Rect::from_min_size(origin, egui::vec2(calc_w, calc_h));
                    calc_rect_drawn = calc_rect;
                    self.last_menu_rect = self.draw_calculator_card(ui, calc_rect);

                    if self.show_history {
                        let hist_rect = egui::Rect::from_min_size(
                            egui::pos2(origin.x + calc_w + HISTORY_GAP, origin.y),
                            egui::vec2(HISTORY_W, calc_h),
                        );
                        self.draw_history_card(ui, hist_rect);
                    }
                }
            });

        self.draw_mode_dropdown(&ctx, self.last_menu_rect);
        if calc_rect_drawn != egui::Rect::NOTHING {
            self.draw_about_modal(&ctx, calc_rect_drawn);
        }
    }
}

pub fn run_native_app() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("S6 Calc")
            .with_decorations(false)
            .with_transparent(true)
            .with_resizable(false)
            .with_inner_size([260.0 + CARD_SHADOW, 396.0 + CARD_SHADOW]),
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
    let mut wgpu_setup = eframe::egui_wgpu::WgpuSetupCreateNew::without_display_handle();
    wgpu_setup.device_descriptor = std::sync::Arc::new(|adapter| {
        let mut limits = eframe::wgpu::Limits::downlevel_defaults()
            .using_resolution(adapter.limits())
            .using_alignment(adapter.limits());
        limits.max_inter_stage_shader_variables = limits
            .max_inter_stage_shader_variables
            .min(adapter.limits().max_inter_stage_shader_variables);
        eframe::wgpu::DeviceDescriptor {
            label: Some("s6calc ios wgpu device"),
            required_limits: limits,
            ..Default::default()
        }
    });
    let options = eframe::NativeOptions {
        wgpu_options: eframe::WgpuConfiguration {
            wgpu_setup: eframe::egui_wgpu::WgpuSetup::CreateNew(wgpu_setup),
            ..Default::default()
        },
        ..Default::default()
    };
    let _ = eframe::run_native(
        "S6 Calc",
        options,
        Box::new(|cc| Ok(Box::new(S6CalcApp::new(cc)))),
    );
}
