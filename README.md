# 🔴 LENZ — Lightweight CCTV Monitoring Client

![LENZ CCTV monitoring poster](assets/poster/lenz-poster.jpg)

### Monitor Smarter. Run Lighter.

**A lightweight Windows desktop application for Hikvision NVR monitoring, built with Rust.**

LENZ is a focused CCTV monitoring client for cameras connected to Hikvision-compatible NVR devices.

The main dashboard uses Hikvision ISAPI to retrieve periodic camera snapshots. When a closer look is needed, open one camera in **RTSP Focus Mode**, powered by FFmpeg.

Simple monitoring. On-demand streaming. Lightweight architecture.

---

## 🚀 Why LENZ?

I previously used Hikvision iVMS-4200 for everyday CCTV monitoring. Although it offers a broad set of surveillance features, I wanted a simpler client for the functionality I needed most.

Instead of building another full-scale surveillance management suite, LENZ focuses on:

- Displaying multiple camera snapshots in one dashboard.
- Refreshing snapshots at a configurable interval.
- Opening an individual camera as a live RTSP stream when needed.

LENZ is not a feature-for-feature replacement for iVMS-4200. Resource usage and application size vary by version, settings, and system; see [BENCHMARK.md](benchmark/BENCHMARK.md) for measured results and test limitations.

---

## ⚡ LENZ vs iVMS-4200 — The Lightweight Revolution

Why run a heavyweight surveillance client when all you need is efficient camera monitoring?

Before developing LENZ, I used Hikvision iVMS-4200 for everyday CCTV monitoring. It worked, but its resource footprint was considerably larger than what I needed for my daily workflow.

So I built LENZ with a different philosophy: **Less overhead. Fewer processes. Smarter monitoring.**

### 📊 Side-by-Side Comparison

| Metric | Hikvision iVMS-4200 | LENZ |
|---|---:|---:|
| Application Size (full package) | ~2.0 GB installation (1.96 GiB) | ~109 MiB runtime package |
| Running Processes | 26 processes | 1 process |
| Deployment | Installed application (setup) | Portable (extract and run) |
| Architecture | Full surveillance suite | Lightweight monitoring client |
| Main Dashboard | Video surveillance client | ISAPI snapshots |
| Live Camera View | Continuous streaming | On-demand RTSP |
| Core Technology | Hikvision software stack | Rust |

### 🚀 The Difference at a Glance

<table>
<tr>
<td align="center" width="50%">

**iVMS-4200**

**~2.0 GB**

Installation Size (1.96 GiB)

🔴 **26 Processes**

</td>
<td align="center" width="50%">

**LENZ**

**~109 MiB**

Full Package (8.8 MB exe + FFmpeg)

🟢 **1 Process**

</td>
</tr>
</table>

### 📉 A Dramatically Smaller Footprint

- ~94.6% smaller runtime package compared with the measured iVMS-4200 installation (~109 MiB vs ~2.0 GiB).
- ~96% fewer processes based on the measured process trees (1 vs 26).
- Built with Rust for a focused, lightweight desktop experience.
- No need to maintain multiple RTSP streams just to monitor the camera dashboard.

### 🧠 Why Is LENZ Different?

LENZ uses a different monitoring approach:

- **ISAPI Snapshot Retrieval:** Fetches periodic camera snapshots instead of maintaining multiple continuous video streams.
- **On-Demand RTSP:** Opens a live stream only when a camera is selected in Focus Mode.
- **Rust-Powered:** A native desktop application designed to keep overhead low.

### 💡 The Philosophy

> “You don't always need a massive surveillance suite to monitor your cameras.
>
> Sometimes, you just need the essentials — delivered efficiently.”

**LENZ — Monitor Smarter. Run Lighter.**

> [!NOTE]
> These figures represent observations from my own setup and may vary depending on software versions, configuration, and system environment. The process comparison refers to the main dashboard; RTSP Focus Mode may launch an additional FFmpeg process. See [BENCHMARK.md](benchmark/BENCHMARK.md) for the measured benchmark and its limitations.

---

## 📈 Performance Comparison

