//! Windows 的端到端测试：通过真正的 `winc-pty` 运行控制台程序，按帧还原屏幕。

#![allow(unsafe_code)] // 查询是否运行在 Wine 中
#![cfg(windows)]

mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use common::{Client, SIZE, WAIT};
use winc_pty::protocol::{FromHelper, ToHelper};

/// 是否运行在 Wine 中。
///
/// Wine 的伪终端不转发程序的输出，这些测试需要在真实的 Windows 上运行。
fn under_wine() -> bool {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
    // SAFETY: 两个参数都是以 NUL 结尾的字符串常量，在整个调用期间有效；只查询模块句柄和
    // 函数地址，不调用找到的函数。
    unsafe {
        let ntdll = GetModuleHandleA(c"ntdll.dll".as_ptr().cast());
        !ntdll.is_null() && GetProcAddress(ntdll, c"wine_get_version".as_ptr().cast()).is_some()
    }
}

/// 运行在 Wine 中时输出提示并返回 `true`。
fn skip_under_wine() -> bool {
    let wine = under_wine();
    if wine {
        eprintln!("跳过：Wine 的伪终端不转发程序的输出，需要在 Windows 上运行");
    }
    wine
}

/// 在标签 1 里用测试进程的完整环境启动 `program`。
///
/// [`Client::spawn`] 只给最小的环境：`PATH` 查不到系统程序，`ping`、PowerShell 也无法初始化。
fn spawn_with_full_env(c: &mut Client, program: &str, args: &[&str]) {
    c.send(ToHelper::Spawn {
        tab: 1,
        program: Some(program.into()),
        args: args.iter().map(|arg| arg.as_bytes().to_vec()).collect(),
        login: false,
        cwd: b"/".to_vec(),
        env: std::env::vars()
            .map(|(k, v)| (k.into_bytes(), v.into_bytes()))
            .collect(),
        scrollback: 100,
        size: SIZE,
        integration: None,
        banner: Vec::new(),
        replay: Vec::new(),
        record: None,
    });
}

/// 用控制台程序自己读到的尺寸验证 resize；只检查帧尺寸不能发现底层伪终端没改尺寸。
fn check_console_io(c: &mut Client, expect_winpty: bool) {
    let script = "[Console]::WriteLine('ready'); $line = [Console]::ReadLine(); \
        [Console]::WriteLine(('{0}:{1}x{2}' -f $line,[Console]::WindowWidth,[Console]::WindowHeight)); \
        exit ([int][Console]::ReadLine())";
    spawn_with_full_env(c, "powershell.exe", &["-NoProfile", "-Command", script]);
    c.until_text("ready");
    if expect_winpty {
        // 即便 ConPTY 也能完成同样的 I/O，忽略强制开关不能让验证误通过。
        let agent = powershell(&format!(
            "(Get-CimInstance Win32_Process -Filter \"ParentProcessId={} AND Name='winpty-agent.exe'\").Name",
            c.child.id()
        ));
        assert!(
            agent.trim().eq_ignore_ascii_case("winpty-agent.exe"),
            "未找到此辅助进程的 winpty-agent.exe"
        );
    }
    let size = winc_pty::protocol::Size {
        cols: 64,
        rows: 12,
        width: 512,
        height: 192,
    };
    c.send(ToHelper::Resize { tab: 1, size });
    c.send(ToHelper::Input {
        tab: 1,
        bytes: b"probe\r".to_vec(),
        rest: 0,
    });
    c.until_text(&format!("probe:{}x{}", size.cols, size.rows));
    c.send(ToHelper::Input {
        tab: 1,
        bytes: b"37\r".to_vec(),
        rest: 0,
    });
    assert_eq!(c.until_exit(), 37);
}

