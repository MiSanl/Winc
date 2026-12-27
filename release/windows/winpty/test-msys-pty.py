"""Run from the repo root on Windows with Git for Windows, Paramiko and the Test 5 debug agent.
The disposable SSH fixture is IPv4 loopback only. It has no shell and never runs received commands.
"""
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import threading
import time

import paramiko


class Fixture(paramiko.ServerInterface):
    def __init__(self):
        self.sizes = []
        self.started = threading.Event()

    def check_auth_none(self, username):
        return paramiko.AUTH_SUCCESSFUL if username == 'fixture' else paramiko.AUTH_FAILED

    def check_channel_request(self, kind, chanid):
        return paramiko.OPEN_SUCCEEDED if kind == 'session' else paramiko.OPEN_FAILED_ADMINISTRATIVELY_PROHIBITED

    def check_channel_pty_request(self, channel, term, width, height, pixelwidth, pixelheight, modes):
        print('PTY:', term, width, height, flush=True)
        self.sizes.append((width, height))
        return term == b'xterm-256color'

    def check_channel_window_change_request(self, channel, width, height, pixelwidth, pixelheight):
        print('resize:', width, height, flush=True)
        self.sizes.append((width, height))
        return True

    def check_channel_exec_request(self, channel, command):
        if command != b'fixture "two words" && echo $HOME':
            return False
        self.started.set()
        return True


def run():
    ssh = Path(os.environ['WINC_GIT_SSH']).resolve(strict=True)
    key = paramiko.ECDSAKey.generate()
    with tempfile.TemporaryDirectory() as temp, socket.socket() as listener:
        listener.bind(('127.0.0.1', 0))
        listener.listen(1)
        listener.settimeout(18)
        port = str(listener.getsockname()[1])
        hosts = Path(temp, 'known_hosts')
        hosts.write_text(f'[127.0.0.1]:{port} {key.get_name()} {key.get_base64()}\n', encoding='ascii')
        posix = subprocess.check_output([str(ssh.with_name('cygpath.exe')), '-u', str(hosts)], text=True).strip()
        env = dict(os.environ, WINC_FIXTURE_PORT=port, WINC_FIXTURE_HOSTS=posix)
        test = subprocess.Popen(['cargo','test','--locked','-p','winc-pty','--test','winpty_vt','--','--ignored','--exact','msys_ssh_vt','--nocapture'], env=env)
        try:
            conn, _ = listener.accept()
            with paramiko.Transport(conn) as server:
                server.add_server_key(key)
                fixture = Fixture()
                server.start_server(server=fixture)
                chan = server.accept(6)
                assert chan and fixture.started.wait(6)
                chan.settimeout(6)
                assert fixture.sizes[-1] == (40, 6)
                chan.sendall(b'shell-ready')
                assert chan.recv(16) == b'x'
                chan.sendall(b'\033[?1049h\033[?1003h\033[?1006h\033[?2026h\033[2J\033[H')
                # Repeated incremental drawing across multiple SSH/window/pipe buffers.
                chan.sendall(b'\033[3;1H\033[2Kpartial response' * 12000)
                chan.sendall(b'\033[2J\033[H\033[38;2;23;137;209;48;2;31;52;64mcode\033[0m\033[38;5;166m!\033[0m')
                chan.sendall('\033[5;1H> 中文abc\033[6;1Hstatus\033[5;10H\033[?2026l'.encode())
                expected = b'\033[<64;2;2M\033[<65;2;2M\033[<0;3;2M\033[<32;4;2M\033[<0;4;2m\033[<35;5;2M'
                expected += '\033[200~中文abc\033[201~'.encode()
                data = b''
                while len(data) < len(expected):
                    part = chan.recv(256)
                    assert part
                    data += part
                assert data == expected, data
                for w,h in [(226,36),(226,29),(226,25),(80,12)]:
                    deadline = time.monotonic() + 5
                    while fixture.sizes[-1] != (w,h):
                        assert time.monotonic() < deadline, fixture.sizes
                        time.sleep(.01)
                    chan.sendall(f'\033[?2026h\033[2J\033[{h-1};1H> 输入\033[{h};1Hstatus:{w}x{h}\033[{h-1};7H\033[?2026l'.encode())
                assert chan.recv(8) == b'q'
                chan.sendall(b'\033[?1003l\033[?1006l\033[?1049l\r\ndone')
                chan.send_exit_status(37)
                chan.shutdown_write()
                chan.close()
                assert test.wait(timeout=15) == 0
        finally:
            if test.poll() is None:
                test.wait(timeout=18)


if __name__ == '__main__':
    run()
