<p align="center">
  <img src="./crates/winc-app/assets/icon.svg" alt="winc" width="128" />
</p>

<h1 align="center">Winc</h1>

<p align="center">
  更轻、更快、更顺手的桌面编辑器。
</p>

<p align="center">
  <a href="./README.md">English</a> | 简体中文
</p>

<p align="center">
  <a href="https://winc.si"><img alt="Website" src="https://img.shields.io/badge/Website-winc.si-black" /></a>
  <a href="https://discord.gg/6jd567tUkH"><img alt="Discord" src="https://img.shields.io/badge/Discord-Join-5865f2?logo=discord&logoColor=white" /></a>
  <a href="https://winc.si/zh-cn/sponsor"><img alt="Sponsor" src="https://img.shields.io/badge/Sponsor-%E2%9D%A4-ea4aaa" /></a>
  <a href="./LICENSE"><img alt="License" src="https://img.shields.io/badge/License-GPL--3.0--or--later-blue" /></a>
  <a href="https://github.com/DEEIX-AI/cpui"><img alt="Built with CPUI" src="https://img.shields.io/badge/Built%20with-CPUI-6e40c9" /></a>
  <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-b7410e" />
  <img alt="Platforms" src="https://img.shields.io/badge/Platforms-macOS%20%7C%20Linux%20%7C%20Windows-555" />
</p>

<p align="center">
  <a href="https://winc.si/zh-cn/downloads"><img alt="下载 Winc" src="./.github/assets/download-zh.svg" /></a>
</p>

## 概述

