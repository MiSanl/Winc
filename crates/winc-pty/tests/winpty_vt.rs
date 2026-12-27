//! 由 release/windows/winpty/test-msys-pty.py 提供仅在回环地址监听的 SSH 测试服务。
#![cfg(windows)]

mod common;
use common::{Client, SIZE};
use winc_pty::protocol::{Color, FromHelper, Modes, Size, ToHelper};

#[test]
#[ignore = "需要 Git for Windows、增强版 agent 和本地 SSH 测试服务"]
fn msys_ssh_vt() {
    let port =
        std::env::var("WINC_FIXTURE_PORT").expect("run release/windows/winpty/test-msys-pty.py");
    let ssh = std::env::var("WINC_GIT_SSH").unwrap();
    let hosts = std::env::var("WINC_FIXTURE_HOSTS").unwrap();
    let helper = std::env::var_os("WINC_FIXTURE_HELPER")
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_winc-pty").into());
    // Only select the legacy backend on the modern test host. No VT opt-in,
    // mouse overrides, diagnostic launcher or adjacent Perl script.
    let mut command = std::process::Command::new(helper);
    command.env_remove("WINC_WINPTY_VT");
    let mut c = Client::start_command(command, &[("WINC_FORCE_WINPTY", "1")]);
    let args = [
        "-t",
        "-o",
        "RemoteCommand=none",
        "-q",
        "-F",
        "/dev/null",
        "-o",
        "BatchMode=yes",
        "-o",
        "IdentityAgent=none",
        "-o",
        "StrictHostKeyChecking=yes",
        "-o",
        &format!("UserKnownHostsFile={hosts}"),
        "-p",
        &port,
        "fixture@127.0.0.1",
        "--",
        "fixture \"two words\" && echo $HOME",
    ];
    c.send(ToHelper::Spawn {
        tab: 1,
        program: Some(ssh.into_bytes()),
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
    let input = |bytes: &[u8]| ToHelper::Input {
        tab: 1,
        bytes: bytes.to_vec(),
        rest: 0,
    };
    c.until_text("shell-ready");
    c.send(input(b"x"));
    c.until(|c, m| {
        let FromHelper::Frame { frame, .. } = m else {
            return false;
        };
        frame.modes.has(Modes::ALT_SCREEN)
            && frame.modes.has(Modes::MOUSE_SGR)
            && frame.modes.has(Modes::MOUSE_MOTION)
            && frame.cursor.visible
            && (frame.cursor.row, frame.cursor.col) == (4, 9)
            && c.text() == "code!\n\n\n\n> 中文abc\nstatus"
    });
    let runs = &c.screen[0].runs;
    assert_eq!(runs[0].style.fg, Color::Rgb(23, 137, 209));
    assert_eq!(runs[0].style.bg, Color::Rgb(31, 52, 64));
    assert_eq!(runs[1].style.fg, Color::Indexed(166));
    c.send(input(
        b"\x1b[<64;2;2M\x1b[<65;2;2M\x1b[<0;3;2M\x1b[<32;4;2M\x1b[<0;4;2m\x1b[<35;5;2M",
    ));
    c.send(input("\x1b[200~中文abc\x1b[201~".as_bytes()));
    for (cols, rows) in [(226, 36), (226, 29), (226, 25), (80, 12)] {
        c.send(ToHelper::Resize {
            tab: 1,
            size: Size {
                cols,
                rows,
                width: cols * 8,
                height: rows * 16,
            },
        });
        c.until(|c, m| {
            let FromHelper::Frame { frame, .. } = m else {
                return false;
            };
            frame.modes.has(Modes::ALT_SCREEN)
                && (frame.cursor.row, frame.cursor.col) == (rows - 2, 6)
                && frame.history.0 == frame.history.1
                && c.text().ends_with(&format!("> 输入\nstatus:{cols}x{rows}"))
        });
    }
    c.send(input(b"q"));
    assert_eq!(c.until_exit_showing(|text| text == "shell-ready\ndone"), 37);
}
