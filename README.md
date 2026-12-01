# Taskbar Glass

<p align="center">
  <img src="docs/logo.png" alt="Taskbar Glass logo" width="140">
</p>

<div align="center">

**A floating, liquid-glass smart dock for Windows 10/11 — a taskbar replacement that bends your wallpaper live.**

[![Version](https://img.shields.io/badge/version-1.0.2-8b5cf6?style=flat-square)](#)
[![Platform](https://img.shields.io/badge/platform-Windows_10%2F11-1e6fe0?style=flat-square)](#)
[![License](https://img.shields.io/badge/license-MIT-22c55e?style=flat-square)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.8+-e57373?style=flat-square)](#)
[![GitHub release](https://img.shields.io/github/v/release/Maxodus126/Taskbar-Glass?style=flat-square)](https://github.com/Maxodus126/Taskbar-Glass/releases/latest)

</div>

Taskbar Glass replaces the Windows taskbar with a slim, always-available dock that surfaces your apps, search, music, calendar, AI usage, system stats and clock in one place. Its flagship **Liquid Glass** backdrop actually *refracts* the live desktop behind it — not a static blur — so wallpaper detail bends around the dock's curved edges while the flat center stays clear.

![Taskbar Glass dock](docs/taskbarglass-dock.png)

## Highlights

- ✨ **Liquid Glass** — live refraction, not just blur
- 📦 **Widgets** — AI usage, revenue, calendar, social, system, music & more
- ⚡ **Automations** — pause music before a meeting, get warned before an AI limit resets
- 🔒 **Privacy-first** — no telemetry, no account, data stays on your machine

---

## Table of contents

- [Screenshots](#screenshots)
- [Features](#features)
- [Installation](#installation)
- [System requirements](#system-requirements)
- [Uninstalling](#uninstalling)
- [Verifying a download](#verifying-a-download)
- [Usage](#usage)
- [Building from source](#building-from-source)
- [Technology stack](#technology-stack)
- [Security & privacy](#security--privacy)
- [Antivirus transparency](#antivirus-transparency)
- [Code signing policy](#code-signing-policy)
- [License](#license)

---

## Screenshots

![Taskbar Glass widgets](docs/taskbarglass-widgets.png)

## Features

- **Search** — integrated search over apps, files, settings and the web.
- **Media** — control music from Spotify, YouTube, and any SMTC-capable player; see track art and progress.
- **Calendar** — aggregate Google / Outlook / iCloud iCal feeds (read-only, refreshed every 15 min) with upcoming events.
- **AI usage** — live Claude, ChatGPT, Gemini, Grok and DeepSeek usage with projected depletion.
- **Revenue** — Stripe, Polar and Dodo payouts, with milestone celebrations.
- **System** — CPU, RAM, battery, storage, temperature, screen time and volume.
- **Social & mail** — X, YouTube, Instagram, TikTok, Gmail — surfaced at a glance.
- **Utilities** — clipboard history, USB eject, prayer times, weather, pomodoro, stopwatch and more.
- **Automations** — run locally, toggleable: pause music before meetings, warn before AI-limit renewal, remind before subscription renewals, celebrate revenue milestones.
- **Liquid Glass styles** — six themes (light/dark glass, matte, midnight, frost white, OLED black), six sizes, top/bottom/left/right edge, square or round corners.
- **Privacy** — no account, no telemetry. Data stays in `%APPDATA%\taskbarglass`.

---

## Installation

Download `Taskbar.Glass_1.0.2_x64-setup.exe` (NSIS) or `Taskbar.Glass_1.0.2_x64_en-US.msi` from the latest [release](https://github.com/Maxodus126/Taskbar-Glass/releases/latest). Both installers walk you through the **End User License Agreement** before installing — read it and click **I Agree** to continue.

The app is unsigned. If SmartScreen warns, click **More info** → **Run anyway**.

> **Tip:** if you already have a previous version installed, the installer upgrades in place and keeps your settings.

### System requirements

Supported (x64):

- **Windows 11 and Windows 10** — all features. Live Liquid Glass requires Windows 10 build 2004+; older builds fall back to a frosted surface.
- **Windows 8.1** — experimental. Requires the WebView2 runtime and the Universal C Runtime update (KB2999226).

### Uninstalling

Uninstall from **Settings → Apps → Installed apps → Taskbar Glass → Uninstall**, or run the uninstaller from the Start Menu folder. Uninstalling removes the app and its Start Menu entries; your local data in `%APPDATA%\taskbarglass` is left intact in case you reinstall.

### Verifying a download

Each release notes list the SHA-256 hash of the installers:

```powershell
Get-FileHash .\Taskbar.Glass_1.0.2_x64-setup.exe -Algorithm SHA256
```

Update installers are additionally signed; the signature file `.sig` is published next to each installer.

---

## Usage

- **Emergency restore** — `Ctrl + Alt + Shift + R` restores the Windows taskbar at any time (also: right-click the dock → "Restore and quit").
- **Auto-hide** — in Settings › Dock, the dock hides when the cursor moves away and returns to the bottom edge of any screen.
- **Auto-update** — checks GitHub Releases for new versions (no other data is sent).

---

## Building from source

Prerequisites: Windows 10/11 x64, Node 20+, stable Rust (MSVC), WebView2.

```bash
npm ci
npm run build                 # TypeScript check + bundle
cd src-tauri && cargo test --lib   # backend tests (use --release on a machine where the
                                   # WebView2Loader.dll isn't next to the debug test binary)
cd .. && npm run tauri build  # NSIS + MSI installers in <target>/release/bundle/
npm run tauri dev             # run in development
```

Release profile: `opt-level = "z"`, thin LTO, stripped symbols, no exotic linker options. The binary embeds a Windows manifest with `asInvoker` (never requests administrator rights).

## Technology stack

**Tauri v2** (Rust, `windows` crate) · **React 19** · **TypeScript** · **Tailwind CSS v4** · **WebGL2**.

---

## Security & privacy

Taskbar Glass never reads or writes another process's memory, injects code, or creates remote threads. Network: GitHub Releases (updates) plus only the services you configure (Open-Meteo weather by default). **No telemetry.**

### Antivirus transparency

An unsigned NSIS installer is occasionally flagged by one or two antivirus heuristics (false positive). Here are the sensitive system APIs Taskbar Glass uses, and why:

| API | Why | When |
|---|---|---|
| DXGI desktop duplication + `WDA_EXCLUDEFROMCAPTURE` | Liquid Glass shows what is behind the dock. Images stay in memory — never saved or sent. | Liquid Glass theme or Settings open, Windows 10 2004+ |
| `SetWinEventHook` (out-of-process) | Track the foreground window so the dock hides in front of a fullscreen app. | Always |
| `SetWindowsHookEx(WH_MOUSE_LL)`, read-only | Detect a minimize-button click for the window animation. | Only when window animations are on |
| `SendInput` | Ctrl+V to paste a clipboard item, media keys, Win key. | On a user click |
| `AddClipboardFormatListener` | Clipboard history. Copied text from password managers is ignored. | Only with the Clipboard widget |
| Registry `NotifyIconSettings` / `TrayNotify\IconStreams` | List hidden notification-area icons. | When the ^ chevron is opened |
| SetupAPI / `DeviceIoControl` / `CM_Request_Device_EjectW` | List USB drives, safely eject. Nothing is forced: an in-use drive is refused. | Only with the USB Eject widget |

### Code signing policy

Installers are built by GitHub Actions from this public repository (`.github/workflows/release.yml`). Auto-updates are signed with a dedicated key; only the repository maintainer approves published versions. Taskbar Glass collects no personal data.

---

## License

[MIT](LICENSE)

The installers (NSIS and MSI) present the [End User License Agreement](src-tauri/EULA.txt) before installation.
