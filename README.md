<div align="center">

<img src="src-tauri/icons/128x128.png" width="96" alt="Grammable app icon" />

# Grammable for Windows & Linux

### Free, open-source AI grammar checker & rewriter

**Fix grammar and spelling, change tone, rewrite and format text in _any_ app —
powered by the AI you already have: Claude Code, Codex CLI, Gemini CLI, Ollama, LM Studio,
or the built-in offline checker.**

**No subscription. No account. No servers. 100% free.**

[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](LICENSE)
[![Build](https://github.com/UdayaLakmal/Grammable-Desktop/actions/workflows/build.yml/badge.svg?branch=dev)](https://github.com/UdayaLakmal/Grammable-Desktop/actions/workflows/build.yml)
[![Latest release](https://img.shields.io/github/v/release/UdayaLakmal/Grammable-Desktop?include_prereleases)](https://github.com/UdayaLakmal/Grammable-Desktop/releases)
[![Ko-fi](https://img.shields.io/badge/Ko--fi-Support%20Grammable-FF5E5B?logo=ko-fi&logoColor=white)](https://ko-fi.com/udayalakmal)

[**Download**](https://github.com/UdayaLakmal/Grammable-Desktop/releases/latest) ·
[Windows](#-windows-10--11) ·
[Linux](#-linux) ·
[How it works](#how-it-works) ·
[AI backends](#supported-ai-backends) ·
[Presets](#custom-presets) ·
[Privacy](#privacy) ·
[Limitations](#known-limitations)

On a Mac? Use [Grammable for macOS](https://github.com/UdayaLakmal/Grammable).

</div>

---

## Why Grammable?

Paying a monthly subscription for a grammar checker when you **already pay for Claude, ChatGPT or Gemini** — or can run a free local model — makes no sense.

Grammable is a small **tray app** that turns the AI tools already on your computer into a **system-wide writing assistant**. If Claude Code, Codex or Gemini CLI is signed in, Grammable simply runs it, on the plan you already pay for. No API keys to paste, nothing new to buy.

## Install

Pick your system below. Every version is on the [**Releases**](https://github.com/UdayaLakmal/Grammable-Desktop/releases/latest) page.

### 🪟 Windows 10 / 11

1. From [**Releases**](https://github.com/UdayaLakmal/Grammable-Desktop/releases/latest), download **`Grammable_x.y.z_x64-setup.exe`** and run it.
   - It installs for your user only; no admin rights needed.
   - For managed, per-machine installs, use the **`.msi`** instead.
2. The installer isn't code-signed yet (see [Code signing](#code-signing-policy)), so Windows SmartScreen may say *"Windows protected your PC"*. Click **More info → Run anyway**.
3. Look for the **G** icon in the system tray (it may be under the **^** arrow), and press **`Ctrl+Alt+G`** on any selected text.

**winget** (coming soon — awaiting review): `winget install UdayaLakmal.Grammable`

### 🐧 Linux

From [**Releases**](https://github.com/UdayaLakmal/Grammable-Desktop/releases/latest), download the package for your distribution:

| Distribution | File | Install |
|---|---|---|
| Ubuntu 22.04+, Debian 12+, Mint, Pop!_OS | `.deb` | `sudo apt install ./Grammable_x.y.z_amd64.deb` |
| Fedora, openSUSE, RHEL | `.rpm` | `sudo dnf install ./Grammable-x.y.z-1.x86_64.rpm` |
| Any other distribution | `.AppImage` | `chmod +x Grammable_*.AppImage`, then run it |

Open **Grammable** from your app menu. The **G** icon appears in the system tray (on GNOME this needs the *AppIndicator* extension, which Ubuntu includes). Then press **`Ctrl+Alt+G`** on any selected text.

**On Wayland (GNOME, KDE)**, Wayland doesn't let apps read the keyboard or type into other windows directly, so Grammable uses the desktop's *portals*. Two prompts appear once:

- **Shortcut:** your desktop asks you to confirm the `Ctrl+Alt+G` shortcut. Change it later in your system settings (GNOME: Settings › Apps › Grammable). If your desktop has no shortcut portal, Settings › General shows how to bind a custom shortcut to `grammable --popup`.
- **Keyboard access:** to copy your selection and paste the result back, Grammable asks for keyboard access. GNOME shows this as a *Remote Desktop* request — Grammable only uses the keyboard, never your screen. Without it, Grammable shows **Copy** instead of **Replace**.

### Set up an AI backend (optional)

Grammable works out of the box with the **built-in checker** (English spelling and grammar). For tone changes and rewrites, install any one of:

```bash
# Reuse a subscription you already have (cloud)
npm install -g @anthropic-ai/claude-code && claude     # sign in once
npm install -g @openai/codex && codex                  # sign in once
npm install -g @google/gemini-cli && gemini            # sign in once

# Or 100% offline and free: https://ollama.com/download
ollama pull llama3.2
```

Then pick it in **Settings › AI Backends**, and press **Test**.

## Features

- ✍️ **Grammar & spelling check** for any selected text — each change is listed so you can **accept or reject it**.
- 🎭 **Tone** — Professional, Friendly, Confident, Concise, Simplify.
- 🔁 **Rewrite & improve** — with an editable before/after view.
- 📋 **Format** — bullet points, email format, or anything you define.
- ⌨️ **Global shortcut `Ctrl+Alt+G`** — change it in Settings.
- 🖱️ **G button on selection** (Windows and X11) — a small **G** appears next to text you select; click it for actions.
- 🧠 **Choose the AI per action** — e.g. offline Ollama for grammar, Claude for tone.
- 🔒 **Privacy badge on every result** — shows whether your text stayed **On-device** or went to the **Cloud**.
- 📴 **Built-in offline checker** ([Harper](https://github.com/Automattic/harper)) — fixes English spelling and grammar with no AI installed.
- 📝 **Custom presets as Markdown files** — the same format as the macOS app, so presets can be shared.
- 🚫 **Per-app exclusions** — terminals and password managers are skipped by default.
- 🔑 **Never reads password fields** (Windows). Your clipboard is restored after every action.
- 🪶 **Lightweight** — Rust + the system web view (Tauri), ~10–13 MB download. No Electron.
- 🧰 **Command-line mode** — `grammable --run fix-grammar "text"`.

## How it works

1. **Select** some text you wrote — in any app.
2. Press **`Ctrl+Alt+G`** (or click the **G** button that appears).
3. Choose an action: **Fix Grammar & Spelling**, **Make Professional**, **Make Concise**… (keys `1`–`9` work too).
4. **Review** the result:
   - *Grammar fixes* → tick the changes you want.
   - *Rewrites* → edit the new text if you like.
5. Press **Replace** (`Enter`) to put it back in place, or **Copy** (`Ctrl+Shift+C`).

## Supported AI backends

Grammable never bundles a model or calls its own server. It drives tools **you already have**:

| Backend | Where your text goes | What you need |
|---|---|---|
| **Built-in checker** ([Harper](https://github.com/Automattic/harper)) | 🔒 Stays on your computer | Nothing — English only, fixes errors (no rewrites) |
| **[Ollama](https://ollama.com)** | 🔒 Stays on your computer | Ollama running + a model |
| **[LM Studio](https://lmstudio.ai)** / Jan / llama.cpp | 🔒 Stays on your computer | A local OpenAI-compatible server |
| **[Claude Code](https://docs.anthropic.com/en/docs/claude-code)** | ☁️ Anthropic, under **your own** account | `claude` CLI installed & signed in |
| **[Codex CLI](https://github.com/openai/codex)** | ☁️ OpenAI, under **your own** account | `codex` CLI installed & signed in |
| **[Gemini CLI](https://github.com/google-gemini/gemini-cli)** | ☁️ Google, under **your own** account | `gemini` CLI installed & signed in |
| **Antigravity**, **Devin** CLIs | ☁️ The provider, under **your own** account | The CLI installed & signed in |

> ⚠️ **About "local".** Grammable itself has no servers. But Claude Code, Codex, Gemini and the other CLIs are **cloud services**: when you choose them, your selected text is sent to that provider using your own signed-in CLI, under your account and their terms. For **fully offline** use, choose the built-in checker, Ollama or LM Studio. Every result shows an **On-device** or **Cloud** badge.

## Custom presets

Every action is a **Markdown file** in `~/.grammable/presets/` (`%USERPROFILE%\.grammable\presets\` on Windows). Create one in **Settings › Presets**, or by hand:

```markdown
---
name: Professional Email
icon: briefcase
mode: rewrite          # rewrite = before/after view · fix = accept/reject each change
backend: ollama        # optional: claude | codex | gemini | ollama | openai-compatible | builtin
model: llama3.2        # optional
order: 15              # optional, position in the menu
---
Rewrite the text as a clear, polite, professional email.
Keep it short. Do not invent facts.
```

A file with the same name as a built-in preset (e.g. `fix-grammar.md`) replaces it — click **Customize** in Settings to start from the built-in one. Community presets are in [`presets/`](presets).

## Command line

The app binary is also a CLI:

```bash
grammable --status                                    # which backends are available
grammable --list                                      # list presets
grammable --run fix-grammar --diff "i has went home"  # → I went home.
echo "hey can u send it" | grammable --run professional --backend ollama
grammable --popup                                     # open the menu for the current selection
```

On Windows the binary is `%LOCALAPPDATA%\Grammable\grammable.exe`.

## Privacy

- **No servers, no telemetry, no analytics, no account.** Grammable never phones home.
- Selected text is sent to an AI **only when you choose an action**, and **only** to the backend you picked.
- **Password fields are never read** (Windows). Terminals and password managers are excluded by default; add more apps in Settings › Privacy.
- Your **clipboard is restored** after copying and pasting, and Grammable's temporary entries are kept out of clipboard history (Windows clipboard history, KDE Klipper and other managers that honour the hint).
- CLIs run in an empty temporary folder with tools, MCP servers and project settings **disabled**, so the AI only sees the text you selected.
- The G button watches only *which* keys and mouse buttons are pressed, to notice a selection — never what you type.
- Nothing you write is logged or stored. The optional debug log (`GRAMMABLE_DEBUG=1`) records app names and character counts, never text.

## Known limitations

- **Wayland:**
  - No G button; use the shortcut.
  - The popup appears where the desktop puts it, not next to the mouse.
  - App exclusions don't apply, because Wayland doesn't say which app is focused.
  - Replace needs the keyboard-access permission (see above); otherwise use Copy.
  - Tested on GNOME. KDE Plasma 6 should work; other desktops depend on their portal support.
- **Windows:** Grammable can't read from or type into apps running as administrator, unless Grammable is also run as administrator.
- **Linux X11:** there's no password-field detection, so password managers are excluded by name instead.
- **Built-in checker:** English only, and it only fixes errors; it doesn't change tone or rewrite.
- Apple Intelligence (macOS only) isn't available.

## Build from source

Requires [Rust](https://rustup.rs) (stable) and Node.js (for the Tauri CLI).

**Linux (Ubuntu/Debian):**

```bash
sudo apt install build-essential pkg-config libssl-dev libwebkit2gtk-4.1-dev \
  libayatana-appindicator3-dev librsvg2-dev libxdo-dev libxtst-dev patchelf
```

**Windows:** install the *Desktop development with C++* workload of Visual Studio Build Tools. WebView2 is already part of Windows 10/11.

Then:

```bash
git clone https://github.com/UdayaLakmal/Grammable-Desktop.git
cd Grammable-Desktop
cargo test --workspace
cargo run -p grammable                        # run the app
npx @tauri-apps/cli@^2 build                  # build installers into target/release/bundle/
```

The first build is slow: the built-in checker pulls in a lot of dependencies.

## Code signing policy

Windows releases are **not code-signed yet**, so SmartScreen warns on first run. We're applying for free code signing for open-source projects from [SignPath Foundation](https://signpath.org). Once approved:

- Release installers will be built by GitHub Actions from this repository's source and signed by SignPath; no one signs files built on a personal computer.
- Committers and reviewers: [Udaya Lakmal](https://github.com/UdayaLakmal). Approver: [Udaya Lakmal](https://github.com/UdayaLakmal).
- Grammable doesn't transfer any information to other networked systems unless you ask it to, by choosing an AI backend — see [Privacy](#privacy).

Every release includes `SHA256SUMS.txt`, so you can check a download with `sha256sum -c SHA256SUMS.txt --ignore-missing` (Linux) or `Get-FileHash` (Windows).

## Contributing

Bug reports, presets and pull requests are welcome. Please open an [issue](https://github.com/UdayaLakmal/Grammable-Desktop/issues) first for larger changes. The easiest way to contribute is to share a useful preset in [`presets/`](presets).

## Support

Grammable is free and always will be. If it's useful to you:

- ⭐ **Star this repo** — it helps others find it
- ☕ [**Buy me a coffee on Ko-fi**](https://ko-fi.com/udayalakmal)
- 🐛 [Report bugs & request features](https://github.com/UdayaLakmal/Grammable-Desktop/issues)

## License

Copyright © 2026 Udaya Lakmal.

Grammable is free software: you can redistribute it and/or modify it under the terms of the [GNU General Public License v3.0](LICENSE) or (at your option) any later version.

Claude, Codex, Gemini, Ollama, LM Studio, Windows and Grammarly are trademarks of their respective owners. Grammable is an independent project and is not affiliated with or endorsed by any of them.
