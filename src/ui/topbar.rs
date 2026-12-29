//! Top bar ramping 56px: status pill dinamis, layout switcher, search live,
//! tombol koneksi adaptif, dan jam digital lokal (tabular-nums).

use super::widgets::*;
use super::Actions;
use crate::theme;
use crate::{icons, App, LAYOUTS, TOPBAR_H};
use eframe::egui::{
    self, Align, Align2, CursorIcon, FontId, Id, Layout, Pos2, Rect, RichText, Sense, Stroke,
    StrokeKind,
};
use std::time::Duration;

pub fn show(app: &mut App, ui: &mut egui::Ui, act: &mut Actions) {
    let modal_open = app.modal_open;
    let status_msg = app.status.clone();
    let connected = app.connected;
    let connecting = app.connecting;
    let status_err = app.status_err;
    let cam_count = app.cams.len();
    let current_layout = app.layout;

    egui::Panel::top("topbar")
        .resizable(false)
        .exact_size(TOPBAR_H)
        .frame(
            egui::Frame::new()
                .fill(theme::SURFACE)
                .inner_margin(egui::Margin::same(0)),
        )
        .show(ui, |ui| {
            let rect = ui.max_rect();
            let p = ui.painter().clone();
            let time = ui.input(|i| i.time);
            let cy = rect.center().y;
            let avail = rect.width();
            let compact = avail < 700.0;

            // Garis bawah 1px.
            p.rect_filled(
                Rect::from_min_size(Pos2::new(rect.left(), rect.bottom() - 1.0), egui::vec2(rect.width(), 1.0)),
                0.0,
                theme::BORDER,
            );

            // ---------------- Status pill (kiri) ----------------
            let (pill_text, dot, pulse, pill_fill, pill_stroke, pill_fg) =
                if connected && !status_err {
                    (
                        if compact {
                            format!("{cam_count} Kamera")
                        } else {
                            format!("Terhubung  •  {cam_count} Kamera")
                        },
                        theme::RED,
                        true,
                        with_alpha(theme::RED, 0.14),
                        Stroke::new(1.0, with_alpha(theme::RED, 0.4)),
                        theme::TEXT,
                    )
                } else if connecting {
                    (
                        "Menghubungkan…".to_string(),
                        theme::AMBER,
                        true,
                        with_alpha(theme::AMBER, 0.12),
                        Stroke::new(1.0, with_alpha(theme::AMBER, 0.4)),
                        theme::TEXT_SOFT,
                    )
                } else if status_err {
                    (
                        "Gagal Terhubung".to_string(),
                        theme::RED,
                        false,
                        with_alpha(theme::RED, 0.12),
                        Stroke::new(1.0, with_alpha(theme::RED, 0.4)),
                        theme::RED_TEXT,
                    )
                } else {
                    (
                        "Terputus".to_string(),
                        theme::MUTED,
                        false,
                        theme::CARD,
                        Stroke::new(1.0, theme::BORDER),
                        theme::MUTED,
                    )
                };
            let galley_pill = p.layout_no_wrap(
                pill_text.clone(),
                FontId::proportional(if compact { 12.0 } else { 12.5 }),
                pill_fg,
            );
            let pill_w = 11.0 + 7.0 + 7.0 + galley_pill.size().x + 12.0;
            let pill_h = 30.0;
            let pill_rect = Rect::from_min_size(
                Pos2::new(rect.left() + 14.0, cy - pill_h / 2.0),
                egui::vec2(pill_w, pill_h),
            );
            p.rect(pill_rect, pill_h / 2.0, pill_fill, pill_stroke, StrokeKind::Inside);
            let a = if pulse { pulse_alpha(time) } else { 1.0 };
            p.circle_filled(Pos2::new(pill_rect.left() + 14.5, cy), 3.5, with_alpha(dot, a));
            p.galley(
                Pos2::new(pill_rect.left() + 25.0, cy - galley_pill.size().y / 2.0),
                galley_pill,
                pill_fg,
            );
            if pulse {
                ui.ctx().request_repaint_after(Duration::from_millis(80));
            }
            let pill_resp = ui.interact(pill_rect, Id::new("status_pill"), Sense::hover());
            if !status_msg.is_empty() {
                pill_resp.on_hover_text(short(&status_msg, 96));
            }

            // ---------------- Jam digital (kanan) ----------------
            let mut x = rect.right() - 14.0;
            let show_clock = avail >= 600.0;
            if show_clock {
                let (hms, remaining) = clock_hms();
                ui.ctx()
                    .request_repaint_after(Duration::from_millis(remaining.max(40)));
                p.text(
                    Pos2::new(x, cy),
                    Align2::RIGHT_CENTER,
                    &hms,
                    tabular(14.5),
                    theme::TEXT_SOFT,
                );
                x -= 76.0 + 12.0;
            }

            // ---------------- Tombol aksi koneksi ----------------
            let action_w = if compact { 86.0 } else { 100.0 };
            let action_rect = Rect::from_min_size(
                Pos2::new(x - action_w, cy - 16.0),
                egui::vec2(action_w, 32.0),
            );
            x = action_rect.left() - 10.0;
            let active_conn = connected || connecting;
            let (label, kind) = if active_conn {
                ("Putuskan", BtnKind::DangerOutline)
            } else {
                ("Hubungkan", BtnKind::Primary)
            };
            if !modal_open
                && button_at(
                    ui,
                    action_rect,
                    Id::new("conn_btn"),
                    label,
                    kind,
                    true,
                    13.0,
                )
                .clicked()
            {
                act.toggle_conn = true;
            }

            // ---------------- Grid layout switcher ----------------
            let lb = if compact { 28.0 } else { 32.0 };
            let lb_gap = 4.0;
            let layouts_w = lb * 4.0 + lb_gap * 3.0;
            let layouts_rect = Rect::from_min_size(
                Pos2::new(x - layouts_w, cy - 15.0),
                egui::vec2(layouts_w, 30.0),
            );
            x = layouts_rect.left() - 10.0;
            for (i, &(cols, rows)) in LAYOUTS.iter().enumerate() {
                let brect = Rect::from_min_size(
                    Pos2::new(layouts_rect.left() + i as f32 * (lb + lb_gap), layouts_rect.top()),
                    egui::vec2(lb, 30.0),
                );
                let resp = ui.interact(brect, Id::new(("layout_btn", i)), Sense::click());
                let active = current_layout == i;
                let hov = ui
                    .ctx()
                    .animate_bool_with_time(resp.id.with("h"), resp.hovered(), crate::ANIM_FAST);
                let fill = if active {
                    with_alpha(theme::RED, 0.14)
                } else {
                    lerp_color(theme::CARD, theme::ELEVATED, hov)
                };
                let stroke = if active {
                    Stroke::new(1.0, theme::RED)
                } else {
                    Stroke::new(1.0, lerp_color(theme::BORDER, theme::BORDER_STRONG, hov))
                };
                p.rect(brect, 7.0, fill, stroke, StrokeKind::Inside);
                let col = if active {
                    theme::RED_TEXT
                } else if hov > 0.5 {
                    theme::TEXT
                } else {
                    theme::MUTED
                };
                icons::grid_layout(
                    &p,
                    Rect::from_center_size(brect.center(), egui::vec2(15.0, 15.0)),
                    cols,
                    rows,
                    col,
                    1.4,
                );
                let resp = resp
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text(format!("Layout {}×{} (tekan {})", cols, rows, i + 1));
                if !modal_open && resp.clicked() && current_layout != i {
                    act.new_layout = Some(i);
                }
            }

            // ---------------- Search bar live ----------------
            let search_left = pill_rect.right() + 12.0;
            let region = x - search_left;
            if region >= 110.0 {
                let sw = region.min(240.0);
                let srect = Rect::from_min_size(
                    Pos2::new(x - sw, cy - 17.0),
                    egui::vec2(sw, 34.0),
                );
                if app.focus_search {
                    ui.ctx().memory_mut(|m| m.request_focus(Id::new("search_box")));
                    app.focus_search = false;
                }
                let has_text = !app.search.is_empty();
                let focused = ui.memory(|m| m.has_focus(Id::new("search_box")));
                let hover_pointer = ui.rect_contains_pointer(srect);
                let s_hov = ui.ctx().animate_bool_with_time(
                    Id::new("search_hov"),
                    hover_pointer || focused,
                    crate::ANIM_FAST,
                );
                let s_stroke = if focused {
                    Stroke::new(1.0, theme::RED)
                } else {
                    Stroke::new(1.0, lerp_color(theme::BORDER, theme::BORDER_STRONG, s_hov))
                };
                p.rect(srect, 8.0, theme::CARD, s_stroke, StrokeKind::Inside);
                icons::search(
                    &p,
                    Rect::from_center_size(
                        Pos2::new(srect.left() + 16.0, cy),
                        egui::vec2(14.0, 14.0),
                    ),
                    if focused { theme::TEXT } else { theme::MUTED },
                    1.6,
                );
                let text_right = srect.right() - if has_text { 28.0 } else { 10.0 };
                let text_rect = Rect::from_min_max(
                    Pos2::new(srect.left() + 30.0, srect.top()),
                    Pos2::new(text_right, srect.bottom()),
                );
                let resp = ui
                    .scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(text_rect)
                            .layout(Layout::left_to_right(Align::Center)),
                        |ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut app.search)
                                    .id(Id::new("search_box"))
                                    .frame(egui::Frame::NONE)
                                    .desired_width(text_rect.width())
                                    .margin(egui::Margin::symmetric(0, 0))
                                    .font(FontId::proportional(13.0))
                                    .text_color(theme::TEXT)
                                    .hint_text(RichText::new("Cari kamera...").color(theme::MUTED)),
                            )
                        },
                    )
                    .inner;
                if resp.changed() {
                    app.page = 0;
                }
                if has_text {
                    let crect = Rect::from_center_size(
                        Pos2::new(srect.right() - 16.0, cy),
                        egui::vec2(22.0, 22.0),
                    );
                    let cresp = ui.interact(crect, Id::new("search_clear"), Sense::click());
                    let chov = cresp.hovered();
                    if chov {
                        p.circle_filled(crect.center(), 11.0, theme::ELEVATED);
                    }
                    icons::close(
                        &p,
                        Rect::from_center_size(crect.center(), egui::vec2(10.0, 10.0)),
                        if chov { theme::TEXT } else { theme::MUTED },
                        1.6,
                    );
                    if !modal_open
                        && cresp
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .on_hover_text("Hapus pencarian")
                            .clicked()
                    {
                        app.search.clear();
                        app.page = 0;
                        app.focus_search = true;
                    }
                }
            }

        });
}
