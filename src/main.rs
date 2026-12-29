#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod groups;
mod hik;
mod icons;
mod ui;

use eframe::egui;
use groups::Group;
use hik::{Channel, Discovery, HikClient};
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Token warna "Obsidian Minimalist Command Center — Red Edition".
mod theme {
    use eframe::egui::Color32;
    pub const BG: Color32 = Color32::from_rgb(10, 13, 18); // #0A0D12 matte obsidian
    pub const SURFACE: Color32 = Color32::from_rgb(15, 19, 26); // #0F131A sidebar/topbar
    pub const CARD: Color32 = Color32::from_rgb(20, 25, 35); // #141923 card/input
    pub const ELEVATED: Color32 = Color32::from_rgb(24, 29, 40);
    pub const BORDER: Color32 = Color32::from_rgb(30, 36, 46); // #1E242E
    pub const BORDER_STRONG: Color32 = Color32::from_rgb(48, 57, 72);
    pub const TEXT: Color32 = Color32::from_rgb(243, 244, 246); // #F3F4F6
    pub const TEXT_SOFT: Color32 = Color32::from_rgb(203, 210, 222);
    pub const MUTED: Color32 = Color32::from_rgb(139, 149, 165); // #8B95A5
    pub const RED: Color32 = Color32::from_rgb(239, 68, 68); // #EF4444 crimson
    pub const RED_HOVER: Color32 = Color32::from_rgb(220, 38, 38); // #DC2626
    pub const RED_DOWN: Color32 = Color32::from_rgb(185, 28, 28);
    pub const RED_TEXT: Color32 = Color32::from_rgb(252, 165, 165);
    pub const AMBER: Color32 = Color32::from_rgb(245, 158, 11);
}

const RTSP_PORT: u16 = 554;
const GRID_GAP: f32 = 0.0;
const GRID_PAD: f32 = 0.0;
const SIDEBAR_W: f32 = 240.0;
const SIDEBAR_RAIL_W: f32 = 64.0;
const TOPBAR_H: f32 = 56.0;
/// Pilihan layout grid: (kolom, baris). Default indeks 3 = 4x3.
const LAYOUTS: [(usize, usize); 4] = [(1, 1), (2, 2), (3, 3), (4, 3)];
const DEFAULT_LAYOUT: usize = 3;
const ANIM_FAST: f32 = 0.15;
const ANIM_SIDEBAR: f32 = 0.18;

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Config {
    host: String,
    port: u16,
    user: String,
    password: String,
    remember: bool,
    sub_stream: bool,
    interval_ms: u64,
    /// Preferensi UI (opsional; key lama tidak berubah sehingga config lama tetap terbaca).
    ui_sidebar_collapsed: bool,
    ui_layout: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            host: String::new(),
            port: 80,
            user: "admin".into(),
            password: String::new(),
            remember: false,
            sub_stream: true,
            interval_ms: 500,
            ui_sidebar_collapsed: false,
            ui_layout: DEFAULT_LAYOUT,
        }
    }
}

fn config_path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("CCTV_CONFIG") {
        return Some(PathBuf::from(p));
    }
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join(".config")))?;
    Some(base.join("cctv-viewer").join("config.json"))
}

impl Config {
    fn load() -> Self {
        let Some(p) = config_path() else {
            return Self::default();
        };
        let Ok(txt) = std::fs::read_to_string(&p) else {
            return Self::default();
        };
        serde_json::from_str(txt.trim_start_matches('\u{feff}')).unwrap_or_default()
    }

    fn save(&self) {
        let Some(p) = config_path() else {
            return;
        };
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let mut c = self.clone();
        if !c.remember {
            c.password.clear();
        }
        if let Ok(txt) = serde_json::to_string_pretty(&c) {
            let _ = std::fs::write(&p, txt);
        }
    }
}

