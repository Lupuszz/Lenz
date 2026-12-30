# LENZ vs iVMS-4200 — Performance Benchmark

A small, real-world benchmark comparing the resource footprint of **LENZ** and **Hikvision iVMS-4200** during CCTV monitoring on one Windows desktop.

The numbers below are actual measurements from the test machine. LENZ and iVMS-4200 use different monitoring architectures, so the comparison is intended as a practical observation rather than a feature-for-feature or lab-controlled benchmark.

## Test System

| Component | Specification |
|---|---|
| Operating system | Windows 11 Home Single Language (10.0.26300) |
| Processor | Intel Core i5-1335U — 10 cores / 12 logical processors |
| Memory | 15.71 GB RAM |
| Graphics | Intel Iris Xe Graphics |
| Display | 1920×1200 physical (1536×960 effective at 125% scaling) |
| Test date | 30 December 2026 |

## Test Conditions

| Item | LENZ | iVMS-4200 |
|---|---|---|
| Application | Portable LENZ release build (`Lenz.exe`) | Installed iVMS-4200 Site client |
| Deployment | Portable folder; extract and run `Lenz.exe` (no installer) | Installed with setup (`C:\Program Files (x86)\iVMS-4200 Site`) |
| Monitoring mode | 4×3 dashboard grid using ISAPI snapshots | Main View full-screen live view, main stream (2688×1520) |
| Relevant settings | `interval_ms=500`, `sub_stream=true` | Default live-view configuration |
| Sampling duration | 31.69 seconds | 31.81 seconds |
| Sampling interval | 1 second | 1 second |
| Processes included | `Lenz.exe` only | Entire iVMS-4200 installation process tree (26 processes) |

> **Note:** iVMS-4200 left 17 background/service processes running after its main window was closed (≈198.6 MB working set, 0.56% average CPU during the LENZ run). Those processes were not included in LENZ's figures, so LENZ's result is slightly conservative relative to the full system load during its test.

## Application Size

| Metric | LENZ | iVMS-4200 |
|---|---:|---:|
| Main executable (reference only) | `Lenz.exe` — 9,231,872 bytes (8.80 MiB) | `iVMS-4200.Framework.C.exe` — 13,924,104 bytes (13.28 MiB) |
| Full runtime / installation footprint | `Lenz.exe` + `bin\ffmpeg.exe` — 114,655,744 bytes (109.34 MiB) | `iVMS-4200 Site` folder — 2,106,894,259 bytes (2,009.29 MiB / 1.96 GiB) |
| Folder contents | 2 runtime files | 5,347 files, including 36 executables |

- LENZ's bundled `bin\ffmpeg.exe` is 105,423,872 bytes (100.54 MiB) and is included for RTSP Focus Mode.
- The **full runtime/installation footprint** is the apples-to-apples size comparison: LENZ needs `Lenz.exe` plus `bin\ffmpeg.exe` (109.34 MiB), while iVMS-4200 needs its entire installed folder (2,009.29 MiB).
- The complete LENZ runtime package is about **94.6% smaller** than the measured iVMS-4200 installation folder (iVMS is about 18.4× larger).
- Comparing only the main executables (`Lenz.exe` 8.80 MiB vs `iVMS-4200.Framework.C.exe` 13.28 MiB) is for reference only and is **not** an apples-to-apples deployment-size comparison, because iVMS-4200 is an installed application that cannot run from its main executable alone.
- LENZ is portable (no setup required): extract the package and run `Lenz.exe` with `bin\ffmpeg.exe` beside it. It still stores settings in `%APPDATA%\cctv-viewer\config.json`, so it is not fully zero-footprint.

## Process Count

| Application | Processes | Breakdown |
|---|---:|---|
| LENZ | **1** | `Lenz.exe` |
| iVMS-4200 | **26** | 11 `iVMS-4200.*` components, 11 `CrashServerDamon`, 1 `DecodeProcess`, 2 `nginx`, 1 `WatchDog` |

LENZ ran **25 fewer processes** than iVMS-4200 (about 96.2% fewer). FFmpeg is only launched in RTSP Focus Mode and was not active during this dashboard test.

`DecodeProcess.exe` is a child process of `iVMS-4200.Video.C` and is part of the iVMS-4200 video decoding pipeline. It is included in all iVMS-4200 process, memory, and CPU totals above.

## Memory Usage

