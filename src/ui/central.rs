//! Area konten utama: mode fokus 1x1 (RTSP), grid kamera sesuai layout,
//! pagination, dan empty state (terputus / hasil filter kosong).

use super::widgets::*;
use super::Actions;
use crate::theme;
use crate::{icons, App, CamState, GRID_GAP, GRID_PAD, LAYOUTS};
use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Id, Pos2, Rect, Sense, Stroke, StrokeKind,
};
use std::time::Duration;

fn draw_focus(
    app: &mut App,
    ui: &mut egui::Ui,
    full: Rect,
    fi: usize,
    time: f64,
    modal_open: bool,
    act: &mut Actions,
) {
    let card = full.shrink(GRID_PAD);
    let area_resp = ui.interact(card, Id::new("focus_view"), Sense::click());
    let p = ui.painter_at(card);
    let bg = Color32::from_rgb(4, 6, 10);
    p.rect_filled(card, 0.0, bg);

    let cam = &app.cams[fi];
    let tex = app.focus_tex.as_ref().or(cam.tex.as_ref());
    let err = app.focus_err.clone();

    if let Some(tx) = tex {
        let sz = tx.resolution_vec2();
        if sz.x > 0.0 && sz.y > 0.0 {
            p.image(
                tx.id(),
                card,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
    } else if let Some(e) = &err {
        p.text(
            card.center(),
            Align2::CENTER_CENTER,
            short(e, 100),
            FontId::proportional(14.0),
            theme::RED_TEXT,
        );
    } else {
        paint_waiting(ui, &p, card.center(), "Menyambungkan stream RTSP…", time);
    }

    p.rect_stroke(card, 0.0, Stroke::new(1.5, theme::RED), StrokeKind::Inside);

    // Scrim atas & bawah agar overlay terbaca di atas footage terang.
    paint_scrim(
        &p,
        Rect::from_min_size(card.min, egui::vec2(card.width(), 64.0)),
        16,
        125,
        false,
    );
    paint_scrim(
        &p,
        Rect::from_min_size(
            Pos2::new(card.left(), card.bottom() - 92.0),
            egui::vec2(card.width(), 92.0),
        ),
        20,
        185,
        true,
    );

    // Pill status live + info stream NYATA (resolusi & FPS terukur dari frame ffmpeg).
    let (live_label, dot, pulse) = if err.is_some() {
        ("ERROR".to_string(), theme::RED, false)
    } else if app.focus_tex.is_some() {
        let mut s = String::from("LIVE");
        if let Some((w, h)) = app.focus_size {
            s.push_str(&format!(" · {w}×{h}"));
        }
        if app.focus_fps > 0.5 {
            s.push_str(&format!(" · {:.1} FPS", app.focus_fps));
        }
        (s, theme::RED, true)
    } else {
        ("MENYAMBUNGKAN".to_string(), theme::AMBER, true)
    };
    if pulse {
        ui.ctx().request_repaint_after(Duration::from_millis(80));
    }
    paint_overlay_pill(
        &p,
        Pos2::new(card.right() - 14.0, card.top() + 13.0),
        Align2::RIGHT_TOP,
        &live_label,
        dot,
        pulse,
        time,
    );

    // Pill nama kamera di kiri bawah.
    let ng = p.layout_no_wrap(
        short(&cam.name, 40),
        FontId::proportional(14.5),
        theme::TEXT,
    );
    let nh = 32.0;
    let npill = Rect::from_min_size(
        Pos2::new(card.left() + 14.0, card.bottom() - 14.0 - nh),
        egui::vec2(ng.size().x + 20.0, nh),
    );
    p.rect(
        npill,
        8.0,
        Color32::from_rgba_unmultiplied(10, 13, 18, 210),
        Stroke::new(1.0, Color32::from_white_alpha(22)),
        StrokeKind::Inside,
    );
    p.galley(
        Pos2::new(npill.left() + 10.0, npill.center().y - ng.size().y / 2.0),
        ng,
        theme::TEXT,
    );
    if let (Some(e), Some(_)) = (&err, app.focus_tex.as_ref()) {
        outline_text(
            &p,
            Pos2::new(card.left() + 16.0, npill.top() - 8.0),
            Align2::LEFT_BOTTOM,
            &short(e, 100),
            12.5,
            theme::RED_TEXT,
        );
    }

    // Tombol kembali ke grid (overlay).
    let back_rect = Rect::from_min_size(
        Pos2::new(card.left() + 12.0, card.top() + 12.0),
        egui::vec2(172.0, 34.0),
    );
    if !modal_open
        && button_at(
            ui,
            back_rect,
            Id::new("focus_back"),
            "«  Kembali ke Grid",
            BtnKind::Overlay,
            true,
            13.0,
        )
        .clicked()
    {
        act.leave_focus = true;
    }

    // Tooltip hanya saat error; klik ganda di mana saja = keluar mode fokus.
    let r = if let Some(e) = &err {
        area_resp.on_hover_text(e)
    } else {
        area_resp
    };
    if !modal_open && r.double_clicked() {
        act.leave_focus = true;
    }
}

fn draw_tile(ui: &egui::Ui, rect: Rect, cam: &CamState, hover_t: f32, sel_t: f32, time: f64) {
    let p = ui.painter_at(rect);
    let bg = Color32::from_rgb(4, 6, 10);
    p.rect_filled(rect, 0.0, bg);

    if let Some(tex) = &cam.tex {
        let sz = tex.resolution_vec2();
        if sz.x > 0.0 && sz.y > 0.0 {
            p.image(
                tex.id(),
                rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
    } else if let Some(err) = &cam.err {
        p.text(
            rect.center(),
            Align2::CENTER_CENTER,
            short(err, 42),
            FontId::proportional(12.0),
            theme::RED_TEXT,
        );
    } else {
        paint_waiting(ui, &p, rect.center(), "Memuat…", time);
    }

    // Scrim tipis di bawah/atas supaya chip terbaca jelas.
    paint_scrim(
        &p,
        Rect::from_min_size(
            Pos2::new(rect.left(), rect.bottom() - 38.0),
            egui::vec2(rect.width(), 38.0),
        ),
        10,
        110,
        true,
    );
    paint_scrim(
        &p,
        Rect::from_min_size(rect.min, egui::vec2(rect.width(), 34.0)),
        8,
        95,
        false,
    );

    // Garis pemisah tipis 1px antar tile; merah tegas saat hover/terpilih.
    let border = if sel_t > 0.01 {
        lerp_color(theme::BORDER, theme::RED, sel_t)
    } else {
        lerp_color(theme::BORDER, theme::RED_HOVER, hover_t * 0.75)
    };
    let bw = 0.8 + 1.0 * sel_t + 0.5 * hover_t;
    p.rect_stroke(rect, 0.0, Stroke::new(bw, border), StrokeKind::Inside);

    // Pill nama kamera (kiri bawah).
    let max_chars = (((rect.width() - 96.0) / 7.0).floor() as usize).clamp(8, 28);
    let g = p.layout_no_wrap(
        short(&cam.name, max_chars),
        FontId::proportional(12.0),
        theme::TEXT,
    );
    let ph = 24.0;
    let pill = Rect::from_min_size(
        Pos2::new(rect.left() + 8.0, rect.bottom() - 8.0 - ph),
        egui::vec2(g.size().x + 16.0, ph),
    );
    p.rect(
        pill,
        6.0,
        Color32::from_rgba_unmultiplied(10, 13, 18, 205),
        Stroke::new(1.0, Color32::from_white_alpha(22)),
        StrokeKind::Inside,
    );
    p.galley(
        Pos2::new(pill.left() + 8.0, pill.center().y - g.size().y / 2.0),
        g,
        theme::TEXT,
    );

    // Badge mini live (kanan atas): dot merah berkedip halus + LIVE / MEMUAT / ERROR.
    let (label, dot, pulse) = if cam.tex.is_some() && cam.err.is_none() {
        ("LIVE", theme::RED, true)
    } else if cam.err.is_some() {
        ("ERROR", theme::RED, false)
    } else {
        ("MEMUAT", theme::AMBER, true)
    };
    if pulse {
        ui.ctx().request_repaint_after(Duration::from_millis(80));
    }
    let fg = if cam.err.is_some() {
        theme::RED_TEXT
    } else {
        theme::TEXT
    };
    let lg = p.layout_no_wrap(label.to_string(), tabular(10.0), fg);
    let bh = 22.0;
    let badge_w = 14.0 + 6.0 + 5.0 + lg.size().x + 8.0;
    let badge = Rect::from_min_size(
        Pos2::new(rect.right() - 8.0 - badge_w, rect.top() + 8.0),
        egui::vec2(badge_w, bh),
    );
    p.rect(
        badge,
        6.0,
        Color32::from_rgba_unmultiplied(10, 13, 18, 190),
        Stroke::new(1.0, Color32::from_white_alpha(20)),
        StrokeKind::Inside,
    );
    let a = if pulse { pulse_alpha(time) } else { 1.0 };
    p.circle_filled(
        Pos2::new(badge.left() + 12.0, badge.center().y),
        3.0,
        with_alpha(dot, a),
    );
    p.galley(
        Pos2::new(badge.left() + 20.0, badge.center().y - lg.size().y / 2.0),
        lg,
        fg,
    );
}

fn idle_empty(ui: &mut egui::Ui, full: Rect, app_connecting: bool, status_err: bool, status: &str, time: f64, act: &mut Actions) {
    let p = ui.painter_at(full);
    let cx = full.center().x;
    let cy = full.center().y;
    let icon = Rect::from_center_size(Pos2::new(cx, cy - 92.0), egui::vec2(68.0, 68.0));
    p.rect(icon, 16.0, theme::CARD, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
    if app_connecting {
        let c = icon.center();
        for k in 0..10 {
            let ang = time as f32 * 3.2 + k as f32 * std::f32::consts::TAU / 10.0;
            let a = 0.15 + 0.85 * (k as f32 / 10.0);
            p.circle_filled(
                c + egui::vec2(ang.cos(), ang.sin()) * 12.0,
                2.4,
                with_alpha(theme::RED, a),
            );
        }
        ui.ctx().request_repaint_after(Duration::from_millis(50));
    } else {
        icons::camera_outline(&p, icon.shrink(18.0), theme::MUTED, 1.8);
    }
    let (title, sub) = if app_connecting {
        (
            "Menghubungkan ke NVR…",
            "Mencari channel kamera dari NVR…",
        )
    } else {
        (
            "Belum terhubung",
            "Buka Quick Settings di sidebar, isi kredensial NVR, lalu hubungkan.",
        )
    };
    p.text(
        Pos2::new(cx, cy - 34.0),
        Align2::CENTER_CENTER,
        title,
        FontId::proportional(19.0),
        theme::TEXT,
    );
    p.text(
        Pos2::new(cx, cy - 8.0),
        Align2::CENTER_CENTER,
        sub,
        FontId::proportional(13.0),
        theme::MUTED,
    );
    if status_err && !status.is_empty() {
        p.text(
            Pos2::new(cx, cy + 16.0),
            Align2::CENTER_CENTER,
            short(status, 84),
            FontId::proportional(12.0),
            theme::RED_TEXT,
        );
    }
    if !app_connecting {
        let brect = Rect::from_center_size(Pos2::new(cx, cy + 62.0), egui::vec2(196.0, 36.0));
        if button_at(
            ui,
            brect,
            Id::new("empty_open_settings"),
            "Buka Quick Settings",
            BtnKind::Primary,
            true,
            13.0,
        )
        .clicked()
        {
            act.open_settings = true;
        }
        p.text(
            Pos2::new(cx, cy + 102.0),
            Align2::CENTER_CENTER,
            "Ctrl+B sidebar  ·  / cari kamera  ·  1–4 layout  ·  Esc keluar fokus",
            tabular(11.0),
            with_alpha(theme::MUTED, 0.85),
        );
    }
}

pub fn show(app: &mut App, ui: &mut egui::Ui, act: &mut Actions) {
    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(theme::BG)
                .inner_margin(egui::Margin::same(0)),
        )
        .show(ui, |ui| {
            let full = ui.max_rect();
            if full.width() < 4.0 || full.height() < 4.0 {
                return;
            }
            let time = ui.input(|i| i.time);
            // Saat modal terbuka, klik yang menutup modal tidak boleh tembus ke grid.
            let modal_open = app.modal_open;

            // ---------------- MODE FOKUS (1x1 RTSP) ----------------
            if let Some(fi) = app.focus.filter(|&i| i < app.cams.len()) {
                draw_focus(app, ui, full, fi, time, modal_open, act);
                return;
            }

            // ---------------- EMPTY: belum ada kamera ----------------
            if app.cams.is_empty() {
                let connecting = app.connecting;
                let status_err = app.status_err;
                let status = app.status.clone();
                idle_empty(ui, full, connecting, status_err, &status, time, act);
                return;
            }

            let visible = visible_cameras(&app.cams, app.group, &app.search);

            // ---------------- EMPTY: filter / pencarian kosong ----------------
            if visible.is_empty() {
                let p = ui.painter_at(full);
                let cx = full.center().x;
                let cy = full.center().y;
                let icon = Rect::from_center_size(Pos2::new(cx, cy - 86.0), egui::vec2(68.0, 68.0));
                p.rect(icon, 16.0, theme::CARD, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
                icons::search(&p, icon.shrink(20.0), theme::MUTED, 2.0);
                p.text(
                    Pos2::new(cx, cy - 28.0),
                    Align2::CENTER_CENTER,
                    "Tidak ada kamera yang cocok",
                    FontId::proportional(19.0),
                    theme::TEXT,
                );
                p.text(
                    Pos2::new(cx, cy - 2.0),
                    Align2::CENTER_CENTER,
                    "Coba ubah filter grup atau kata kunci pencarian.",
                    FontId::proportional(13.0),
                    theme::MUTED,
                );
                let brect = Rect::from_center_size(Pos2::new(cx, cy + 44.0), egui::vec2(148.0, 36.0));
                if !modal_open
                    && button_at(
                        ui,
                        brect,
                        Id::new("reset_filter"),
                        "Reset Filter",
                        BtnKind::Primary,
                        true,
                        13.0,
                    )
                    .clicked()
                {
                    act.reset_filter = true;
                }
                return;
            }

            // ---------------- GRID KAMERA (full edge-to-edge, tanpa jarak kosong) ----------------
            let (cols, rows) = LAYOUTS[app.layout];
            let cap = (cols * rows).max(1);
            let pages = visible.len().div_ceil(cap).max(1);
            if app.page >= pages {
                app.page = pages - 1;
            }
            let page = app.page;
            let grid_area = full.shrink(GRID_PAD);
            let avail_w = (grid_area.width() - GRID_GAP * (cols as f32 - 1.0)).max(1.0);
            let avail_h = (grid_area.height() - GRID_GAP * (rows as f32 - 1.0)).max(1.0);
            let cw = avail_w / cols as f32;
            let ch = avail_h / rows as f32;
            let start = page * cap;
            let end = (start + cap).min(visible.len());
            let pager_rect = (pages > 1).then(|| {
                Rect::from_center_size(
                    Pos2::new(grid_area.center().x, grid_area.bottom() - 20.0),
                    egui::vec2(146.0, 30.0),
                )
            });
            let over_pager = pager_rect.is_some_and(|pr| ui.rect_contains_pointer(pr));

            for (slot, &real_idx) in visible[start..end].iter().enumerate() {
                let col = slot % cols;
                let row = slot / cols;
                let x0 = grid_area.left() + col as f32 * (cw + GRID_GAP);
                let x1 = if col + 1 == cols {
                    grid_area.right()
                } else {
                    x0 + cw
                };
                let y0 = grid_area.top() + row as f32 * (ch + GRID_GAP);
                let y1 = if row + 1 == rows {
                    grid_area.bottom()
                } else {
                    y0 + ch
                };
                let cell = Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(x1, y1));
                let id = Id::new(("cam_cell", real_idx));
                let resp = ui.interact(cell, id, Sense::click());
                let selected = app.selected == Some(real_idx);
                let hover_t = ui.ctx().animate_bool_with_time(
                    id.with("h"),
                    !over_pager && resp.hovered(),
                    crate::ANIM_FAST,
                );
                let sel_t = ui
                    .ctx()
                    .animate_bool_with_time(id.with("s"), selected, crate::ANIM_FAST);
                let cam = &app.cams[real_idx];
                draw_tile(ui, cell, cam, hover_t, sel_t, time);

                let tip = if let Some(e) = &cam.err {
                    e.clone()
                } else if cam.tex.is_some() {
                    format!("{} — klik 2× untuk fokus", cam.name)
                } else {
                    format!("{} — menunggu gambar", cam.name)
                };
                let resp = if over_pager {
                    resp
                } else {
                    resp.on_hover_cursor(CursorIcon::PointingHand)
                        .on_hover_text(tip)
                };
                if !modal_open && !over_pager && resp.double_clicked() {
                    act.enter_focus = Some(real_idx);
                } else if !modal_open && !over_pager && resp.clicked() {
                    app.selected = Some(real_idx);
                }
            }

            // ---------------- Pagination melayang (bila kamera > kapasitas layout) ----------------
            if let Some(pill) = pager_rect {
                let fp = ui.painter_at(pill);
                fp.rect(
                    pill,
                    8.0,
                    Color32::from_rgba_unmultiplied(10, 13, 18, 218),
                    Stroke::new(1.0, Color32::from_white_alpha(28)),
                    StrokeKind::Inside,
                );
                let has_prev = page > 0;
                let has_next = page + 1 < pages;
                let prev_rect = Rect::from_min_size(
                    Pos2::new(pill.left() + 4.0, pill.top() + 3.0),
                    egui::vec2(30.0, 24.0),
                );
                if !modal_open
                    && button_at(
                        ui,
                        prev_rect,
                        Id::new("page_prev"),
                        "‹",
                        BtnKind::Overlay,
                        has_prev,
                        14.0,
                    )
                    .clicked()
                    && has_prev
                {
                    act.prev_page = true;
                }
                let next_rect = Rect::from_min_size(
                    Pos2::new(pill.right() - 34.0, pill.top() + 3.0),
                    egui::vec2(30.0, 24.0),
                );
                if !modal_open
                    && button_at(
                        ui,
                        next_rect,
                        Id::new("page_next"),
                        "›",
                        BtnKind::Overlay,
                        has_next,
                        14.0,
                    )
                    .clicked()
                    && has_next
                {
                    act.next_page = true;
                }
                let page_txt = format!("{} / {}", page + 1, pages);
                fp.text(
                    pill.center(),
                    Align2::CENTER_CENTER,
                    &page_txt,
                    tabular(12.0),
                    theme::TEXT_SOFT,
                );
            }
        });
}