winc 是以 Rust 和自研界面库 [CPUI](https://github.com/DEEIX-AI/cpui) 构建的桌面编辑器：约 0.1 秒启动，打开大文件也保持轻量，每一次输入和滚动都即时响应。

Winc 读作 /wɪŋk/，同 wink（眨眼）。

一次眨眼约 100–400 毫秒，Winc 从冷启动到首帧显示只需 95 毫秒：眨眼之间，工作区已经就绪。

| 指标 | 结果 |
| --- | --- |
| 冷启动到第一帧 | 95 ms |
| 打开 100 MB 文件时的内存占用 | 35 MB |
| 打开 3.9 GB、4100 万行的文件 | 154 ms |
| 按键到画面更新 | 1.0 ms |
| 滚动时每帧耗时 | 0.6 ms |

在 macOS 上测得，随硬件和系统负载略有不同。

## 功能

| 方面 | 能力 |
| --- | --- |
| 编辑 | 多光标、查找替换、拆分窗格、系统输入法、GB 级文件中流畅滚动、交互式颜色选择器，以及可用于预览、文件树和 Git 日志的 Vim 模式 |
| 语法 | 常见编程语言、标记语言、数据和配置格式的高亮，以及不依赖语言服务器的跳转定义和查找用法 |
| LSP | 语言服务器协议支持：补全、悬停提示、诊断、内联提示、跳转定义、查找引用、重命名和代码操作，支持内置及项目级自定义服务器 |
| 格式化 | 调用 rustfmt、Prettier、Black、Ruff、gofmt 等外部工具格式化整个文件 |
| 预览 | 支持实时编辑、大纲、公式和 Mermaid 图的 Markdown 预览，以及图片、SVG、PDF 和 LaTeX（macOS 和 Windows；Linux 上预览 PDF 需安装 poppler-utils）、Word 文档、表格，随时切回源代码 |
| Git | 多仓库与工作树支持、并排差异（词级高亮）、在一个标签页中查看全部未提交的更改、暂存区或勾选提交、按块暂存、推送、含分支树与工作区对比的提交图、逐行追溯 |
| 项目 | 文件树、快速打开、遵循 `.gitignore` 与 `files.exclude` 的项目搜索，可在侧栏或对话框中使用，结果以列表或树形显示 |
| 终端 | 内置终端，支持拆分窗格、标签页组、独立浅/深色主题，自动加载项目内的 Python 虚拟环境；在 `.winc/run.json` 中保存运行配置，或在终端中直接运行当前的 Python、shell 脚本 |
| 远程 | SSH 远程：在 Linux、macOS 和 Windows 主机的目录中编辑、搜索、格式化、使用 Git 和终端；Windows 上可打开 WSL 发行版中的目录 |
| 插件 | 可扩展插件系统，支持自定义命令、主题、语言和语言服务器 |
| 界面 | 多套内置浅色和深色主题，支持用 JSON 文件自定义主题，完整的英文、简体中文和繁体中文界面 |
| 模块 | Git、终端、SSH 远程、LSP 和插件均可单独关闭；首次启动时在开始页设置外观、主题、语言和模块 |
| 更新 | 三个平台都有签名的应用内更新，更新后可在应用内查看更新日志 |

触摸屏上可点按按钮和定位光标、双击选词、滑动滚动、拖动滚动条和分隔条，长按 500 毫秒打开右键菜单。Windows 上的标题栏和窗口边缘也支持触摸操作，吸附效果与鼠标一致。

图片、SVG 和 PDF 预览可按住 Ctrl（macOS 为 ⌘）滚动、双指捏合，或按 Ctrl/⌘ 加 `+`、`-`、`0` 缩放，鼠标所指的位置保持不动。放大后滚动或拖动查看，双击恢复适应窗口。

要让某个项目的 Python 文件使用 Pyright，可在该目录的 `.winc/config.json` 中写入 `{"lsp":{"select":{"python":"pyright-langserver"}}}`。程序名从该语言已配置的命令中选，未配置命令时可选内置服务器。要使用项目自己环境中安装的服务器（`.venv`、`node_modules/.bin` 等），可将值写为 `"environment"`。首次启动选中的服务器时，Winc 会请你确认。名称无法识别时，Winc 自动改用默认服务器并显示警告。

在「设置 › 插件 › 浏览」中从 Winc 官方获取插件列表。安装时，Winc 从 GitHub 下载列表指定的提交，校验所选插件的文件，仅安装这个插件。通过列表安装的插件按收录版本检查更新。

手动安装时，在「添加插件」中选择 Git 地址、文件夹或 ZIP 压缩包。仓库中的插件位于 `plugins/<目录>/plugin.json`，可以选择仓库根目录、其中的 `plugins/` 目录或单个插件目录，也支持 GitHub 源码 ZIP。来源包含多个插件时，可选择需要安装的插件。从 Git 地址安装的插件按仓库默认分支检查更新，文件夹和 ZIP 安装通过重新安装新副本更新。

## 平台

| 平台 | 要求 | 安装包 |
| --- | --- | --- |
| macOS | macOS 11 及以上，Apple 芯片或 Intel | 磁盘映像、Homebrew |
| Linux | x86_64 或 ARM64，glibc 2.28 及以上，X11 或 Wayland | AppImage、deb、rpm、Arch 软件源 |
| Windows | Windows 10 1809 及以上，x86_64 或 ARM64 | NSIS、MSI、便携 ZIP、winget、Scoop |

可从 [winc.si](https://winc.si/zh-cn/downloads) 下载，所有版本见 [GitHub Releases](https://github.com/DEEIX-AI/Winc/releases)。winc 主要在 macOS 上开发和测试。

macOS 上也可以通过 Homebrew 安装，安装的版本在应用内更新。

```sh
brew install --cask winc
```

Windows 上也可以通过 winget 或 Scoop 安装。winget 安装的版本在应用内更新，Scoop 安装的版本用 `scoop update winc` 更新。

```powershell
winget install DEEIX-AI.Winc
scoop bucket add extras; scoop install extras/winc
```

在 Arch Linux 及 CachyOS、Omarchy 等基于 Arch 的发行版（x86_64）上，可从官方软件源安装 winc，之后随 `sudo pacman -Syu` 更新。

```bash
sudo pacman -S winc
```

也可以改用 winc 的签名软件源，它同时提供 Arch Linux ARM（aarch64）的包。以下命令添加该软件源并排在其他软件源之前，使 pacman 从中安装和更新 winc；已添加过的再运行一次即可调整顺序。

```bash
curl --proto '=https' --tlsv1.2 -fLO https://winc.si/releases/arch/install-arch.sh && sudo bash install-arch.sh
```

便携 ZIP 把设置和状态保存在 `winc.exe` 旁边的 `data` 目录中，没有该目录时保存在用户目录中。

## 命令行

```bash
winc .                  # 打开当前目录
winc -a .               # 将当前目录添加到当前窗口
winc file.rs:12:5       # 打开文件并跳到指定的行和列
winc file.rs 12 5       # 行列号也可分开写，与已有文件或目录同名时优先按路径打开
winc --wait file        # 等标签页关闭后再退出，例如作为 Git 的编辑器
cargo build 2>&1 | winc -   # 读取标准输入
```

Homebrew、Windows 安装包、winget、Scoop，以及 deb、rpm 和 Arch 包会把 `winc` 加入 `PATH`，便携 ZIP 不会。macOS 上在菜单栏选择「Winc → 安装 winc 命令…」，或在命令面板中运行「Shell 命令：安装 winc 命令」；AppImage 请使用命令面板。

macOS 上的应用由系统启动，不继承 shell 的环境变量；需要保留时使用 `winc --new-instance`。

## 从源代码构建

需要 Rust 1.99.1，`rust-toolchain.toml` 会自动选用工具链。

```bash
cargo run --release                 # 构建并运行
cargo run --release -- <路径>        # 打开文件或目录
```

版本同步、签名配置和发布流程见[发布说明](release/README.md)。

## 开发

```bash
cargo xtask test                    # 在 macOS 和 Linux 上只测和 HEAD 相比改动涉及的 crate
cargo xtask test --all              # 在 macOS 和 Linux 上测试整个 workspace
cargo clippy --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
cargo xtask bench                   # 测启动、内存、滚动，对照性能预算
```

在 Windows 上，运行 `cargo test --workspace --locked --no-fail-fast` 测试整个 workspace。只测默认 ConPTY 可运行 `cargo test --locked -p winc-pty --test windows`，无需安装 winpty。其中 `system_conpty_works_without_winpty_files` 只将 `winc-pty.exe` 复制到空目录，清除子进程的搜索路径 `PATH` 后运行：即使原目录安装了 winpty，也能独立验证系统 ConPTY 不依赖它。

要在原生 x64 Windows 上验证旧版 winpty 后端，在仓库根目录运行以下 PowerShell 命令。脚本校验下载的运行时，并将 `winpty.dll` 和 `winpty-agent.exe` 放到 `winc-pty.exe` 旁边：

```powershell
cargo build --locked -p winc-pty
.\release\windows\winpty.ps1 -Target x86_64-pc-windows-msvc -Destination .\target\debug
cargo test --locked -p winc-pty --test windows -- --ignored --exact forced_winpty_console_io
```

如果自定义了 Cargo 目标目录、`--target` 或构建 profile，以测试所用 `winc-pty.exe` 的实际目录为准，不要放在 `deps` 或仅加入 `PATH`。此用例只对辅助子进程设置 `WINC_FORCE_WINPTY=1`，无需设置全局环境变量。它检查该进程确实启动了 winpty agent，并通过 PowerShell 读取输入、回报调整后的控制台尺寸和返回非零退出码。默认 `cargo test` 忽略此用例；x64 Windows CI 使用校验过的运行时另行执行。显式运行时缺少运行时会报错，不算验证通过。

界面由 Rust 编写，窗口用 winit，渲染由 [CPUI](https://github.com/DEEIX-AI/cpui) 的渲染层 `cpui-render` 在 CPU 上完成。

代码按 crate 分层：

| crate | 职责 |
| --- | --- |
| `winc-core` | 文本、编辑、撤销、差异等与界面无关的基础 |
| `winc-syntax` | 语法高亮：内置 `limn` 语法与运行时混合 DFA 语言定义 |
| `winc-search` | 项目搜索、`.gitignore` 与 `files.exclude` 过滤、后台搜索工作线程 |
| `winc-lsp` | 语言服务器协议客户端、服务生命周期与协议类型 |
| `winc-editor` | 文档、文件树、Git、格式化等编辑器逻辑 |
| `winc-emoji` | Emoji 元数据与查找表 |
| `winc-vim` | Vim 模式的无界面部分：按键记法、命令表、命令的解析与求值 |
| `winc-backend` | 文件系统的访问入口，区分本机路径与远端主机上的路径 |
| `winc-server` | 运行在远端主机上的服务进程，经 SSH 为本机执行文件操作 |
| `winc-watch` | 在文件所在的机器上监视目录（WSL 发行版内、远端主机上） |
| `winc-preview` | 图片、SVG、Markdown、PDF、Word 文档、表格预览 |
| `winc-typeset` | Markdown 预览的排版 |
| `winc-pty` | 终端仿真和伪终端的辅助进程 |
| `winc-config` | 配置和状态文件 |
| `winc-i18n` | 界面文案（Fluent 语言包） |
| `winc-version` | 产品版本号，取自 `VERSION` 文件 |
| `winc-app` | 应用本体：窗口、事件、各个界面 |
| `winc` | 可执行文件的入口，只调用 `winc-app` |
| `xtask` | 开发自动化：测试、基准、打包 |

## 参与贡献

欢迎贡献。提交合并请求前请阅读 [CONTRIBUTING.md](.github/CONTRIBUTING.md)，合并请求请提到 `dev` 分支。所有贡献者都要签署[贡献者许可协议](.github/CLA.md)，并遵守[行为准则](.github/CODE_OF_CONDUCT.md)。报告安全漏洞见 [SECURITY.md](.github/SECURITY.md)。

## 赞助

Winc 免费开源，感谢每一位赞助者。您的支持将持续投入 Winc 的开发与维护。

- **个人**：爱发电按月支持，或微信扫码赞赏
- **企业**：接受赞助与合作，来信请注明来意
- **基础设施**：提供 CI 运行器、服务器等资源

个人赞助请前往官方页面 [winc.si/sponsor](https://winc.si/sponsor)，或：

<details>
<summary>爱发电与微信赞赏码</summary>
<br>

爱发电：[afdian.com/a/chenyme](https://afdian.com/a/chenyme)

<img src="https://winc.si/sponsor/wechat.jpg" alt="微信赞赏码" width="220">

</details>

企业与基础设施赞助请联系 [support@deeix.com](mailto:support@deeix.com) 或 [chenyme03@gmail.com](mailto:chenyme03@gmail.com)。

Windows 版本的签名由 [SignPath.io](https://signpath.io) 提供，证书由 [SignPath Foundation](https://signpath.org) 签发，详见[代码签名政策](.github/SECURITY.md#code-signing-policy)。

希望列入赞助者名单？请发邮件至 [support@deeix.com](mailto:support@deeix.com)，注明昵称，可附想说的话。

## 联系我们

- 网站：[winc.si](https://winc.si)
- 邮箱：[support@deeix.com](mailto:support@deeix.com)
- Telegram：[t.me/deeix_chat](https://t.me/deeix_chat)
- Discord：[discord.gg/6jd567tUkH](https://discord.gg/6jd567tUkH)
- QQ 群：260867503
- X：[@DEEIX_AI](https://x.com/DEEIX_AI)

<img src="./.github/assets/qq-group.jpg" alt="QQ 群 260867503 的二维码" width="200" />

## 友情链接

- [CPUI](https://github.com/DEEIX-AI/cpui)
- [Rust](https://www.rust-lang.org)
- [DEEIX AI](https://deeix.com)
- [LINUX DO](https://linux.do)

## 许可证

winc 以 [GNU General Public License v3.0 or later](LICENSE)（GPL-3.0-or-later）授权；0.2.0 之前的版本以 Apache License 2.0 授权。另见 [NOTICE](NOTICE)。
