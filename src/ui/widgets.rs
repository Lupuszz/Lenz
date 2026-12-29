//! Widget, token, dan helper gambar yang dipakai ulang seluruh UI Lenz.

use crate::theme;
use crate::CamState;
use crate::groups::Group;
use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontFamily, FontId, Id, Pos2, Rect, Sense, Stroke, StrokeKind,
};
use std::sync::Arc;
use std::time::Duration;

// ---------------------------------------------------------------------------
// Warna & teks
// ---------------------------------------------------------------------------

pub fn with_alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (255.0 * a.clamp(0.0, 1.0)) as u8)
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        l(a.r(), b.r()),
        l(a.g(), b.g()),
        l(a.b(), b.b()),
        l(a.a(), b.a()),
    )
}

/// Kedip halus untuk indikator live / menunggu.
pub fn pulse_alpha(time: f64) -> f32 {
    0.35 + 0.55 * (((time * 3.4).sin() * 0.5 + 0.5) as f32)
}

/// Font angka tabular: sans-serif sistem yang sama, digit seragam lebarnya.
pub fn tabular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("tabular".into()))
}

pub fn short(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars).collect();
        out.push('…');
        out
    }
}

pub fn outline_text(
    painter: &egui::Painter,
    pos: Pos2,
    anchor: Align2,
    text: &str,
    size: f32,
    color: Color32,
) {
    let font = FontId::proportional(size);
    let shadow = Color32::from_black_alpha(230);
    for off in [
        egui::vec2(1.0, 1.0),
        egui::vec2(-1.0, 1.0),
        egui::vec2(1.0, -1.0),
        egui::vec2(-1.0, -1.0),
    ] {
        painter.text(pos + off, anchor, text, font.clone(), shadow);
    }
    painter.text(pos, anchor, text, font, color);
}

/// Jam lokal perangkat (HH:MM:SS) + sisa milidetik menuju detik berikutnya.
pub fn clock_hms() -> (String, u64) {
    #[cfg(windows)]
    {
        #[repr(C)]
        #[allow(dead_code)]
        struct SystemTime {
            year: u16,
            month: u16,
            dow: u16,
            day: u16,
            hour: u16,
            minute: u16,
            second: u16,
            ms: u16,
        }
        unsafe extern "system" {
            fn GetLocalTime(lp_system_time: *mut SystemTime);
        }
        let mut st = SystemTime {
            year: 0,
            month: 0,
            dow: 0,
            day: 0,
            hour: 0,
            minute: 0,
            second: 0,
            ms: 0,
        };
        // SAFETY: GetLocalTime hanya menulis ke struct lokal yang valid.
        unsafe { GetLocalTime(&mut st) };
        let ms = st.ms as u64;
        return (
            format!("{:02}:{:02}:{:02}", st.hour, st.minute, st.second),
            1000 - ms.min(999),
        );
    }
    #[cfg(not(windows))]
    {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let s = secs % 86_400;
        (
            format!("{:02}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60),
            1000,
        )
    }
}

/// Filter kamera berdasarkan grup aktif + kata kunci pencarian (case-insensitive).
pub fn visible_cameras(cams: &[CamState], group: Group, search: &str) -> Vec<usize> {
    let q = search.trim().to_lowercase();
    cams.iter()
        .enumerate()
        .filter(|(_, c)| {
            group.matches(&c.name) && (q.is_empty() || c.name.to_lowercase().contains(&q))
        })
        .map(|(i, _)| i)
        .collect()
}

/// Jumlah kamera per grup sesuai urutan `Group::ALL`.
pub fn group_counts(cams: &[CamState]) -> [usize; 4] {
    let mut out = [0usize; 4];
    for (i, g) in Group::ALL.iter().enumerate() {
        out[i] = if *g == Group::All {
            cams.len()
        } else {
            cams.iter().filter(|c| g.matches(&c.name)).count()
        };
    }
    out
}

// ---------------------------------------------------------------------------
// Tema & font
// ---------------------------------------------------------------------------

fn install_fonts(ctx: &egui::Context) {
    let mut defs = egui::FontDefinitions::default();
    let win = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let lad = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let candidates = [
        format!("{lad}\\Microsoft\\Windows\\Fonts\\Inter-Regular.ttf"),
        format!("{lad}\\Microsoft\\Windows\\Fonts\\InterVariable.ttf"),
        format!("{win}\\Fonts\\Inter.ttf"),
        format!("{win}\\Fonts\\segoeui.ttf"),
    ];
    let mut chosen: Option<Vec<u8>> = None;
    for p in &candidates {
        if let Ok(bytes) = std::fs::read(p) {
            chosen = Some(bytes);
            break;
        }
    }
    if let Some(bytes) = chosen {
        let name = "ui-sans".to_owned();
        defs.font_data
            .insert(name.clone(), Arc::new(egui::FontData::from_owned(bytes)));
        defs.families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, name.clone());
        // Keluarga khusus angka: sans-serif yang sama sehingga digit tabular.
        defs.families
            .insert(FontFamily::Name("tabular".into()), vec![name]);
    }
    ctx.set_fonts(defs);
}

