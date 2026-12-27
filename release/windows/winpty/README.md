# Winc x64 winpty 兼容层维护说明

## 用户行为

- 有可用 ConPTY 时优先使用 ConPTY。不设置 `WINC_FORCE_WINPTY`，不改变全局环境。
- 仅在 winpty 中，启动程序为绝对路径 `…\usr\bin\ssh.exe`，首参数是 `-t`，且同目录存在 `perl.exe` 和 `msys-2.0.dll` 时才启用 MSYS PTY。未匹配时沿用 0.4.3 控制台采样；在已经运行的 PowerShell、CMD、Git Bash 内手工输入 ssh 不属于直接启动。
- `winpty-agent.exe` 内嵌 `winc-msys-pty.pl`。不需要 Test 5 启动脚本、独立 Perl 安装、额外的 `.pl` 文件或远端改动。Winc 仍调用官方 winpty DLL。只替换匹配版本的 agent 时，先完全退出 Winc、备份原文件，保留原版 winpty.dll。
- `WINC_WINPTY_VT=0` 可在启动前禁用适配。若 Perl/PTY 启动后失败，不自动重试可能已执行的 SSH 命令。子进程在 Perl 污点检查下用 Git 的 `/usr/bin:/mingw64/bin:/bin`，自定义本地 ProxyCommand 等程序请用绝对路径。命令和输入经独立帧传递，不拼入 Perl 源码。

## 合并官方变更

合并目标是个人仓库 `personal/main`，上游是 `origin/main`。保留完整上游提交历史，不要把上游快照压成一个提交。先在临时分支验证，不在发布分支上直接解决冲突：

```sh
git fetch --no-tags origin main
git fetch --no-tags personal main
git merge-tree --write-tree personal/main origin/main
git switch -c integrate/winpty-next personal/main
git merge --no-commit --no-ff origin/main
```

1. 检查 winpty 动态加载、进程作业与 resize，`terminal/helper/launch.rs` 是否仍直接传递 Git SSH 的 `-t`，以及 Windows 远端命令引用。不要把本地服务协议版本硬编码到 agent。
2. 适配本身在此目录，补丁只修改上游 **winpty 0.4.3** 的 `Agent.cc` 和 `Agent.h`，不是 Winc 主程序源码。升级 Winc 不需要重新手工套 winpty 补丁。只有换 winpty 版本时才检查两个归档的固定 SHA-256、DLL ABI 和设备号/尺寸协议。
3. Winc 打包时保留上游 WSL 和远端组件清单。x64 专属文件仅 `winpty.dll`、`winpty-agent.exe`。检查 `package.ps1`、两个安装器、`verify.ps1`、CI 与 Windows 发布工作流；ARM64 不带这两项。不要把上一次构建的 helper 混入不同 IPC 版本。
4. Windows x64，使用 Git、tar、Visual Studio C++ 工具和 Windows SDK。`winpty.ps1` 也接受 `-RuntimeArchive`、`-SourceArchive` 和 `-VisualStudio`。双引号、非 ASCII 和过长的内嵌脚本会在构建阶段被拒绝。安装测试用的 Python Paramiko 仅用于回环测试，用户不需要 Python。

```powershell
./release/windows/winpty.ps1 -Target x86_64-pc-windows-msvc -Destination target/debug
cargo test --locked -p winc-pty
cargo test --locked -p winc-pty --test windows -- --include-ignored
$env:WINC_GIT_SSH = 'C:\Program Files\Git\usr\bin\ssh.exe'
python release/windows/winpty/test-msys-pty.py
```

5. 回环服务仅监听 127.0.0.1、固定临时主机密钥，不执行远程命令。覆盖原始 VT、RGB/256 色、同步更新、鼠标、粘贴、中文、连续尺寸变化、主屏恢复和进程退出。`WINC_FIXTURE_HELPER` 可指定同一版本便携目录中的 `winc-pty.exe` 再跑一次。
6. 按上游新版本构建完整 Winc，确认服务器清单、更新源及签名策略。校验安装包、MSI、便携包中 agent 与构建输出一致，在干净虚拟机测试安装、覆盖升级、卸载。通过后再提交合并，发布独立的 `v<上游版本>-winpty.N`，不占用官方标签。
