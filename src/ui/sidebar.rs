//! Sidebar kiri Lenz: branding, status NVR real-time, filter grup kamera,
//! Quick Settings (buka modal), dan tombol collapse (rail ikon 64px).

use super::widgets::*;
use super::Actions;
use crate::groups::Group;
use crate::theme;
use crate::{icons, App, ANIM_FAST};
use eframe::egui::{self, Align2, Color32, CursorIcon, FontId, Id, Pos2, Rect, Sense, Stroke, StrokeKind};

pub fn show(app: &mut App, ui: &mut egui::Ui, act: &mut Actions, sb_w: f32) {
    let counts = group_counts(&app.cams);
    let modal_open = app.modal_open;
    let qs_summary = format!(
        "{} · {} · {} ms",
        short(app.cfg.user.trim(), 12),
        if app.cfg.sub_stream {
            "Sub-stream"
        } else {
            "Main-stream"
        },
        app.cfg.interval_ms
    );
    let nvr_state: u8 = if app.connected && !app.status_err {
        0
    } else if app.connecting {
        1
    } else {
        2
    };
    let host = app.cfg.host.trim().to_string();
    let port = app.cfg.port;
    let hostport = format!(
        "{} : {}",
        short(&host, if sb_w < 150.0 { 10 } else { 18 }),
        port
    );
    let status_msg = app.status.clone();
    let group = app.group;

    egui::Panel::left("sidebar")
        .resizable(false)
        .exact_size(sb_w)
        .frame(
            egui::Frame::new()
                .fill(theme::SURFACE)
                .inner_margin(egui::Margin::same(0)),
        )
        .show(ui, |ui| {
            let rect = ui.max_rect();
            let p = ui.painter().clone();
            let rail = rect.width() < 150.0;
            let (left, top, bottom, width) = (rect.left(), rect.top(), rect.bottom(), rect.width());
            let cx = rect.center().x;
            let time = ui.input(|i| i.time);

            // Garis pemisah kanan 1px.
            p.rect_filled(
                Rect::from_min_size(Pos2::new(rect.right() - 1.0, top), egui::vec2(1.0, rect.height())),
                0.0,
                theme::BORDER,
            );

            // ---------------- Branding header ----------------
            if rail {
                let badge = Rect::from_center_size(Pos2::new(cx, top + 30.0), egui::vec2(34.0, 34.0));
                p.image(
                    app.logo_tex.id(),
                    badge,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
                ui.interact(badge, Id::new("brand_badge"), Sense::hover())
                    .on_hover_text("Lenz — Hikvision ISAPI · RTSP");
            } else {
                let badge = Rect::from_min_size(Pos2::new(left + 14.0, top + 9.0), egui::vec2(42.0, 42.0));
                p.image(
                    app.logo_tex.id(),
                    badge,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
                p.text(
                    Pos2::new(left + 58.0, top + 25.0),
                    Align2::LEFT_CENTER,
                    "Lenz",
                    FontId::proportional(19.0),
                    theme::TEXT,
                );
                p.text(
                    Pos2::new(left + 58.0, top + 45.0),
                    Align2::LEFT_CENTER,
                    "Hikvision ISAPI · RTSP",
                    FontId::proportional(10.5),
                    theme::MUTED,
                );
            }
            p.rect_filled(
                Rect::from_min_size(Pos2::new(left, top + 60.0), egui::vec2(width, 1.0)),
                0.0,
                theme::BORDER,
            );

            // ---------------- NVR Status Card ----------------
            let (st_label, st_dot, st_pulse) = match nvr_state {
                0 => ("Connected", theme::RED, true),
                1 => ("Connecting...", theme::AMBER, true),
                _ => ("Disconnected", theme::MUTED, false),
            };
            if st_pulse {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(80));
            }
            let dot_alpha = if st_pulse { pulse_alpha(time) } else { 1.0 };
            if rail {
                let card = Rect::from_center_size(Pos2::new(cx, top + 94.0), egui::vec2(44.0, 44.0));
                let resp = ui.interact(card, Id::new("nvr_card_rail"), Sense::hover());
                p.rect(card, 10.0, theme::CARD, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
                p.circle_filled(card.center(), 4.5, with_alpha(st_dot, dot_alpha));
                resp.on_hover_text(format!("{st_label}\n{host}:{port}\n{status_msg}"));
            } else {
                let card = Rect::from_min_size(Pos2::new(left + 12.0, top + 70.0), egui::vec2(width - 24.0, 56.0));
                let resp = ui.interact(card, Id::new("nvr_card"), Sense::hover());
                p.rect(card, 9.0, theme::CARD, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
                p.circle_filled(Pos2::new(card.left() + 16.0, card.top() + 19.0), 3.5, with_alpha(st_dot, dot_alpha));
                p.text(
                    Pos2::new(card.left() + 27.0, card.top() + 19.0),
                    Align2::LEFT_CENTER,
                    st_label,
                    FontId::proportional(12.5),
                    if nvr_state == 0 { theme::TEXT } else { theme::TEXT_SOFT },
                );
                p.text(
                    Pos2::new(card.left() + 12.0, card.top() + 40.0),
                    Align2::LEFT_CENTER,
                    &hostport,
                    tabular(11.5),
                    theme::MUTED,
                );
                resp.on_hover_text(format!("{host}:{port}\n{status_msg}"));
            }

            // ---------------- Camera Groups ----------------
            let rows_top = if rail { top + 132.0 } else { top + 150.0 };
            let row_h = if rail { 36.0 } else { 32.0 };
            let row_gap = 4.0;
            if !rail {
                p.text(
                    Pos2::new(left + 16.0, top + 137.0),
                    Align2::LEFT_CENTER,
                    "CAMERA GROUPS",
                    FontId::proportional(10.0),
                    theme::MUTED,
                );
            }
            for (gi, g) in Group::ALL.iter().enumerate() {
                let active = group == *g;
                let count_txt = counts[gi].to_string();
                if rail {
                    let row = Rect::from_center_size(
                        Pos2::new(cx, rows_top + gi as f32 * (row_h + row_gap) + row_h / 2.0),
                        egui::vec2(44.0, row_h),
                    );
                    let resp = ui.interact(row, Id::new(("grp_rail", g.key())), Sense::click());
                    let hov = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), ANIM_FAST);
                    if active || hov > 0.01 {
                        let fill = if active {
                            theme::CARD
                        } else {
                            lerp_color(Color32::TRANSPARENT, theme::CARD, hov)
                        };
                        let stroke = if active {
                            Stroke::new(1.0, with_alpha(theme::RED, 0.45))
                        } else {
                            Stroke::new(1.0, lerp_color(Color32::TRANSPARENT, theme::BORDER, hov))
                        };
                        p.rect(row, 8.0, fill, stroke, StrokeKind::Inside);
                    }
                    let ic = Rect::from_center_size(row.center(), egui::vec2(17.0, 17.0));
                    icons::group_icon(*g)(
                        &p,
                        ic,
                        if active { theme::TEXT } else { theme::TEXT_SOFT },
                        1.7,
                    );
                    let cg = p.layout_no_wrap(
                        count_txt,
                        tabular(9.5),
                        if active { theme::BG } else { theme::MUTED },
                    );
                    let bw = (cg.size().x + 8.0).max(16.0);
                    let brect = Rect::from_min_size(
                        Pos2::new(row.right() - bw - 1.0, row.top() + 2.0),
                        egui::vec2(bw, 14.0),
                    );
                    p.rect_filled(brect, 7.0, if active { theme::RED } else { theme::ELEVATED });
                    p.galley(
                        Pos2::new(
                            brect.center().x - cg.size().x / 2.0,
                            brect.center().y - cg.size().y / 2.0,
                        ),
                        cg,
                        if active { theme::BG } else { theme::MUTED },
                    );
                    let resp = resp
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .on_hover_text(format!("{} — {} kamera", g.label(), counts[gi]));
                    if !modal_open && resp.clicked() && !active {
                        act.new_group = Some(*g);
                    }
                } else {
                    let row = Rect::from_min_size(
                        Pos2::new(left + 10.0, rows_top + gi as f32 * (row_h + row_gap)),
                        egui::vec2(width - 20.0, row_h),
                    );
                    let resp = ui.interact(row, Id::new(("grp", g.key())), Sense::click());
                    let hov = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), ANIM_FAST);
                    if active || hov > 0.01 {
                        let fill = if active {
                            theme::CARD
                        } else {
                            lerp_color(Color32::TRANSPARENT, theme::CARD, hov)
                        };
                        let stroke = if active {
                            Stroke::new(1.0, with_alpha(theme::RED, 0.45))
                        } else {
                            Stroke::new(1.0, lerp_color(Color32::TRANSPARENT, theme::BORDER, hov))
                        };
                        p.rect(row, 7.0, fill, stroke, StrokeKind::Inside);
                    }
                    if active {
                        p.rect_filled(
                            Rect::from_min_size(
                                Pos2::new(row.left(), row.center().y - 8.0),
                                egui::vec2(2.5, 16.0),
                            ),
                            1.2,
                            theme::RED,
                        );
                    }
                    let ic = Rect::from_center_size(
                        Pos2::new(row.left() + 22.0, row.center().y),
                        egui::vec2(16.0, 16.0),
                    );
                    icons::group_icon(*g)(
                        &p,
                        ic,
                        if active {
                            theme::TEXT
                        } else if hov > 0.5 {
                            theme::TEXT_SOFT
                        } else {
                            theme::MUTED
                        },
                        1.6,
                    );
                    p.text(
                        Pos2::new(row.left() + 38.0, row.center().y),
                        Align2::LEFT_CENTER,
                        g.label(),
                        FontId::proportional(13.0),
                        if active { theme::TEXT } else { theme::TEXT_SOFT },
                    );
                    let cg = p.layout_no_wrap(
                        count_txt,
                        tabular(11.0),
                        if active { theme::BG } else { theme::MUTED },
                    );
                    let bw = (cg.size().x + 14.0).max(24.0);
                    let brect = Rect::from_center_size(
                        Pos2::new(row.right() - 8.0 - bw / 2.0, row.center().y),
                        egui::vec2(bw, 20.0),
                    );
                    p.rect_filled(brect, 6.0, if active { theme::RED } else { theme::ELEVATED });
                    p.galley(
                        Pos2::new(
                            brect.center().x - cg.size().x / 2.0,
                            brect.center().y - cg.size().y / 2.0,
                        ),
                        cg,
                        if active { theme::BG } else { theme::MUTED },
                    );
                    let resp = resp
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .on_hover_text(format!("Tampilkan grup {}", g.label()));
                    if !modal_open && resp.clicked() && !active {
                        act.new_group = Some(*g);
                    }
                }
            }

            // ---------------- Bawah: Quick Settings + Collapse ----------------
            let collapse_h = 32.0;
            let collapse_rect = if rail {
                Rect::from_min_size(
                    Pos2::new(cx - 22.0, bottom - 12.0 - collapse_h),
                    egui::vec2(44.0, collapse_h),
                )
            } else {
                Rect::from_min_size(
                    Pos2::new(left + 10.0, bottom - 12.0 - collapse_h),
                    egui::vec2(width - 20.0, collapse_h),
                )
            };
            let qs_rect = if rail {
                Rect::from_min_size(
                    Pos2::new(cx - 22.0, collapse_rect.top() - 8.0 - 44.0),
                    egui::vec2(44.0, 44.0),
                )
            } else {
                Rect::from_min_size(
                    Pos2::new(left + 12.0, collapse_rect.top() - 8.0 - 52.0),
                    egui::vec2(width - 24.0, 52.0),
                )
            };

            let resp_q = ui.interact(
                qs_rect,
                Id::new(if rail { "quick_settings_rail" } else { "quick_settings" }),
                Sense::click(),
            );
            let qh = ui.ctx().animate_bool_with_time(resp_q.id.with("h"), resp_q.hovered(), ANIM_FAST);
            let qfill = lerp_color(theme::CARD, theme::ELEVATED, qh);
            let qstroke = Stroke::new(
                1.0,
                lerp_color(theme::BORDER, with_alpha(theme::RED, 0.75), qh),
            );
            p.rect(qs_rect, if rail { 10.0 } else { 8.0 }, qfill, qstroke, StrokeKind::Inside);
            if rail {
                icons::sliders(
                    &p,
                    Rect::from_center_size(qs_rect.center(), egui::vec2(18.0, 18.0)),
                    lerp_color(theme::RED_TEXT, theme::RED, qh),
                    1.7,
                );
                let resp_q = resp_q
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text(format!("Quick Settings\n{qs_summary}"));
                if !modal_open && resp_q.clicked() {
                    act.open_settings = true;
                }
            } else {
                icons::sliders(
                    &p,
                    Rect::from_center_size(
                        Pos2::new(qs_rect.left() + 22.0, qs_rect.center().y),
                        egui::vec2(17.0, 17.0),
                    ),
                    lerp_color(theme::RED_TEXT, theme::RED, qh),
                    1.7,
                );
                p.text(
                    Pos2::new(qs_rect.left() + 40.0, qs_rect.top() + 17.0),
                    Align2::LEFT_CENTER,
                    "Quick Settings",
                    FontId::proportional(12.5),
                    theme::TEXT,
                );
                p.text(
                    Pos2::new(qs_rect.left() + 40.0, qs_rect.top() + 35.0),
                    Align2::LEFT_CENTER,
                    short(&qs_summary, 28),
                    tabular(10.5),
                    theme::MUTED,
                );
                let resp_q = resp_q
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text(format!("Buka pengaturan koneksi\n{qs_summary}"));
                if !modal_open && resp_q.clicked() {
                    act.open_settings = true;
                }
            }

            let resp_c = ui.interact(collapse_rect, Id::new("collapse_btn"), Sense::click());
            let ch = ui.ctx().animate_bool_with_time(resp_c.id.with("h"), resp_c.hovered(), ANIM_FAST);
            if ch > 0.01 {
                p.rect_filled(
                    collapse_rect,
                    7.0,
                    lerp_color(Color32::TRANSPARENT, theme::CARD, ch),
                );
            }
            if rail {
                icons::chevrons_right(
                    &p,
                    Rect::from_center_size(collapse_rect.center(), egui::vec2(14.0, 14.0)),
                    if ch > 0.5 { theme::TEXT } else { theme::MUTED },
                    1.6,
                );
                let r = resp_c
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text("Lebarkan sidebar (Ctrl+B)");
                if !modal_open && r.clicked() {
                    act.toggle_collapse = true;
                }
            } else {
                icons::chevrons_left(
                    &p,
                    Rect::from_center_size(
                        Pos2::new(collapse_rect.left() + 18.0, collapse_rect.center().y),
                        egui::vec2(13.0, 13.0),
                    ),
                    if ch > 0.5 { theme::TEXT } else { theme::MUTED },
                    1.6,
                );
                p.text(
                    Pos2::new(collapse_rect.left() + 32.0, collapse_rect.center().y),
                    Align2::LEFT_CENTER,
                    "Collapse",
                    FontId::proportional(12.0),
                    if ch > 0.5 { theme::TEXT } else { theme::MUTED },
                );
                p.text(
                    Pos2::new(collapse_rect.right() - 8.0, collapse_rect.center().y),
                    Align2::RIGHT_CENTER,
                    "Ctrl+B",
                    tabular(10.0),
                    with_alpha(theme::MUTED, 0.8),
                );
                let r = resp_c
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text("Ciutkan sidebar (Ctrl+B)");
                if !modal_open && r.clicked() {
                    act.toggle_collapse = true;
                }
            }
        });
}