#[test]
fn system_conpty_works_without_winpty_files() {
    if skip_under_wine() {
        return;
    }
    // 不移动构建目录里的文件：同一轮测试可能正在验证随包发布的 ConPTY 或 winpty。
    let dir = std::env::temp_dir().join(format!("winc-pty-system-{}", std::process::id()));
    std::fs::create_dir(&dir).expect("创建空的辅助进程目录");
    let helper = dir.join("winc-pty.exe");
    std::fs::copy(env!("CARGO_BIN_EXE_winc-pty"), &helper).unwrap();
    let mut command = std::process::Command::new(helper);
    command.current_dir(&dir).env_remove("PATH");
    check_console_io(&mut Client::start_command(command, &[]), false);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
#[ignore = "需要原生 Windows 和 winc-pty.exe 同目录的 winpty 运行时"]
fn forced_winpty_console_io() {
    assert!(!under_wine(), "winpty 验证需要原生 Windows");
    let helper = std::path::Path::new(env!("CARGO_BIN_EXE_winc-pty"));
    for name in ["winpty.dll", "winpty-agent.exe"] {
        let path = helper.with_file_name(name);
        assert!(path.is_file(), "缺少 winpty 运行时：{}", path.display());
    }
    let mut c = Client::start_with(&[("WINC_FORCE_WINPTY", "1")]);
    check_console_io(&mut c, true);
}

/// 系统 `cmd.exe` 的路径。
fn cmd() -> String {
    std::env::var("COMSPEC").unwrap_or_else(|_| r"C:\Windows\System32\cmd.exe".into())
}

/// `winc-pty` 旁边有发布的 `conpty.dll` 和 `OpenConsole.exe` 时，控制台运行在这个程序中。
///
/// 这两个文件不随 `cargo` 构建，由 CI 用 `release/windows/conpty.ps1` 放好后单独运行本测试。
#[test]
fn the_bundled_console_host_runs_when_it_is_present() {
    let dir = Path::new(env!("CARGO_BIN_EXE_winc-pty")).parent().unwrap();
    let host = dir.join("OpenConsole.exe");
    if skip_under_wine() {
        return;
    }
    if !host.is_file() || !dir.join("conpty.dll").is_file() {
        eprintln!("跳过：winc-pty 旁边没有 conpty.dll 和 OpenConsole.exe");
        return;
    }
    let script = format!(
        "if (Get-Process OpenConsole | Where-Object Path -eq '{}') {{ 'found' }} else {{ exit 4 }}",
        host.display()
    );
    let mut c = Client::start();
    spawn_with_full_env(
        &mut c,
        "powershell.exe",
        &["-NoProfile", "-Command", &script],
    );
    assert_eq!(c.until_exit_showing(|t| t.contains("found")), 0);
}

/// 系统的 ConPTY 改完尺寸后按新尺寸重画整个视口：来回改尺寸，回滚缓冲中的输出不被盖掉。
#[test]
fn the_system_console_keeps_the_scrollback_across_resizes() {
    if skip_under_wine() {
        return;
    }
    let mut c = Client::start_with(&[("WINC_SYSTEM_CONPTY", "1")]);
    spawn_with_full_env(&mut c, "powershell.exe", &["-NoLogo", "-NoProfile"]);
    c.until_text("PS ");
    c.send(ToHelper::Input {
        tab: 1,
        bytes: b"1..20 | % { 'item-{0:d2}' -f $_ }\r".to_vec(),
        rest: 0,
    });
    c.until_text("item-20");
    let tall = winc_pty::protocol::Size {
        cols: 30,
        rows: 30,
        width: 240,
        height: 480,
    };
    for size in [tall, SIZE] {
        c.send(ToHelper::Resize { tab: 1, size });
        // 系统的 ConPTY 改尺寸后异步重画，用时不定：等输出停下来，重画完再改下一次。
        c.until(|_, m| matches!(m, FromHelper::Frame { .. }));
        c.until_quiet(Duration::from_millis(500));
    }
    // 历史行的回答之前的帧都已用上；问两次，等重画产生的帧都到齐。
    let mut history = Vec::new();
    for id in 0..2 {
        c.send(ToHelper::History {
            tab: 1,
            id,
            start: 0,
            end: u64::MAX,
        });
        if let FromHelper::History { lines, .. } =
            c.until(|_, m| matches!(m, FromHelper::History { .. }))
        {
            history = lines;
        }
    }
    let text: Vec<&str> = history
        .iter()
        .chain(&c.screen)
        .map(|l| l.trimmed())
        .collect();
    for i in 1..=20 {
        let item = format!("item-{i:02}");
        assert!(text.contains(&item.as_str()), "{item} 不见了：{text:?}");
    }
}

#[test]
fn a_program_runs_in_a_pseudo_console_and_reports_its_exit_code() {
    if skip_under_wine() {
        return;
    }
    let mut c = Client::start();
    c.spawn(1, &cmd(), &["/c", "echo hello from conpty& exit 3"]);
    assert_eq!(c.until_exit_showing(|t| t.contains("hello from conpty")), 3);
}

#[test]
fn a_native_shell_receives_the_project_python_environment() {
    if skip_under_wine() {
        return;
    }
    let root = std::env::temp_dir().join(format!("winc-python-native-{}", std::process::id()));
    let venv = root.join(".venv");
    std::fs::create_dir_all(venv.join("Scripts")).unwrap();
    std::fs::write(venv.join("pyvenv.cfg"), "home = C:\\Python\n").unwrap();
    std::fs::write(venv.join("Scripts/python.exe"), []).unwrap();
    std::fs::write(
        venv.join("Scripts/Activate.ps1"),
        "Write-Output PROJECT_SCRIPT_EXECUTED",
    )
    .unwrap();
    let env = std::env::vars()
        .filter(|(key, _)| {
            !["VIRTUAL_ENV", "CONDA_PREFIX", "PYTHONHOME"]
                .iter()
                .any(|name| key.eq_ignore_ascii_case(name))
        })
        .map(|(key, value)| (key.into_bytes(), value.into_bytes()))
        .collect();
    let mut c = Client::start();
    c.send(ToHelper::Spawn {
        tab: 1,
        program: Some(cmd().into_bytes()),
        args: Vec::new(),
        login: false,
        cwd: root.to_str().unwrap().as_bytes().to_vec(),
        env,
        scrollback: 100,
        size: winc_pty::protocol::Size {
            cols: 240,
            rows: 20,
            width: 1920,
            height: 320,
        },
        integration: Some(root.join("shell").to_str().unwrap().as_bytes().to_vec()),
        banner: Vec::new(),
        replay: Vec::new(),
        record: None,
    });
    // 只取 PATH 中第一个 `python.exe`（cmd 内置的 `%~$PATH:i`）：`where` 逐个搜索 PATH 中的
    // 全部目录，在 PATH 很长的机器上耗时数秒，`exit` 可能晚于等待的时限。
    c.send(ToHelper::Input {
        tab: 1,
        bytes:
            b"echo env=%VIRTUAL_ENV%& (for %i in (python.exe) do @echo python=%~$PATH:i)& exit\r"
                .to_vec(),
        rest: 0,
    });
    let expected = format!("env={}", venv.display());
    // 临时目录在环境变量中可以是 8.3 短名，PATH 中可能是长名：只比较与上级目录的写法无关的
    // 末尾部分。
    let folder = root.file_name().unwrap().to_str().unwrap();
    let python = format!(r"{folder}\.venv\Scripts\python.exe");
    assert_eq!(
        c.until_exit_showing(|text| text.contains(&expected) && text.contains(&python)),
        0
    );
    assert!(!c.text().contains("PROJECT_SCRIPT_EXECUTED"));
    drop(c);
    std::fs::remove_dir_all(root).unwrap();
}

/// 结束辅助进程 `helper` 自己建的伪终端进程，返回结束了几个。
///
/// 按父进程号和 `--headless` 筛选，不影响其他伪终端，也不影响辅助进程自己的控制台。
fn kill_pseudo_console(helper: u32) -> usize {
    let filter = format!("ParentProcessId={helper} AND CommandLine LIKE '%--headless%'");
    let script = format!(
        "$found = @(Get-CimInstance Win32_Process -Filter \"{filter}\"); \
         $found | ForEach-Object {{ Stop-Process -Id $_.ProcessId -Force }}; \
         $found.Count"
    );
    let output = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .output()
        .expect("启动 PowerShell");
    let count = String::from_utf8_lossy(&output.stdout);
    count.trim().parse().expect("PowerShell 输出个数")
}

/// 等到辅助进程退出，返回退出状态。
fn until_helper_exits(c: &mut Client) -> std::process::ExitStatus {
    let deadline = Instant::now() + WAIT + Duration::from_secs(2);
    loop {
        if let Some(status) = c.child.try_wait().unwrap() {
            return status;
        }
        assert!(Instant::now() < deadline, "辅助进程没有退出");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// 伪终端的进程不在了而 shell 还在运行：报告断开，不当作退出；关闭标签时结束 shell。
#[test]
fn losing_the_pseudo_console_is_reported_while_the_shell_runs() {
    if skip_under_wine() {
        return;
    }
    let mut c = Client::start();
    // `ping` 不读写控制台，伪终端不在了也继续运行；它要用到完整的环境才能初始化网络。
    let args = ["/c", "echo ready& ping -n 60 127.0.0.1 >NUL"];
    spawn_with_full_env(&mut c, &cmd(), &args);
    c.until_text("ready");

    assert_eq!(kill_pseudo_console(c.child.id()), 1);
    let ended = c.until(|_, m| {
        matches!(
            m,
            FromHelper::Disconnected { .. } | FromHelper::Exited { .. }
        )
    });
    assert_eq!(ended, FromHelper::Disconnected { tab: 1 });

    // 伪终端的进程已经不在，关闭它不能阻塞：shell 被结束，辅助进程随后退出。
    c.send(ToHelper::Close { tab: 1 });
    assert!(until_helper_exits(&mut c).success());
}

/// 关闭标签：伪终端随之关闭，其中的程序以及它启动的程序一同结束，辅助进程随后退出。
#[test]
fn closing_a_tab_ends_everything_in_it() {
    if skip_under_wine() {
        return;
    }
    let mut c = Client::start();
    // `cmd` 中再启动一个等待输入的 `cmd`：关闭标签时两层都要结束。
    c.spawn(1, &cmd(), &["/q", "/k", "cmd /q /k"]);
    c.send(ToHelper::Input {
        tab: 1,
        bytes: b"echo ready\r".to_vec(),
        rest: 0,
    });
    c.until_text("ready");
    c.send(ToHelper::Close { tab: 1 });
    assert!(until_helper_exits(&mut c).success());
}

/// 区分各测试启动的 `ping` 的次数（`-n`）的偏移：同时运行的测试进程各用一段。
fn salt() -> u32 {
    std::process::id() % 1000
}

/// 运行 PowerShell 脚本 `script`，返回标准输出。
fn powershell(script: &str) -> String {
    let output = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output()
        .expect("启动 PowerShell");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// 命令行带 `-n count` 的 `ping` 的进程号，从小到大排列。
fn pings(count: u32) -> Vec<u32> {
    let filter = format!("Name = 'PING.EXE' AND CommandLine LIKE '%-n {count} %'");
    let script = format!(
        "Get-CimInstance Win32_Process -Filter \"{filter}\" | ForEach-Object {{ $_.ProcessId }}"
    );
    let mut ids: Vec<u32> = (powershell(&script).lines())
        .filter_map(|line| line.trim().parse().ok())
        .collect();
    ids.sort_unstable();
    ids
}

/// 等到 `done` 对 [`pings`] 的结果成立，返回最后一次的结果；过了 [`WAIT`] 仍不成立时也返回。
fn wait_for_pings(count: u32, done: impl Fn(&[u32]) -> bool) -> Vec<u32> {
    let deadline = Instant::now() + WAIT;
    loop {
        let ids = pings(count);
        if done(&ids) || Instant::now() >= deadline {
            return ids;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// 结束进程 `ids`，已经退出的忽略。
fn stop_processes(ids: &[u32]) {
    if !ids.is_empty() {
        let list = ids.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
        powershell(&format!(
            "Stop-Process -Id {list} -Force -ErrorAction SilentlyContinue"
        ));
    }
}

/// 关闭标签：`start` 新开窗口的程序已经脱离控制台，继续运行；`start /b` 启动、仍连着控制台的
/// 程序一同结束。
#[test]
fn closing_a_tab_keeps_programs_that_left_the_console() {
    if skip_under_wine() {
        return;
    }
    let (detached, attached) = (2000 + salt(), 3000 + salt());
    let mut c = Client::start();
    // `ping` 要用到完整的环境才能初始化网络。
    spawn_with_full_env(&mut c, &cmd(), &["/q", "/k"]);
    let line = format!(
        "start \"\" /min ping -n {detached} 127.0.0.1& start /b ping -n {attached} 127.0.0.1 >NUL\r"
    );
    c.send(ToHelper::Input {
        tab: 1,
        bytes: line.into_bytes(),
        rest: 0,
    });
    let started = wait_for_pings(detached, |ids| !ids.is_empty());
    let attached_started = wait_for_pings(attached, |ids| !ids.is_empty());

    c.send(ToHelper::Close { tab: 1 });
    let exited = until_helper_exits(&mut c);
    let (left, still) = (pings(detached), pings(attached));
    stop_processes(&[left.as_slice(), still.as_slice()].concat());
    assert!(exited.success());
    assert!(!started.is_empty() && !attached_started.is_empty());
    assert_eq!(left, started);
    assert!(still.is_empty());
}
