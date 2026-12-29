//! Lenz UI — "Obsidian Minimalist Command Center · Red Edition".
//! Modul ini hanya mengatur tampilan & interaksi; seluruh state koneksi,
//! snapshot ISAPI, dan stream RTSP tetap memakai jalur lama di `main.rs`.

#![allow(deprecated)]

mod central;
mod modal;
mod sidebar;
mod topbar;
mod widgets;

pub use widgets::install_theme;

use crate::groups::Group;
use crate::{App, LAYOUTS, SIDEBAR_RAIL_W, SIDEBAR_W};
use eframe::egui::{self, Id};

/// Aksi UI yang dikumpulkan selama frame lalu diterapkan setelah semua panel digambar
/// (menghindari borrow ganda pada `App`).
#[derive(Default)]
pub(crate) struct Actions {
    pub toggle_conn: bool,
    pub new_layout: Option<usize>,
    pub new_group: Option<Group>,
    pub open_settings: bool,
    pub enter_focus: Option<usize>,
    pub leave_focus: bool,
    pub reset_filter: bool,
    pub prev_page: bool,
    pub next_page: bool,
    pub toggle_collapse: bool,
}

impl App {
    fn set_layout(&mut self, idx: usize) {
        if idx >= LAYOUTS.len() {
            return;
        }
        self.page = 0;
        if self.layout != idx {
            self.layout = idx;
            self.cfg.ui_layout = idx;
            self.cfg.save();
        }
    }

    fn toggle_sidebar(&mut self) {
        self.sidebar_collapsed = !self.sidebar_collapsed;
        self.cfg.ui_sidebar_collapsed = self.sidebar_collapsed;
        self.cfg.save();
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        // Auto-connect & event streaming (tidak diubah dari versi sebelumnya).
        if self.auto_connect {
            self.auto_connect = false;
            self.start(&ctx);
        }
        self.handle_events(&ctx);
        if self.auto_focus && !self.cams.is_empty() {
            self.auto_focus = false;
            self.start_focus(0, &ctx);
        }

        // ---------------- Keyboard shortcuts global ----------------
        // Diabaikan saat sedang mengetik di input atau saat modal terbuka
        // (Esc untuk modal ditangani oleh egui::Modal).
        if !self.modal_open {
            let typing = ctx.memory(|m| m.focused().is_some());
            let (toggle_sb, open_search, esc, layout_key) = ctx.input(|i| {
                let cmd = i.modifiers.command;
                let plain = !cmd && !i.modifiers.alt;
                let lay = if !typing && plain {
                    if i.key_pressed(egui::Key::Num1) {
                        Some(0)
                    } else if i.key_pressed(egui::Key::Num2) {
                        Some(1)
                    } else if i.key_pressed(egui::Key::Num3) {
                        Some(2)
                    } else if i.key_pressed(egui::Key::Num4) {
                        Some(3)
                    } else {
                        None
                    }
                } else {
                    None
                };
                (
                    !typing && cmd && i.key_pressed(egui::Key::B),
                    !typing
                        && ((cmd && i.key_pressed(egui::Key::K))
                            || (plain && i.key_pressed(egui::Key::Slash))),
                    !typing && i.key_pressed(egui::Key::Escape),
                    lay,
                )
            });
            if toggle_sb {
                self.toggle_sidebar();
            }
            if open_search {
                self.focus_search = true;
            }
            if let Some(li) = layout_key {
                self.set_layout(li);
                if self.focus.is_some() {
                    self.leave_focus();
                }
            }
            if esc && self.focus.is_some() {
                self.leave_focus();
            }
        }

        // ---------------- Gambar panel: sidebar → topbar → konten ----------------
        let sel_before = self.selected;
        let modal_was_open = self.modal_open;
        let pending_restore = self.modal_sel_restore.take();
        let mut act = Actions::default();
        let sb_w = ctx.animate_value_with_time(
            Id::new("sidebar_w"),
            if self.sidebar_collapsed {
                SIDEBAR_RAIL_W
            } else {
                SIDEBAR_W
            },
            crate::ANIM_SIDEBAR,
        );
        sidebar::show(self, ui, &mut act, sb_w);
        topbar::show(self, ui, &mut act);
        central::show(self, ui, &mut act);

        // ---------------- Terapkan aksi ----------------
        if act.toggle_conn {
            if self.connected || self.connecting {
                self.stop_stream();
                self.status = "Terputus.".into();
                self.status_err = false;
                self.cfg.save();
            } else {
                self.start(&ctx);
            }
        }
        if let Some(i) = act.new_layout {
            self.set_layout(i);
            if self.focus.is_some() {
                self.leave_focus();
            }
        }
        if let Some(g) = act.new_group {
            self.group = g;
            self.page = 0;
            if self.focus.is_some() {
                self.leave_focus();
            }
        }
        if act.reset_filter {
            self.group = Group::All;
            self.search.clear();
            self.page = 0;
            if self.focus.is_some() {
                self.leave_focus();
            }
        }
        if act.prev_page {
            self.page = self.page.saturating_sub(1);
        }
        if act.next_page {
            self.page += 1;
        }
        if let Some(i) = act.enter_focus {
            self.start_focus(i, &ctx);
        } else if act.leave_focus {
            self.leave_focus();
        }
        if act.toggle_collapse {
            self.toggle_sidebar();
        }
        if act.open_settings {
            self.open_settings();
        }

        if self.modal_open {
            modal::show(self, &ctx);
        }

        // Klik yang menutup modal bisa "tembus" ke tile di bawahnya pada frame yang
        // sama/berikutnya; pulihkan seleksi ke kondisi sebelum modal dibuka.
        if let Some(prev) = pending_restore {
            self.selected = prev;
        }
        if modal_was_open && !self.modal_open {
            self.modal_sel_restore = Some(sel_before);
        }
    }
}