enum Event {
    Connected {
        device: String,
        channels: Vec<Channel>,
    },
    Failed(String),
    Frame {
        cam: usize,
        width: usize,
        height: usize,
        rgb: Vec<u8>,
    },
    CamError {
        cam: usize,
        msg: String,
    },
    FocusFrame {
        cam: usize,
        width: usize,
        height: usize,
        rgb: Vec<u8>,
    },
    FocusError {
        cam: usize,
        msg: String,
    },
}

struct FocusSession {
    stop: Arc<AtomicBool>,
    child: Arc<Mutex<Child>>,
}

fn pct_encode(s: &str) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(b as char)
            }
            _ => {
                let _ = write!(&mut out, "%{:02X}", b);
            }
        }
    }
    out
}

fn ffmpeg_path() -> PathBuf {
    if let Some(p) = std::env::var_os("CCTV_FFMPEG") {
        return PathBuf::from(p);
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("bin").join("ffmpeg.exe"));
            candidates.push(dir.join("ffmpeg.exe"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("bin").join("ffmpeg.exe"));
        candidates.push(cwd.join("ffmpeg.exe"));
    }
    for c in candidates {
        if c.is_file() {
            return c;
        }
    }
    PathBuf::from("ffmpeg")
}

fn find_sub(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

fn error_tail(buf: &Arc<Mutex<String>>) -> String {
    let b = buf.lock().map(|g| g.clone()).unwrap_or_default();
    let t = b.trim();
    if t.is_empty() {
        return String::new();
    }
    let lines: Vec<&str> = t.lines().collect();
    let start = lines.len().saturating_sub(3);
    lines[start..].join(" | ")
}

/// Jalankan ffmpeg RTSP -> MJPEG di pipe stdout, decode tiap frame, kirim ke UI.
fn start_focus_worker(
    cfg: &Config,
    cam_idx: usize,
    stream_id: u32,
    tx: Sender<Event>,
    ctx: egui::Context,
) -> Option<FocusSession> {
    let stop = Arc::new(AtomicBool::new(false));
    let ffmpeg = ffmpeg_path();
    let pass_enc = pct_encode(&cfg.password);
    let url = format!(
        "rtsp://{}:{}@{}:{}/Streaming/Channels/{}",
        pct_encode(cfg.user.trim()),
        pass_enc,
        cfg.host.trim(),
        RTSP_PORT,
        stream_id
    );
    let mut cmd = Command::new(&ffmpeg);
    cmd.args([
        "-hide_banner",
        "-loglevel",
        "error",
        "-nostdin",
        "-rtsp_transport",
        "tcp",
        "-i",
        &url,
        "-an",
        "-sn",
        "-dn",
        "-vf",
        "fps=15",
        "-f",
        "image2pipe",
        "-vcodec",
        "mjpeg",
        "-q:v",
        "6",
        "-",
    ])
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            let _ = tx.send(Event::FocusError {
                cam: cam_idx,
                msg: format!(
                    "ffmpeg gagal dijalankan ({e}). Pastikan ffmpeg.exe ada di folder bin aplikasi."
                ),
            });
            ctx.request_repaint();
            return None;
        }
    };
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let child = Arc::new(Mutex::new(child));
    let child_thread = child.clone();
    let stop_thread = stop.clone();
    let password = cfg.password.clone();

    std::thread::spawn(move || {
        let err_buf: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
        if let Some(mut se) = stderr {
            let err_buf2 = err_buf.clone();
            let password = password.clone();
            let pass_enc = pass_enc.clone();
            std::thread::spawn(move || {
                let mut chunk = [0u8; 1024];
                loop {
                    match se.read(&mut chunk) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => {
                            let raw = String::from_utf8_lossy(&chunk[..n]);
                            let clean = raw
                                .replace(password.as_str(), "***")
                                .replace(pass_enc.as_str(), "***");
                            if let Ok(mut b) = err_buf2.lock() {
                                for line in clean.lines() {
                                    let l = line.trim();
                                    if !l.is_empty() {
                                        b.push_str(l);
                                        b.push('\n');
                                    }
                                }
                                if b.len() > 1600 {
                                    let mut start = b.len() - 1600;
                                    while !b.is_char_boundary(start) {
                                        start += 1;
                                    }
                                    let tail = b[start..].to_string();
                                    *b = tail;
                                }
                            }
                        }
                    }
                }
            });
        }

        let mut had_frame = false;
        if let Some(mut out) = stdout {
            let mut buf: Vec<u8> = Vec::with_capacity(1 << 20);
            let mut chunk = [0u8; 65536];
            'outer: loop {
                if stop_thread.load(Ordering::Relaxed) {
                    break;
                }
                let n = match out.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => n,
                };
                buf.extend_from_slice(&chunk[..n]);
                loop {
                    let Some(s) = find_sub(&buf, &[0xFF, 0xD8]) else {
                        if buf.len() > 1 {
                            let keep = buf.len() - 1;
                            buf.drain(..keep);
                        }
                        break;
                    };
                    if s > 0 {
                        buf.drain(..s);
                    }
                    let Some(e) = find_sub(&buf, &[0xFF, 0xD9]) else {
                        break;
                    };
                    let frame = buf[..e + 2].to_vec();
                    buf.drain(..e + 2);
                    if let Ok((width, height, rgb)) = decode_jpeg(&frame) {
                        had_frame = true;
                        if tx
                            .send(Event::FocusFrame {
                                cam: cam_idx,
                                width,
                                height,
                                rgb,
                            })
                            .is_err()
                        {
                            break 'outer;
                        }
                        ctx.request_repaint();
                    }
                }
                if buf.len() > 16 * 1024 * 1024 {
                    buf.clear();
                }
            }
        }

        if let Ok(mut c) = child_thread.lock() {
            let _ = c.kill();
            let _ = c.wait();
        }
        if !stop_thread.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(120));
            let tail = error_tail(&err_buf);
            let msg = if had_frame {
                "Stream RTSP terputus.".to_string()
            } else if tail.is_empty() {
                "Stream RTSP gagal terhubung / tidak ada data.".to_string()
            } else {
                format!("Stream RTSP: {tail}")
            };
            let _ = tx.send(Event::FocusError { cam: cam_idx, msg });
            ctx.request_repaint();
        }
    });

    Some(FocusSession { stop, child })
}