pub fn install_theme(ctx: &egui::Context) {
    use egui::{CornerRadius, FontFamily, FontId, Stroke, TextStyle};
    install_fonts(ctx);
    ctx.set_theme(egui::ThemePreference::Dark);
    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    {
        let v = &mut style.visuals;
        v.panel_fill = theme::BG;
        v.window_fill = theme::SURFACE;
        v.window_stroke = Stroke::new(1.0, theme::BORDER);
        v.window_corner_radius = CornerRadius::same(12);
        v.extreme_bg_color = theme::CARD;
        v.faint_bg_color = theme::CARD;
        v.hyperlink_color = theme::RED;
        v.warn_fg_color = theme::AMBER;
        v.error_fg_color = theme::RED_TEXT;
        v.selection.bg_fill = Color32::from_rgba_unmultiplied(239, 68, 68, 70);
        v.selection.stroke = Stroke::new(1.0, theme::RED);
        v.text_cursor.stroke = Stroke::new(2.0, theme::RED);
        v.widgets.noninteractive.bg_fill = theme::SURFACE;
        v.widgets.noninteractive.weak_bg_fill = theme::SURFACE;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, theme::BORDER);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, theme::TEXT);
        v.widgets.inactive.bg_fill = theme::CARD;
        v.widgets.inactive.weak_bg_fill = theme::CARD;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, theme::BORDER_STRONG);
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, theme::TEXT);
        v.widgets.hovered.bg_fill = theme::ELEVATED;
        v.widgets.hovered.weak_bg_fill = theme::ELEVATED;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, theme::RED);
        v.widgets.hovered.fg_stroke = Stroke::new(1.0, theme::TEXT);
        v.widgets.active.bg_fill = theme::ELEVATED;
        v.widgets.active.weak_bg_fill = theme::ELEVATED;
        v.widgets.active.bg_stroke = Stroke::new(1.0, theme::RED);
        v.widgets.active.fg_stroke = Stroke::new(1.0, theme::TEXT);
        v.widgets.open.bg_fill = theme::ELEVATED;
        v.widgets.open.weak_bg_fill = theme::ELEVATED;
        v.widgets.open.bg_stroke = Stroke::new(1.0, theme::BORDER_STRONG);
        v.widgets.open.fg_stroke = Stroke::new(1.0, theme::TEXT);
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.interact_size = egui::vec2(32.0, 32.0);
        style
            .text_styles
            .insert(TextStyle::Body, FontId::new(13.0, FontFamily::Proportional));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::new(13.0, FontFamily::Proportional));
        style
            .text_styles
            .insert(TextStyle::Small, FontId::new(11.0, FontFamily::Proportional));
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(12.5, FontFamily::Monospace),
        );
    }
    ctx.set_style_of(egui::Theme::Dark, style);
}

