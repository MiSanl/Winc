// Included in Agent.cc. Preserve the winpty ABI, SSH argument vector,
// process job and frontend VT stream. Only direct interactive Git SSH spawns
// are eligible. No shell, remote helper, network listener or PATH lookup.
#include <shellapi.h>
#include "WincRelay.h"

static bool msysPtyCommand(const std::wstring &cmdline, std::wstring &perl,
                           std::wstring &command, std::string &arguments)
{
    wchar_t flag[2];
    if (GetEnvironmentVariableW(L"WINC_WINPTY_VT", flag, 2) == 1 && flag[0] == L'0')
        return false;
    int count = 0;
    auto argv = CommandLineToArgvW(cmdline.c_str(), &count);
    if (!argv) return false;
    std::wstring ssh = count ? argv[0] : L"";
    for (auto &c : ssh) if (c == L'/') c = L'\\';
    constexpr wchar_t suffix[] = L"\\usr\\bin\\ssh.exe";
    const size_t len = wcslen(suffix);
    if (count < 3 || wcscmp(argv[1], L"-t") || ssh.size() <= len ||
            ssh[1] != L':' || ssh[2] != L'\\' ||
            _wcsicmp(ssh.c_str() + ssh.size() - len, suffix)) {
        LocalFree(argv);
        return false;
    }
    // Forward each argument separately, including embedded quotes and empty
    // values. Don't ask the MSYS shell or Perl to reinterpret a command line.
    for (int i = 1; i < count; ++i) {
        arguments += utf8FromWide(argv[i]);
        arguments.push_back('\0');
    }
    LocalFree(argv);
    const auto bin = ssh.substr(0, ssh.find_last_of(L'\\') + 1);
    perl = bin + L"perl.exe";
    for (const auto &f : {perl, ssh, bin + L"msys-2.0.dll"}) {
        const DWORD attrs = GetFileAttributesW(f.c_str());
        if (attrs == INVALID_FILE_ATTRIBUTES || (attrs & FILE_ATTRIBUTE_DIRECTORY)) return false;
    }
    // Only the static embedded source is passed to Perl. Never concatenate
    // terminal input or SSH arguments here, and never load a sidecar script.
    command = L"\"" + perl + L"\" -T -f -e \"" + wincRelay + L"\"";
    return true;
}

// Give the relay synchronous child handles; the existing winpty event loop
// owns the asynchronous ends. Only the child ends are inheritable.
static HANDLE msysEndpoint(NamedPipe &server, DWORD access)
{
    SECURITY_ATTRIBUTES security = {sizeof(SECURITY_ATTRIBUTES), nullptr, TRUE};
    return CreateFileW(server.name().c_str(), access, 0, &security, OPEN_EXISTING,
                       SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION, nullptr);
}

void Agent::pumpMsysOutput()
{
    // Limit the queue if the frontend stalls. The pipe will apply backpressure
    // to the relay until the next output completion.
    if (m_conoutPipe->bytesToSend() < 1024 * 1024) {
        const auto data = m_msysOut->readAllToString();
        if (!data.empty()) m_conoutPipe->write(data.data(), data.size());
    }
    if (m_autoShutdown && m_msysOut->isClosed() && !m_msysOut->bytesAvailable() &&
            m_childProcess && WaitForSingleObject(m_childProcess, 0) == WAIT_OBJECT_0) {
        CloseHandle(m_childProcess);
        m_childProcess = nullptr;
        m_closingOutputPipes = true;
    }
    autoClosePipesForShutdown();
}