fn decode_jpeg(bytes: &[u8]) -> Result<(usize, usize, Vec<u8>), String> {
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg)
        .map_err(|e| format!("decode JPEG gagal: {e}"))?;
    let rgb = img.to_rgb8();
    let (w, h) = (rgb.width() as usize, rgb.height() as usize);
    Ok((w, h, rgb.into_raw()))
}

fn sleep_interruptible(dur: Duration, stop: &AtomicBool) {
    let mut left = dur;
    while !left.is_zero() {
        if stop.load(Ordering::Relaxed) {
            return;
        }
        let step = left.min(Duration::from_millis(100));
        std::thread::sleep(step);
        left = left.saturating_sub(step);
    }
}

fn connect_worker(
    cfg: Config,
    tx: Sender<Event>,
    stop: Arc<AtomicBool>,
    ctx: egui::Context,
    paused: Arc<AtomicBool>,
) {
    let d = match hik::discover(&cfg.host, cfg.port, &cfg.user, &cfg.password) {
        Ok(d) => d,
        Err(e) => {
            let _ = tx.send(Event::Failed(e));
            ctx.request_repaint();
            return;
        }
    };
    if stop.load(Ordering::Relaxed) {
        return;
    }

    let Discovery {
        device_name,
        channels,
        client,
    } = d;
    let _ = tx.send(Event::Connected {
        device: device_name.unwrap_or_default(),
        channels: channels.clone(),
    });
    ctx.request_repaint();

    let interval = Duration::from_millis(cfg.interval_ms.clamp(200, 10_000));
    for (idx, ch) in channels.into_iter().enumerate() {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        let tx = tx.clone();
        let ctx = ctx.clone();
        let stop = stop.clone();
        let mut client: HikClient = client.clone();
        let id = if cfg.sub_stream {
            ch.main_id + 1
        } else {
            ch.main_id
        };
        let paused = paused.clone();
        std::thread::spawn(move || loop {
            if stop.load(Ordering::Relaxed) {
                break;
            }
            if paused.load(Ordering::Relaxed) {
                sleep_interruptible(Duration::from_millis(150), &stop);
                continue;
            }
            let t0 = Instant::now();
            let event = match hik::fetch_snapshot(&mut client, id) {
                Ok(bytes) => match decode_jpeg(&bytes) {
                    Ok((width, height, rgb)) => Event::Frame {
                        cam: idx,
                        width,
                        height,
                        rgb,
                    },
                    Err(msg) => Event::CamError { cam: idx, msg },
                },
                Err(msg) => Event::CamError { cam: idx, msg },
            };
            if tx.send(event).is_err() {
                break;
            }
            ctx.request_repaint();
            let elapsed = t0.elapsed();
            if elapsed < interval {
                sleep_interruptible(interval - elapsed, &stop);
            }
        });
    }
}