// ---------------------------------------------------------------------------
// Tombol
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
pub enum BtnKind {
    /// Solid crimson red (#EF4444).
    Primary,
    /// Outlined merah (untuk "Putuskan" saat terhubung).
    DangerOutline,
    /// Netral gelap untuk aksi sekunder.
    Ghost,
    /// Di atas video / overlay gelap.
    Overlay,
}

#[allow(clippy::too_many_arguments)]
fn paint_button_styled(
    ui: &egui::Ui,
    rect: Rect,
    label: &str,
    kind: BtnKind,
    enabled: bool,
    hovered: bool,
    down: bool,
    font_size: f32,
    radius: f32,
) {
    let (fill, stroke, fg) = match kind {
        BtnKind::Primary => {
            let base = if !enabled {
                with_alpha(theme::RED, 0.35)
            } else if down {
                theme::RED_DOWN
            } else if hovered {
                theme::RED_HOVER
            } else {
                theme::RED
            };
            let fg = if enabled {
                theme::BG
            } else {
                with_alpha(theme::BG, 0.8)
            };
            (base, Stroke::NONE, fg)
        }
        BtnKind::DangerOutline => {
            let a = if !enabled {
                0.04
            } else if down {
                0.22
            } else if hovered {
                0.17
            } else {
                0.08
            };
            let border = if !enabled {
                with_alpha(theme::RED, 0.3)
            } else if hovered {
                theme::RED
            } else {
                with_alpha(theme::RED, 0.75)
            };
            (
                with_alpha(theme::RED, a),
                Stroke::new(1.0, border),
                if enabled {
                    theme::RED_TEXT
                } else {
                    with_alpha(theme::RED_TEXT, 0.5)
                },
            )
        }
        BtnKind::Ghost => {
            let fill = if !enabled {
                theme::SURFACE
            } else if down {
                theme::CARD
            } else if hovered {
                theme::ELEVATED
            } else {
                theme::CARD
            };
            let stroke = if hovered && enabled {
                theme::BORDER_STRONG
            } else {
                theme::BORDER
            };
            (
                fill,
                Stroke::new(1.0, stroke),
                if enabled {
                    theme::TEXT_SOFT
                } else {
                    with_alpha(theme::MUTED, 0.45)
                },
            )
        }
        BtnKind::Overlay => (
            Color32::from_black_alpha(if hovered || down { 228 } else { 188 }),
            Stroke::new(
                1.0,
                Color32::from_white_alpha(if hovered { 95 } else { 45 }),
            ),
            theme::TEXT,
        ),
    };
    let p = ui.painter();
    p.rect(rect, radius, fill, stroke, StrokeKind::Inside);
    let galley = p.layout_no_wrap(label.to_owned(), FontId::proportional(font_size), fg);
    p.galley(rect.center() - galley.size() / 2.0, galley, fg);
}

