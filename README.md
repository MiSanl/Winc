<p align="center">
  <img src="./crates/winc-app/assets/icon.svg" alt="winc" width="128" />
</p>

<h1 align="center">Winc</h1>

<p align="center">
  A lighter, faster, more comfortable desktop editor.
</p>

<p align="center">
  English | <a href="./README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <a href="https://winc.si"><img alt="Website" src="https://img.shields.io/badge/Website-winc.si-black" /></a>
  <a href="https://discord.gg/6jd567tUkH"><img alt="Discord" src="https://img.shields.io/badge/Discord-Join-5865f2?logo=discord&logoColor=white" /></a>
  <a href="https://winc.si/sponsor"><img alt="Sponsor" src="https://img.shields.io/badge/Sponsor-%E2%9D%A4-ea4aaa" /></a>
  <a href="./LICENSE"><img alt="License" src="https://img.shields.io/badge/License-GPL--3.0--or--later-blue" /></a>
  <a href="https://github.com/DEEIX-AI/cpui"><img alt="Built with CPUI" src="https://img.shields.io/badge/Built%20with-CPUI-6e40c9" /></a>
  <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-b7410e" />
  <img alt="Platforms" src="https://img.shields.io/badge/Platforms-macOS%20%7C%20Linux%20%7C%20Windows-555" />
</p>

<p align="center">
  <a href="https://winc.si/downloads"><img alt="Download Winc" src="./.github/assets/download-en.svg" /></a>
</p>

## Overview