A small real-world benchmark compared LENZ with iVMS-4200 during CCTV monitoring on one Windows 11 machine. Full methodology, screenshots, and limitations: **[benchmark/BENCHMARK.md](benchmark/BENCHMARK.md)**.

| Metric | iVMS-4200 | LENZ |
|---|---:|---:|
| Main executable (reference only) | 13.28 MiB | 8.80 MiB |
| Full runtime / installation footprint | 2,009.29 MiB (1.96 GiB) | 109.34 MiB |
| Running processes | 26 | 1 |
| Average working set | 1,318.0 MB | 177.0 MB |
| Average CPU (all 12 logical cores) | 46.62% | 3.98% |

> [!NOTE]
> The full runtime/installation row is the appropriate footprint comparison: iVMS-4200 is an installed application (setup) that requires its entire installed folder, whereas LENZ is portable and requires `Lenz.exe` plus `bin\ffmpeg.exe`. Comparing only the main executables (13.28 MiB vs 8.80 MiB) is for reference only and is not an apples-to-apples measure of deployment size.

> [!NOTE]
> Results are from a single machine and a ~32-second sample. LENZ was tested with a 4×3 ISAPI snapshot grid (`interval_ms=500`, `sub_stream=true`); iVMS-4200 was tested in Main View full-screen live view on the main stream. Because the monitoring modes differ, this is a practical comparison rather than a feature-for-feature benchmark.

---

## ✨ Features

### 📸 Snapshot-Based Multi-Camera Dashboard

- Display multiple camera snapshots in a single grid.
- Retrieve snapshots through Hikvision ISAPI over HTTP.
- Refresh snapshots at a configurable interval.
- Avoid opening a separate RTSP stream for every camera in the grid.

### 🎥 RTSP Focus Mode

- Open an individual camera as a live RTSP stream.
- Uses FFmpeg for stream processing.
- Double-click a camera tile to enter focus mode; press `Esc` or use the return control to go back to the grid.

### 🗂️ Camera Management

- Indoor, Outdoor, and Utility camera groups.
- Search cameras by name.
- Grid layouts: 1×1, 2×2, 3×3, and 4×3.
- Pagination when more cameras are available than fit in the selected layout.

### ⚙️ Quick Settings

- Configure the NVR IP address and HTTP port.
- Enter NVR username and password.
- Optionally save the password locally.
- Select the preferred stream.
- Adjust the snapshot refresh interval.

### 🎨 Desktop Interface

- Dark-themed, resizable native window.
- Connection and camera status indicators.
- Camera labels, live search, and keyboard shortcuts.

---

## ⚡ Snapshot Refresh Configuration

| Setting | Value |
|---|---:|
| Default interval | 500 ms |
| Minimum interval | 200 ms |
| Maximum interval | 10,000 ms |

The interval controls snapshot refreshes in the main dashboard. **It does not control the RTSP video frame rate.** The dashboard uses ISAPI snapshots; RTSP is used separately in Focus Mode.

---

## 📊 Application Size

A release build of `Lenz.exe` is approximately **8.8 MB** (9,231,872 bytes). LENZ is portable: extract the release package and run `Lenz.exe` directly, with no installer. The Windows release package also includes FFmpeg for RTSP Focus Mode, so the complete runtime package is about **109 MiB**. For a fair footprint comparison with iVMS-4200's installed folder (~2.0 GB), use the full LENZ runtime package (~109 MiB), not `Lenz.exe` alone. LENZ stores its settings in `%APPDATA%\cctv-viewer\config.json`, so it is portable but not fully zero-footprint.

---

## 🛠️ Technology Stack

| Technology | Purpose |
|---|---|
| Rust | Core application |
| eframe / egui | Native desktop interface |
| Hikvision ISAPI over HTTP | NVR communication and snapshot retrieval |
| RTSP | Individual camera streaming in Focus Mode |
| FFmpeg | RTSP stream processing |

### Architecture Overview

```text
                  LENZ APPLICATION
                         |
               +---------+---------+
               |                   |
        MAIN DASHBOARD         FOCUS MODE
               |                   |
         ISAPI / HTTP             RTSP
               |                   |
        NVR snapshots            FFmpeg
               |                   |
          Camera grid        Live camera view
```