/// Tombol di rect tertentu (dipakai untuk layout manual).
#[allow(clippy::too_many_arguments)]
pub fn button_at(
    ui: &mut egui::Ui,
    rect: Rect,
    id: Id,
    label: &str,
    kind: BtnKind,
    enabled: bool,
    font_size: f32,
) -> egui::Response {
    let resp = ui.interact(rect, id, if enabled { Sense::click() } else { Sense::hover() });
    let t = ui
        .ctx()
        .animate_bool_with_time(id.with("hv"), resp.hovered() && enabled, crate::ANIM_FAST);
    paint_button_styled(
        ui,
        rect,
        label,
        kind,
        enabled,
        t > 0.5,
        resp.is_pointer_button_down_on(),
        font_size,
        7.0,
    );
    if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// Tombol yang mengalokasikan ruangnya sendiri di layout.
pub fn button(
    ui: &mut egui::Ui,
    label: &str,
    kind: BtnKind,
    enabled: bool,
    font_size: f32,
) -> egui::Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), FontId::proportional(font_size), theme::TEXT);
    let size = egui::vec2(galley.size().x + 28.0, 34.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    let t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hv"), resp.hovered() && enabled, crate::ANIM_FAST);
    paint_button_styled(
        ui,
        rect,
        label,
        kind,
        enabled,
        t > 0.5,
        resp.is_pointer_button_down_on(),
        font_size,
        7.0,
    );
    if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// Checkbox kustom (kotak centang + label) yang serasi dengan tema.
pub fn toggle_box(ui: &mut egui::Ui, checked: &mut bool, label: &str) -> egui::Response {
    let font = FontId::proportional(12.5);
    let measure = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), theme::TEXT);
    let size = egui::vec2(18.0 + 7.0 + measure.size().x, 22.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.clicked() {
        *checked = !*checked;
        resp.mark_changed();
    }
    let t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hv"), resp.hovered(), crate::ANIM_FAST);
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let box_rect = Rect::from_center_size(
            egui::pos2(rect.left() + 9.0, rect.center().y),
            egui::vec2(18.0, 18.0),
        );
        let (bg, stroke) = if *checked {
            (theme::RED, Stroke::new(1.0, theme::RED))
        } else if t > 0.01 {
            (
                lerp_color(theme::CARD, theme::ELEVATED, t),
                Stroke::new(1.0, lerp_color(theme::BORDER_STRONG, theme::RED, t)),
            )
        } else {
            (theme::CARD, Stroke::new(1.0, theme::BORDER_STRONG))
        };
        p.rect(box_rect, 5.0, bg, stroke, StrokeKind::Inside);
        if *checked {
            let c = box_rect.center();
            let chk = Stroke::new(2.2, theme::BG);
            p.line_segment(
                [
                    egui::pos2(c.x - 4.0, c.y + 0.3),
                    egui::pos2(c.x - 1.0, c.y + 3.3),
                ],
                chk,
            );
            p.line_segment(
                [
                    egui::pos2(c.x - 1.0, c.y + 3.3),
                    egui::pos2(c.x + 4.4, c.y - 3.1),
                ],
                chk,
            );
        }
        let fg = if *checked { theme::TEXT } else { theme::TEXT_SOFT };
        let galley = p.layout_no_wrap(label.to_owned(), font, fg);
        p.galley(
            egui::pos2(
                box_rect.right() + 7.0,
                rect.center().y - galley.size().y / 2.0,
            ),
            galley,
            fg,
        );
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

// ---------------------------------------------------------------------------
// Input modal
// ---------------------------------------------------------------------------

pub fn field_label(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .size(10.5)
            .color(theme::MUTED),
    );
}

#[allow(clippy::too_many_arguments)]
pub fn input_box(
    ui: &mut egui::Ui,
    value: &mut String,
    password: bool,
    width: f32,
    hint: &str,
    id: Id,
    tip: &str,
) -> egui::Response {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 36.0), Sense::hover());
    let focused = ui.memory(|m| m.has_focus(id));
    let p = ui.painter().clone();
    p.rect(
        rect,
        7.0,
        theme::CARD,
        Stroke::new(1.0, if focused { theme::RED } else { theme::BORDER }),
        StrokeKind::Inside,
    );
    let mut edit = egui::TextEdit::singleline(value)
        .id(id)
        .frame(egui::Frame::NONE)
        .desired_width(rect.width() - 20.0)
        .margin(egui::Margin::symmetric(0, 0))
        .font(FontId::proportional(13.5))
        .text_color(theme::TEXT)
        .hint_text(egui::RichText::new(hint).color(with_alpha(theme::MUTED, 0.75)));
    if password {
        edit = edit.password(true);
    }
    let inner = Rect::from_min_size(
        egui::pos2(rect.left() + 10.0, rect.top()),
        egui::vec2(rect.width() - 20.0, rect.height()),
    );
    let resp = ui
        .scope_builder(
            egui::UiBuilder::new()
                .max_rect(inner)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
            |ui| ui.add(edit),
        )
        .inner;
    if resp.hovered() && !focused {
        p.rect_stroke(
            rect,
            7.0,
            Stroke::new(1.0, theme::BORDER_STRONG),
            StrokeKind::Inside,
        );
    }
    resp.on_hover_text(tip)
}