| Metric | LENZ | iVMS-4200 |
|---|---:|---:|
| Working set — average | 177.0 MB | 1,318.0 MB |
| Working set — minimum | 175.5 MB | 1,317.4 MB |
| Working set — maximum | 179.9 MB | 1,318.9 MB |
| Private memory — average / snapshot | 99.3 MB | 2,607.4 MB |

- iVMS-4200 used about **7.4× more working set memory** and about **26× more private memory** than LENZ.
- iVMS-4200's memory is dominated by `DecodeProcess.exe` at roughly 974–981 MB working set.
- Windows Task Manager's **Memory** column shows private working set, not total working set. For example, the Task Manager snapshot shows `Lenz.exe` at 67.7 MB, while the sampled total working set average was 177.0 MB (including shared pages).

## CPU Usage

CPU percentages are calculated against all 12 logical processors: `process CPU time / wall-clock time / 12 × 100`.

| Metric | LENZ | iVMS-4200 |
|---|---:|---:|
| Average CPU | **3.98%** | **46.62%** |
| CPU time during sample | 15.14 CPU-seconds in 31.69 s | 177.98 CPU-seconds in 31.81 s |
| Largest contributor | `Lenz.exe` | `DecodeProcess` — 166.8 CPU-seconds |

- iVMS-4200 used about **11.7× more average CPU** than LENZ under the tested configurations.
- Other visible iVMS contributors were `iVMS-4200.Video.C` (8.17 CPU-seconds) and `iVMS-4200.Framework.C` (5.36 CPU-seconds).
- The residual iVMS background services added about 0.56% CPU during the LENZ run; even if added to LENZ's 3.98%, the combined total would be about 4.54% versus iVMS's 46.62%.

## Screenshots

### LENZ

**Task Manager — Processes**

![LENZ in Windows Task Manager](screenshots/lenz-task-manager.png)

`Lenz.exe` is visible with 5.4% CPU and 67.7 MB in Task Manager's Memory column (private working set snapshot). The benchmark's sampled working-set average was 177.0 MB.

**Application size — `Lenz.exe` Properties**

![LENZ application size in Windows file properties](screenshots/lenz-application-size.png)

Windows Properties reports **8.80 MB (9,231,872 bytes)**. The local user path in the Location field is redacted.

### iVMS-4200

**Task Manager — Processes**

![iVMS-4200 DecodeProcess in Windows Task Manager](screenshots/ivms-task-manager.png)

Task Manager is sorted by memory. `DecodeProcess.exe`, the iVMS-4200 decoder component, is at the top with 966.3 MB and 47.2% CPU. The other iVMS-4200 processes are below the visible area; the full process tree measured **26 processes**, **1,318.0 MB average working set**, and **46.62% average CPU**.

**Application size — `iVMS-4200.Framework.C.exe` Properties**

![iVMS-4200 application size in Windows file properties](screenshots/ivms-application-size.png)

Windows Properties reports **13.2 MB (13,924,104 bytes)** for the main executable.

## Conclusion

In this test, LENZ had a much smaller footprint than the full iVMS-4200 client:

- **Size:** 109.34 MiB runtime package versus 2,009.29 MiB iVMS-4200 installation folder.
- **Processes:** 1 process versus 26 processes.
- **Memory:** 177.0 MB average working set / 99.3 MB private memory versus 1,318.0 MB working set / 2,607.4 MB private memory.
- **CPU:** 3.98% average versus 46.62% average during a ~32-second monitoring sample.

The main architectural difference is that LENZ's dashboard uses periodic ISAPI snapshots with sub-streams, while iVMS-4200 was displaying a main-stream live view. LENZ also does not provide the broader surveillance suite features of iVMS-4200.

## Limitations and Not Tested

| Area | Status |
|---|---|
| RTSP Focus Mode / FFmpeg streaming | Not Tested |
| Startup time | Not Tested |
| GPU usage | Not Tested |
| Long-duration stability beyond ~32 seconds | Not Tested |
| Identical stream, tile count, codec, and protocol for both clients | Not applicable — the two applications use different monitoring architectures |
| Playback, alarms, PTZ, access control, and other iVMS suite features | Not Tested |
| Multi-client or network scaling | Not Tested |

An earlier LENZ trial using `interval_ms=200` with `sub_stream=false` (main-stream snapshots) caused working set to climb to roughly 4.1 GB and private memory to about 9.1 GB, nearly exhausting available RAM, so it was stopped and excluded from the comparison. The benchmark above uses LENZ's documented default-like monitoring settings (`interval_ms=500`, `sub_stream=true`), which remained stable throughout the test.