The dashboard monitors multiple cameras through snapshots without maintaining an RTSP video stream for every camera.

---

## 📥 Installation

### Download a release

1. Open the repository's **Releases** page.
2. Download and extract the Windows release package.
3. Run `Lenz.exe`.
4. Use RTSP Focus Mode when needed; FFmpeg is included in the package.

The release package contains:

```text
Lenz/
├── Lenz.exe
└── bin/
    └── ffmpeg.exe
```

Third-party license files are included in `THIRD-PARTY-LICENSES/`.

### Build from source

Install Rust and Cargo from <https://www.rust-lang.org/tools/install>, then clone the repository:

```bash
git clone https://github.com/lupusgaming0898-wq/Lenz.git
cd Lenz
cargo build --release
cargo run --release
```

The build executable is normally generated under `target/release/`. For local RTSP Focus Mode testing, place a compatible FFmpeg executable at `bin/ffmpeg.exe` or make `ffmpeg` available through the system `PATH`. Published GitHub releases are packaged with FFmpeg automatically.

On Windows, `rc.exe` from the Windows SDK is used to embed the application icon when available.

### FFmpeg dependency

The FFmpeg binary is not stored in this repository. When a GitHub release is published, its Windows package is built with the x64 LGPL FFmpeg 9.1 build from [FFmpeg-Builds](https://github.com/FFmpeg-Builds/FFmpeg-Builds). Its archive checksum is verified during packaging, and the FFmpeg LGPL and build-provider license files and source links are included in the release package under `THIRD-PARTY-LICENSES/`. Review those terms before redistributing the package.

---

## 🔧 How to Use

### 1. Configure the NVR

Open **Quick Settings** and enter the address and credentials of an NVR you own or are authorized to manage.

Example only:

```text
NVR IP:     192.0.2.10
HTTP Port:  80
Username:   admin
Password:   your_password
```

### 2. Configure snapshot options

Choose a stream and set the snapshot refresh interval. The default is 500 ms; the supported range is 200–10,000 ms.

### 3. Save and connect

Click **Simpan & Hubungkan Ulang**. Available cameras should appear after a successful connection.

### 4. Browse cameras

Use camera groups, search, grid layouts, and pagination to navigate the available cameras.

### 5. Open an RTSP stream

Double-click a camera tile to open its live stream in Focus Mode. FFmpeg is included in release packages; for local builds, make it available at `bin/ffmpeg.exe` or on `PATH`. Press `Esc` or use the return-to-grid control to go back.

---

## 🔒 Security & Privacy

LENZ stores configuration locally at:

```text
%APPDATA%\cctv-viewer\config.json
```

- Password saving is optional.
- A password is included in the saved configuration only when **Simpan password** is enabled.
- Saved passwords are stored in local JSON and are **not encrypted by LENZ**.
- Protect your Windows account and configuration file.
- Never commit real NVR credentials, private IP addresses, or confidential camera footage.
- Connect only to devices you own or are authorized to manage.

---

## 🎯 Project Philosophy

**Lightweight by Design** — Keep the application focused on essential monitoring tasks.

**Efficient Monitoring** — Use snapshots for the multi-camera dashboard and RTSP when a live view is needed.

**Simple Experience** — Make camera navigation and connection settings straightforward.

---

## 🛣️ Development Status

LENZ is an ongoing personal development project. Features, compatibility, and performance may change as development continues. Bug reports, suggestions, and feature requests are welcome.

---

## 🤝 Contributing

Contributions and suggestions are welcome. When reporting an issue, include relevant technical details but never include NVR credentials, private network details, or confidential camera footage.

---

## 👨‍💻 Developer

**LENZ** — Built with Rust. Designed for focused monitoring.

---

## 📜 License

This project is licensed under the [MIT License](LICENSE).

---

<p align="center">
  <strong>LENZ</strong><br>
  Monitor Smarter. Run Lighter.<br><br>
  Built with ❤️ and Rust.
</p>
