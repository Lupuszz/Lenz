//! Modal Quick Settings: semua input konfigurasi lama, tetap terikat ke
//! `Config` yang sama (config.json), dengan tombol Simpan & Hubungkan Ulang.

use super::widgets::*;
use crate::theme;
use crate::{icons, App};
use eframe::egui::{self, Align, Color32, CursorIcon, Id, Layout, RichText, Sense, Stroke};

pub fn show(app: &mut App, ctx: &egui::Context) {
    let mut apply = false;
    let mut cancel = false;
    let mut show_pass = app.show_pass;
    let modal_err = app.modal_err.clone();
    let t = ctx.animate_bool_with_time(Id::new("modal_fade"), true, crate::ANIM_FAST);

    let resp = egui::Modal::new(Id::new("quick_settings"))
        .backdrop_color(Color32::from_black_alpha(178))
        .frame(
            egui::Frame::new()
                .fill(theme::SURFACE)
                .stroke(Stroke::new(1.0, theme::BORDER))
                .corner_radius(12)
                .inner_margin(egui::Margin::same(20)),
        )
        .show(ctx, |ui| {
            ui.set_width(420.0);
            ui.multiply_opacity(t);
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);

            // ---------------- Header ----------------
            ui.horizontal(|ui| {
                let (brect, _) = ui.allocate_exact_size(egui::vec2(34.0, 34.0), Sense::hover());
                ui.painter().rect_filled(brect, 9.0, with_alpha(theme::RED, 0.14));
                icons::sliders(ui.painter(), brect.shrink(8.0), theme::RED_TEXT, 1.7);
                ui.add_space(2.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(RichText::new("Quick Settings").size(16.5).color(theme::TEXT));
                    ui.label(
                        RichText::new("Pengaturan koneksi NVR · Lenz")
                            .size(11.0)
                            .color(theme::MUTED),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (crect, cresp) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), Sense::click());
                    let chov = cresp.hovered();
                    if chov {
                        ui.painter().circle_filled(crect.center(), 13.0, theme::ELEVATED);
                    }
                    icons::close(
                        ui.painter(),
                        egui::Rect::from_center_size(crect.center(), egui::vec2(12.0, 12.0)),
                        if chov { theme::TEXT } else { theme::MUTED },
                        1.7,
                    );
                    if cresp
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .on_hover_text("Tutup (Esc)")
                        .clicked()
                    {
                        cancel = true;
                    }
                });
            });
            ui.add_space(2.0);
            let (div, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), Sense::hover());
            ui.painter().rect_filled(div, 0.0, theme::BORDER);
            ui.add_space(2.0);

            let Some(draft) = app.settings_draft.as_mut() else {
                return;
            };

            // ---------------- IP NVR ----------------
            field_label(ui, "IP NVR");
            input_box(
                ui,
                &mut draft.host,
                false,
                420.0,
                "192.0.2.10",
                Id::new("qs_host"),
                "IP NVR/DVR/kamera, mis. 192.0.2.10",
            );

            // ---------------- PORT HTTP + USERNAME ----------------
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    field_label(ui, "PORT HTTP");
                    drag_box(ui, &mut draft.port, 1..=65535, 1.0, "", 120.0);
                });
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    field_label(ui, "USERNAME");
                    input_box(
                        ui,
                        &mut draft.user,
                        false,
                        292.0,
                        "admin",
                        Id::new("qs_user"),
                        "Username NVR",
                    );
                });
            });

            // ---------------- PASSWORD dengan toggle show/hide ----------------
            field_label(ui, "PASSWORD");
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                input_box(
                    ui,
                    &mut draft.password,
                    !show_pass,
                    374.0,
                    "Password NVR",
                    Id::new("qs_pass"),
                    "Password NVR",
                );
                let (erect, eresp) = ui.allocate_exact_size(egui::vec2(38.0, 36.0), Sense::click());
                draw_icon_button_bg(ui, erect, eresp.hovered(), 7.0);
                icons::eye(
                    ui.painter(),
                    egui::Rect::from_center_size(erect.center(), egui::vec2(17.0, 17.0)),
                    if eresp.hovered() { theme::TEXT } else { theme::MUTED },
                    1.6,
                    show_pass,
                );
                if eresp
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text(if show_pass {
                        "Sembunyikan password"
                    } else {
                        "Tampilkan password"
                    })
                    .clicked()
                {
                    show_pass = !show_pass;
                }
            });

            // ---------------- Checkbox Sub-stream & Simpan password ----------------
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 20.0;
                toggle_box(ui, &mut draft.sub_stream, "Sub-stream")
                    .on_hover_text("Matikan untuk snapshot resolusi utama (lebih berat)");
                toggle_box(ui, &mut draft.remember, "Simpan password").on_hover_text(
                    "Password disimpan sebagai teks biasa di %APPDATA%\\cctv-viewer\\config.json",
                );
            });

            // ---------------- INTERVAL ----------------
            field_label(ui, "INTERVAL");
            drag_box(ui, &mut draft.interval_ms, 200..=10_000, 10.0, " ms", 160.0);
            ui.label(
                RichText::new(if draft.sub_stream {
                    "Snapshot sub-stream (lebih ringan, cocok untuk banyak kamera)"
                } else {
                    "Snapshot main-stream (resolusi penuh, lebih berat)"
                })
                .size(10.5)
                .color(theme::MUTED),
            );

            if let Some(err) = &modal_err {
                ui.add_space(2.0);
                ui.label(RichText::new(err).size(12.0).color(theme::RED_TEXT));
            }

            ui.add_space(4.0);
            let (fdiv, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), Sense::hover());
            ui.painter().rect_filled(fdiv, 0.0, theme::BORDER);
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Tersimpan ke config aplikasi")
                        .size(10.5)
                        .color(theme::MUTED),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if button(ui, "Simpan & Hubungkan Ulang", BtnKind::Primary, true, 13.0).clicked() {
                        apply = true;
                    }
                    ui.add_space(2.0);
                    if button(ui, "Batal", BtnKind::Ghost, true, 13.0).clicked() {
                        cancel = true;
                    }
                });
            });
        });

    app.show_pass = show_pass;
    if resp.should_close() {
        cancel = true;
    }

    if apply {
        let valid = app.settings_draft.as_ref().is_some_and(|d| {
            !d.host.trim().is_empty() && !d.user.trim().is_empty() && !d.password.is_empty()
        });
        if !valid {
            app.modal_err = Some("IP, username, dan password wajib diisi.".into());
        } else if let Some(d) = app.settings_draft.take() {
            app.cfg.host = d.host.trim().to_string();
            app.cfg.port = d.port.clamp(1, 65535);
            app.cfg.user = d.user.trim().to_string();
            app.cfg.password = d.password;
            app.cfg.remember = d.remember;
            app.cfg.sub_stream = d.sub_stream;
            app.cfg.interval_ms = d.interval_ms.clamp(200, 10_000);
            app.cfg.save();
            app.modal_open = false;
            app.modal_err = None;
            app.start(ctx);
        }
    } else if cancel {
        app.close_settings();
    }
}