winc is a desktop editor built with Rust and [CPUI](https://github.com/DEEIX-AI/cpui), our own UI toolkit. It starts in about a tenth of a second, stays light with large files open, and responds to every keystroke and scroll at once.

Winc is pronounced /wɪŋk/, like *wink*. 

A blink takes 100–400 ms; Winc goes from a cold start to its first frame in 95 ms, ready in the wink of an eye.

| Measure | Result |
| --- | --- |
| Cold start to first frame | 95 ms |
| Memory with a 100 MB file open | 35 MB |
| Opening a 3.9 GB file with 41 million lines | 154 ms |
| Keystroke to frame | 1.0 ms |
| Frame time while scrolling | 0.6 ms |

Measured on macOS; results vary with hardware and system load.

## Features

| Area | Capabilities |
| --- | --- |
| Editing | Multiple cursors, find and replace, split panes, native input methods, smooth scrolling in gigabyte-sized files, interactive color picker, and a Vim mode that also works in previews, the file tree, and Git logs |
| Syntax | Highlighting for common programming, markup, data, and configuration languages, with lightweight go-to-definition and find usages that need no language server |
| LSP | Language Server Protocol support with completions, hover, diagnostics, inlay hints, go-to-definition, find references, rename, and code actions, using built-in or project-selected servers |
| Formatting | Whole-file formatting through rustfmt, Prettier, Black, Ruff, gofmt, and other external tools |
| Preview | Live-editable Markdown with outline, math, and Mermaid diagrams, plus images, SVG, PDF and LaTeX (macOS and Windows, and PDF on Linux with poppler-utils), Word documents, and spreadsheets, with the source one click away |
| Git | Multi-repository support, worktrees, side-by-side diffs with word-level highlights, all uncommitted changes in one tab, staging area or checkbox commits, hunk staging, push, commit graph with branch tree and working-tree comparison, and blame |
| Project | A file tree, quick open, and project search that follows `.gitignore` and `files.exclude`, in the sidebar or a dialog, with results as a list or a tree |
| Terminal | An integrated terminal with split panes, tab groups, independent light/dark theme, and automatic project Python environments; save run configurations in `.winc/run.json`, or run the current Python or shell script in the terminal |
| Remote | SSH remote: edit, search, format, use Git, and open terminals in folders on Linux, macOS and Windows hosts; on Windows, open folders in WSL distributions |
| Plugins | Extensible plugin system for custom commands, themes, languages, and language servers |
| Interface | Built-in light and dark themes, custom themes from JSON files, and a complete interface in English, Simplified Chinese, and Traditional Chinese |
| Modules | Git, the terminal, SSH remote, LSP, and plugins can each be turned off; the start page sets up appearance, theme, language, and modules on first launch |
| Updates | Signed in-app updates on all three platforms, with the release notes shown after each update |

On touchscreens, tap to press buttons and place the caret, double-tap to select a word, swipe to scroll, drag scrollbars and dividers, and hold for 500 ms to open the context menu. On Windows, the title bar and window edges also respond to touch, with the same snapping as the mouse.

Image, SVG, and PDF previews zoom with Ctrl (⌘ on macOS) and the wheel, a pinch, or Ctrl/⌘ with `+`, `-`, and `0`, keeping the point under the pointer in place. Scroll or drag to pan, and double-click to fit the window again.

To use Pyright for Python in one project, put `{"lsp":{"select":{"python":"pyright-langserver"}}}` in that folder’s `.winc/config.json`. Choose a program name from the language’s configured commands, or from its built-in servers if no commands are configured. To use the server installed in the project’s own environment (`.venv`, `node_modules/.bin`, and similar), use `"environment"` as the value. Winc asks for confirmation before starting the selected server. If the name isn’t recognised, Winc falls back to the default server and shows a warning.

Open **Settings › Plugins › Browse** to get the official Winc plugin list. Winc downloads the listed commit from GitHub, verifies the selected plugin’s files, and installs only that plugin. Updates follow the versions in the list.

For manual installation, choose **Add Plugin** and select a Git URL, a folder or a ZIP archive. A repository keeps its plugins in `plugins/<directory>/plugin.json`. You can select the repository, its `plugins/` folder or an individual plugin folder. GitHub source ZIPs are also supported. When a source contains several plugins, choose which ones to install. Plugins installed from a Git URL check for updates on the repository’s default branch. Folder and ZIP installations are updated by installing a new copy.

## Platforms

| Platform | Requirements | Package |
| --- | --- | --- |
| macOS | macOS 11 or later, Apple silicon or Intel | Disk image, Homebrew |
| Linux | x86_64 or ARM64, glibc 2.28 or later, X11 or Wayland | AppImage, deb, rpm, Arch repository |
| Windows | Windows 10 1809 or later, x86_64 or ARM64 | NSIS, MSI, portable ZIP, winget, Scoop |

Download winc from [winc.si](https://winc.si/downloads); every version is on [GitHub Releases](https://github.com/DEEIX-AI/Winc/releases). winc is developed and tested mainly on macOS.

On macOS, winc is also available through Homebrew, and Homebrew installs update in the app.

```sh
brew install --cask winc
```

On Windows, winc is also available through winget and Scoop. winget installs update in the app; Scoop installs update with `scoop update winc`.

```powershell
winget install DEEIX-AI.Winc
scoop bucket add extras; scoop install extras/winc
```

On Arch Linux and Arch-based distributions such as CachyOS and Omarchy (x86_64), install winc from the official repository; it then updates with `sudo pacman -Syu`.

```bash
sudo pacman -S winc
```

To use the signed winc repository instead, which also serves Arch Linux ARM (aarch64), run this command. It adds the repository ahead of the others so that pacman installs and updates winc from it; running it again reorders an earlier setup.

```bash
curl --proto '=https' --tlsv1.2 -fLO https://winc.si/releases/arch/install-arch.sh && sudo bash install-arch.sh
```

The portable ZIP keeps settings and state in the `data` folder beside `winc.exe`. Without that folder, they are kept in the user profile.

## Command Line

```bash
winc .                  # open the current folder
winc -a .               # add the current folder to the current window
winc file.rs:12:5       # open a file at a line and column
winc file.rs 12 5       # line and column as separate arguments (existing paths take priority)
winc --wait file        # wait until the tab closes, for example as the Git editor
cargo build 2>&1 | winc -   # read standard input
```

Homebrew, the Windows installers, winget, Scoop, and the deb, rpm, and Arch packages put `winc` on `PATH`; the portable ZIP does not. On macOS, choose **Winc → Install winc Command…** in the menu bar or run **Shell Command: Install winc Command** from the command palette; for the AppImage, use the command palette.

On macOS the app is launched by the system and does not inherit the environment of your shell. Run `winc --new-instance` to keep it.

## Building from Source

winc builds with Rust 1.99.1; `rust-toolchain.toml` selects the toolchain automatically.

```bash
cargo run --release                 # build and run
cargo run --release -- <path>       # open a file or folder
```

For versioning, signing configuration and release workflows, see [Releasing winc](release/README.md).

## Development

```bash
cargo xtask test                    # test the crates changed since HEAD on macOS and Linux
cargo xtask test --all              # test the whole workspace on macOS and Linux
cargo clippy --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
cargo xtask bench                   # measure startup, memory, and scrolling against budgets
```

On Windows, use `cargo test --workspace --locked --no-fail-fast` to test the whole workspace. To run just the default ConPTY integration tests, use `cargo test --locked -p winc-pty --test windows`. The `system_conpty_works_without_winpty_files` regression test runs a copy of `winc-pty.exe` alone in an empty directory without a search `PATH`: system ConPTY must still work even if winpty is installed beside the original helper.

To verify the legacy winpty backend on native x64 Windows, run the following in PowerShell from the repository root. The script verifies the runtime hashes and places `winpty.dll` and `winpty-agent.exe` beside `winc-pty.exe`:

```powershell
cargo build --locked -p winc-pty
.\release\windows\winpty.ps1 -Target x86_64-pc-windows-msvc -Destination .\target\debug
cargo test --locked -p winc-pty --test windows -- --ignored --exact forced_winpty_console_io
```

With a custom target directory, `--target` or profile, use the directory of the actual helper under test, not `deps` or a directory on `PATH`. The test sets `WINC_FORCE_WINPTY=1` on the helper process only. It checks that the helper started a winpty agent, then verifies input, the resized console dimensions reported by PowerShell, and a nonzero exit code. The default `cargo test` skips this test; x64 Windows CI runs it separately with the verified runtime. An explicit run fails if the runtime is missing.

The interface is written in Rust. Windows come from winit, and rendering is done on the CPU by [CPUI](https://github.com/DEEIX-AI/cpui)'s renderer, `cpui-render`. On macOS, frames are written directly to an IOSurface.

The workspace is split into crates by responsibility:

| Crate | Responsibility |
| --- | --- |
| `winc-core` | Text, editing, undo, and diffing, independent of the interface |
| `winc-syntax` | Syntax highlighting: built-in `limn` grammars and runtime hybrid-DFA language definitions |
| `winc-search` | Project search, `.gitignore` and `files.exclude` filtering, and background search workers |
| `winc-lsp` | Language Server Protocol client, server lifecycle, and protocol types |
| `winc-editor` | Editor logic: documents, file tree, Git, and formatting |
| `winc-emoji` | Emoji metadata and lookup tables |
| `winc-vim` | Vim mode without the interface: key notation, the command table, parsing, and evaluation |
| `winc-backend` | File system access for local paths and for paths on remote hosts |
| `winc-server` | The server process that runs on a remote host and serves file operations over SSH |
| `winc-watch` | Watches folders on the machine that holds them (WSL distributions, remote hosts) |
| `winc-preview` | Previews for images, SVG, Markdown, PDF, Word documents, and spreadsheets |
| `winc-typeset` | Layout for the Markdown preview |
| `winc-pty` | Terminal emulation and the pseudo-terminal helper process |
| `winc-config` | Configuration and state files |
| `winc-i18n` | Interface strings (Fluent bundles) |
| `winc-version` | The product version, read from the `VERSION` file |
| `winc-app` | The application: windows, events, and views |
| `winc` | The executable's entry point, which only calls into `winc-app` |
| `xtask` | Development automation: tests, benchmarks, and packaging |

## Contributing

Contributions are welcome. Please read [CONTRIBUTING.md](.github/CONTRIBUTING.md) before you open a pull request, and open it against the `dev` branch. All contributors sign the [Contributor License Agreement](.github/CLA.md) and follow the [Code of Conduct](.github/CODE_OF_CONDUCT.md). To report a vulnerability, see [SECURITY.md](.github/SECURITY.md).

## Sponsorship

Winc is free and open source. Thank you to every sponsor: your support goes into developing and maintaining Winc.

- **Individuals:** monthly on Afdian, or once with WeChat Pay
- **Companies:** open to sponsorship and partnerships; please say what you have in mind when you write
- **Infrastructure:** CI runners, servers and other resources

To sponsor as an individual, visit [winc.si/sponsor](https://winc.si/sponsor), or:

<details>
<summary>Afdian and WeChat Pay</summary>
<br>

Afdian: [afdian.com/a/chenyme](https://afdian.com/a/chenyme)

<img src="https://winc.si/sponsor/wechat.jpg" alt="WeChat Pay QR code" width="220">

</details>

For company or infrastructure sponsorship, write to [support@deeix.com](mailto:support@deeix.com) or [chenyme03@gmail.com](mailto:chenyme03@gmail.com).

Windows code signing is provided by [SignPath.io](https://signpath.io), with a certificate by the [SignPath Foundation](https://signpath.org). See our [Code Signing Policy](.github/SECURITY.md#code-signing-policy).

Want to be listed as a sponsor? Email [support@deeix.com](mailto:support@deeix.com) your name, and a message if you like.

## Contact

- Website: [winc.si](https://winc.si)
- Email: [support@deeix.com](mailto:support@deeix.com)
- Telegram: [t.me/deeix_chat](https://t.me/deeix_chat)
- Discord: [discord.gg/6jd567tUkH](https://discord.gg/6jd567tUkH)
- QQ group: 260867503
- X: [@DEEIX_AI](https://x.com/DEEIX_AI)

<img src="./.github/assets/qq-group.jpg" alt="QR code for QQ group 260867503" width="200" />

## Links

- [CPUI](https://github.com/DEEIX-AI/cpui)
- [Rust](https://www.rust-lang.org)
- [DEEIX AI](https://deeix.com)
- [LINUX DO](https://linux.do)

## License

winc is licensed under the [GNU General Public License, version 3](LICENSE) or (at your option) any later version. Versions before 0.2.0 were released under the Apache License, Version 2.0. See [NOTICE](NOTICE).