struct CamState {
    name: String,
    /// ID stream untuk RTSP (mis. 102 = kamera 1 sub-stream).
    stream_id: u32,
    tex: Option<egui::TextureHandle>,
    err: Option<String>,
    /// Resolusi snapshot nyata (dari hasil decode JPEG), bila sudah ada.
    res: Option<(u32, u32)>,
}

struct App {
    cfg: Config,
    status: String,
    status_err: bool,
    connecting: bool,
    connected: bool,
    cams: Vec<CamState>,
    rx: Option<Receiver<Event>>,
    tx: Option<Sender<Event>>,
    stop: Option<Arc<AtomicBool>>,
    pause_snaps: Arc<AtomicBool>,
    focus: Option<usize>,
    focus_tex: Option<egui::TextureHandle>,
    focus_err: Option<String>,
    focus_session: Option<FocusSession>,
    auto_connect: bool,
    auto_focus: bool,
    // --- State UI interaktif (bukan bagian jalur streaming) ---
    selected: Option<usize>,
    group: Group,
    search: String,
    layout: usize,
    page: usize,
    sidebar_collapsed: bool,
    modal_open: bool,
    settings_draft: Option<Config>,
    show_pass: bool,
    modal_err: Option<String>,
    focus_search: bool,
    focus_fps: f32,
    focus_last_frame: Option<Instant>,
    focus_size: Option<(u32, u32)>,
    modal_sel_restore: Option<Option<usize>>,
    logo_tex: egui::TextureHandle,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        ui::install_theme(&cc.egui_ctx);
        let mut cfg = Config::load();
        cfg.ui_layout = cfg.ui_layout.min(LAYOUTS.len() - 1);
        let auto_connect = !cfg.password.is_empty();
        let layout = cfg.ui_layout;
        let sidebar_collapsed = cfg.ui_sidebar_collapsed;
        let logo = image::load_from_memory(include_bytes!("../assets/logo/cctv-viewer.ico"))
            .expect("assets/logo/cctv-viewer.ico must be a valid ICO")
            .to_rgba8();
        let logo_image = egui::ColorImage::from_rgba_unmultiplied(
            [logo.width() as usize, logo.height() as usize],
            logo.as_raw(),
        );
        let logo_tex = cc.egui_ctx.load_texture("lenz-logo", logo_image, Default::default());
        Self {
            cfg,
            status: "Belum terhubung.".into(),
            status_err: false,
            connecting: false,
            connected: false,
            cams: Vec::new(),
            rx: None,
            tx: None,
            stop: None,
            pause_snaps: Arc::new(AtomicBool::new(false)),
            focus: None,
            focus_tex: None,
            focus_err: None,
            focus_session: None,
            auto_connect,
            auto_focus: std::env::var_os("CCTV_AUTOFOCUS").is_some(),
            selected: None,
            group: Group::All,
            search: String::new(),
            layout,
            page: 0,
            sidebar_collapsed,
            modal_open: false,
            settings_draft: None,
            show_pass: false,
            modal_err: None,
            focus_search: false,
            focus_fps: 0.0,
            focus_last_frame: None,
            focus_size: None,
            modal_sel_restore: None,
            logo_tex,
        }
    }

    fn open_settings(&mut self) {
        self.settings_draft = Some(self.cfg.clone());
        self.show_pass = false;
        self.modal_err = None;
        self.modal_open = true;
    }

    fn close_settings(&mut self) {
        self.modal_open = false;
        self.modal_err = None;
    }

    fn reset_focus_stats(&mut self) {
        self.focus_fps = 0.0;
        self.focus_last_frame = None;
        self.focus_size = None;
    }

    fn stop_focus(&mut self) {
        if let Some(s) = self.focus_session.take() {
            s.stop.store(true, Ordering::Relaxed);
            if let Ok(mut c) = s.child.lock() {
                let _ = c.kill();
            }
        }
        self.pause_snaps.store(false, Ordering::Relaxed);
    }

    fn start_focus(&mut self, idx: usize, ctx: &egui::Context) {
        self.stop_focus();
        self.focus_tex = None;
        self.focus_err = None;
        self.reset_focus_stats();
        let Some(cam) = self.cams.get(idx) else {
            self.focus = None;
            return;
        };
        let stream_id = cam.stream_id;
        let Some(tx) = self.tx.clone() else {
            return;
        };
        self.focus = Some(idx);
        self.selected = Some(idx);
        self.pause_snaps.store(true, Ordering::Relaxed);
        self.focus_session = start_focus_worker(&self.cfg, idx, stream_id, tx, ctx.clone());
    }

    fn leave_focus(&mut self) {
        self.stop_focus();
        self.focus = None;
        self.focus_tex = None;
        self.focus_err = None;
        self.reset_focus_stats();
    }

    fn stop_stream(&mut self) {
        self.stop_focus();
        if let Some(s) = self.stop.take() {
            s.store(true, Ordering::Relaxed);
        }
        self.rx = None;
        self.tx = None;
        self.connected = false;
        self.connecting = false;
        self.cams.clear();
        self.focus = None;
        self.focus_tex = None;
        self.focus_err = None;
        self.selected = None;
        self.page = 0;
        self.reset_focus_stats();
    }

    fn start(&mut self, ctx: &egui::Context) {
        self.stop_stream();
        if self.cfg.host.trim().is_empty() || self.cfg.user.trim().is_empty() || self.cfg.password.is_empty() {
            self.status = "IP, username, dan password wajib diisi.".into();
            self.status_err = true;
            return;
        }
        self.cfg.save();
        let (tx, rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        self.rx = Some(rx);
        self.tx = Some(tx.clone());
        self.stop = Some(stop.clone());
        self.connecting = true;
        self.status_err = false;
        self.status = format!("Menghubungkan ke {}:{} ...", self.cfg.host.trim(), self.cfg.port);
        let cfg = self.cfg.clone();
        let ctx2 = ctx.clone();
        let paused = self.pause_snaps.clone();
        std::thread::spawn(move || connect_worker(cfg, tx, stop, ctx2, paused));
    }

    fn handle_events(&mut self, ctx: &egui::Context) {
        let mut events = Vec::new();
        if let Some(rx) = &self.rx {
            while let Ok(ev) = rx.try_recv() {
                events.push(ev);
            }
        }
        // Hanya frame fokus terbaru yang dipakai; frame lama dibuang agar antrean tidak menumpuk.
        let mut last_focus: Option<(usize, usize, usize, Vec<u8>)> = None;
        let sub = self.cfg.sub_stream;
        for ev in events {
            match ev {
                Event::Connected { device, channels } => {
                    self.connecting = false;
                    self.connected = true;
                    let n = channels.len();
                    self.cams = channels
                        .into_iter()
                        .map(|c| CamState {
                            name: c.name,
                            stream_id: c.main_id + u32::from(sub),
                            tex: None,
                            err: None,
                            res: None,
                        })
                        .collect();
                    if self.selected.is_some_and(|i| i >= n) {
                        self.selected = None;
                    }
                    self.page = 0;
                    let host = self.cfg.host.trim().to_string();
                    self.status = if device.is_empty() {
                        format!("Terhubung ke {host} — {n} kamera")
                    } else {
                        format!("Terhubung ke {device} ({host}) — {n} kamera")
                    };
                    self.status_err = false;
                }
                Event::Failed(msg) => {
                    self.stop_stream();
                    self.status = msg;
                    self.status_err = true;
                }
                Event::Frame {
                    cam,
                    width,
                    height,
                    rgb,
                } => {
                    if let Some(c) = self.cams.get_mut(cam) {
                        let img = egui::ColorImage::from_rgb([width, height], &rgb);
                        match c.tex.as_mut() {
                            Some(tex) => tex.set(img, egui::TextureOptions::LINEAR),
                            None => {
                                c.tex = Some(ctx.load_texture(
                                    format!("cam{cam}"),
                                    img,
                                    egui::TextureOptions::LINEAR,
                                ))
                            }
                        }
                        c.err = None;
                        c.res = Some((width as u32, height as u32));
                    }
                }
                Event::CamError { cam, msg } => {
                    if let Some(c) = self.cams.get_mut(cam) {
                        c.err = Some(msg);
                    }
                }
                Event::FocusFrame {
                    cam,
                    width,
                    height,
                    rgb,
                } => {
                    last_focus = Some((cam, width, height, rgb));
                }
                Event::FocusError { cam, msg } => {
                    if self.focus == Some(cam) {
                        self.focus_err = Some(msg);
                    }
                }
            }
        }
        if let Some((cam, width, height, rgb)) = last_focus {
            if self.focus == Some(cam) {
                let img = egui::ColorImage::from_rgb([width, height], &rgb);
                match self.focus_tex.as_mut() {
                    Some(tex) => tex.set(img, egui::TextureOptions::LINEAR),
                    None => {
                        self.focus_tex = Some(ctx.load_texture(
                            "focus",
                            img,
                            egui::TextureOptions::LINEAR,
                        ))
                    }
                }
                self.focus_err = None;
                // Ukuran & FPS nyata dari frame RTSP yang benar-benar diterima.
                let now = Instant::now();
                if let Some(prev) = self.focus_last_frame {
                    let dt = now.duration_since(prev).as_secs_f32();
                    if (0.01..=1.0).contains(&dt) {
                        let inst = 1.0 / dt;
                        self.focus_fps = if self.focus_fps <= 0.0 {
                            inst
                        } else {
                            self.focus_fps * 0.82 + inst * 0.18
                        };
                    }
                }
                self.focus_last_frame = Some(now);
                self.focus_size = Some((width as u32, height as u32));
            }
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.stop_focus();
        if let Some(s) = self.stop.take() {
            s.store(true, Ordering::Relaxed);
        }
    }
}

fn main() -> Result<(), eframe::Error> {
    let icon = image::load_from_memory(include_bytes!("../assets/logo/cctv-viewer.ico"))
        .expect("assets/logo/cctv-viewer.ico must be a valid ICO")
        .to_rgba8();
    let icon_data = egui::IconData {
        rgba: icon.as_raw().clone(),
        width: icon.width(),
        height: icon.height(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(icon_data)
            .with_inner_size([1366.0, 800.0])
            .with_min_inner_size([720.0, 480.0])
            .with_title("Lenz"),
        ..Default::default()
    };
    eframe::run_native(
        "Lenz",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