pub fn drag_box<T: egui::emath::Numeric>(
    ui: &mut egui::Ui,
    value: &mut T,
    range: std::ops::RangeInclusive<T>,
    speed: f64,
    suffix: &str,
    width: f32,
) {
    let mut dv = egui::DragValue::new(value)
        .range(range)
        .speed(speed)
        .update_while_editing(false);
    if !suffix.is_empty() {
        dv = dv.suffix(suffix);
    }
    ui.add_sized(egui::vec2(width, 36.0), dv);
}

// ---------------------------------------------------------------------------
// Scrim & pill overlay video
// ---------------------------------------------------------------------------

/// Scrim gradasi beberapa strip. `fade_down = true`: transparan di atas → gelap di bawah.
pub fn paint_scrim(p: &egui::Painter, rect: Rect, steps: usize, alpha_max: u8, fade_down: bool) {
    for k in 0..steps {
        let h = rect.height() / steps as f32;
        let t = (k as f32 + 0.5) / steps as f32;
        let a = alpha_max as f32 * if fade_down { t } else { 1.0 - t };
        p.rect_filled(
            Rect::from_min_size(
                egui::pos2(rect.left(), rect.top() + k as f32 * h),
                egui::vec2(rect.width(), h),
            ),
            0.0,
            Color32::from_black_alpha(a as u8),
        );
    }
}

/// Pill overlay video: dot berkedip + teks (font tabular).
pub fn paint_overlay_pill(
    p: &egui::Painter,
    pos: Pos2,
    anchor: Align2,
    text: &str,
    dot: Color32,
    pulse: bool,
    time: f64,
) -> Rect {
    let galley = p.layout_no_wrap(text.to_owned(), tabular(11.5), theme::TEXT);
    let size = egui::vec2(11.0 + 7.0 + 6.0 + galley.size().x + 12.0, 26.0);
    let rect = anchor.anchor_size(pos, size);
    p.rect(
        rect,
        7.0,
        Color32::from_rgba_unmultiplied(10, 13, 18, 200),
        Stroke::new(1.0, Color32::from_white_alpha(26)),
        StrokeKind::Inside,
    );
    let a = if pulse { pulse_alpha(time) } else { 1.0 };
    p.circle_filled(egui::pos2(rect.left() + 14.5, rect.center().y), 3.5, with_alpha(dot, a));
    p.galley(
        egui::pos2(
            rect.left() + 11.0 + 7.0 + 6.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        theme::TEXT,
    );
    rect
}

/// Ring menunggu (amber berdenyut) + teks di tengah rect.
pub fn paint_waiting(ui: &egui::Ui, p: &egui::Painter, center: Pos2, label: &str, time: f64) {
    let a = pulse_alpha(time);
    let c = egui::pos2(center.x, center.y - 14.0);
    p.circle_stroke(c, 12.0, Stroke::new(2.0, with_alpha(theme::AMBER, a)));
    p.circle_filled(c, 3.6, with_alpha(theme::AMBER, a));
    p.text(
        egui::pos2(center.x, center.y + 16.0),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(12.5),
        theme::MUTED,
    );
    ui.ctx().request_repaint_after(Duration::from_millis(80));
}

/// Ikon panah + label kecil pada tombol ikon manual.
pub fn draw_icon_button_bg(ui: &egui::Ui, rect: Rect, hovered: bool, radius: f32) {
    ui.painter().rect(
        rect,
        radius,
        if hovered { theme::ELEVATED } else { theme::CARD },
        Stroke::new(
            1.0,
            if hovered {
                theme::BORDER_STRONG
            } else {
                theme::BORDER
            },
        ),
        StrokeKind::Inside,
    );
}
