# Build the drop-in x64 agent against the stock winpty 0.4.3 protocol.
param(
    [Parameter(Mandatory)][string]$Destination,
    [string]$SourceArchive,
    [string]$VisualStudio = $env:VSINSTALLDIR
)
$ErrorActionPreference = 'Stop'
$work = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
New-Item -ItemType Directory $work | Out-Null
try {
    $archive = Join-Path $work 'source.tar.gz'
    if ($SourceArchive) {
        Copy-Item -LiteralPath $SourceArchive -Destination $archive
    } else {
        Invoke-WebRequest -UseBasicParsing -Uri 'https://codeload.github.com/rprichard/winpty/tar.gz/refs/tags/0.4.3' -OutFile $archive
    }
    if ((Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash -ne '093037c39f9c899d79b74d5e15ff74fb59a98c492c5ed621e97e1090c3442865') {
        throw 'Unexpected winpty source archive'
    }
    Push-Location $work
    try {
        tar.exe -xzf source.tar.gz
        if ($LASTEXITCODE) { throw 'Failed to extract winpty' }
    } finally { Pop-Location }
    $root = Join-Path $work 'winpty-0.4.3'
    git -C $root apply --whitespace=error (Join-Path $PSScriptRoot 'winpty-tui.patch')
    if ($LASTEXITCODE) { throw 'Failed to apply TUI patch' }
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    $vs = $VisualStudio
    if (!$vs) {
        $vs = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    }
    if (!$vs) { throw 'MSVC x64 build tools required' }
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'MsysPty.inc') -Destination (Join-Path $root 'src\agent')
    Push-Location (Join-Path $root 'src')
    try {
        @'
const char GenVersion_Version[] = "0.4.3-winc-vt.1";
const char GenVersion_Commit[] = "0.4.3 + winpty-tui.patch";
'@ | Set-Content -Encoding Ascii GenVersion.h
        # A literal argument to Perl -e: no shell, eval, extraction or script search.
        $relay = [IO.File]::ReadAllText((Join-Path $PSScriptRoot 'winc-msys-pty.pl')).Replace("`r`n", "`n")
        if ($relay.Contains('"') -or $relay.Length -gt 24000 -or $relay -match '[^\x00-\x7F]') { throw 'Relay must be short, ASCII and double-quote free' }
        ('static const wchar_t wincRelay[] = LR"WINC(' + $relay + ')WINC";') | Set-Content -Encoding Ascii WincRelay.h
        $sources = Get-ChildItem agent,shared -Filter '*.cc' | Where-Object { $_.Name -notlike '*Test.cc' } | ForEach-Object { $_.FullName.Substring($PWD.Path.Length + 1) }
        $envScript = Join-Path $vs 'Common7\Tools\VsDevCmd.bat'
        $build = "call `"$envScript`" -no_logo -arch=x64 -host_arch=x64 && cl /nologo /MP /O2 /MT /EHsc /std:c++17 /utf-8 /DUNICODE /D_UNICODE /DNOMINMAX /D_WIN32_WINNT=0x0601 /DWINPTY_AGENT_ASSERT /I. /Iinclude $sources /Fewinpty-agent.exe /link advapi32.lib shell32.lib user32.lib"
        cmd.exe /d /c $build
        if ($LASTEXITCODE) { throw 'Failed to compile winpty-agent' }
    } finally { Pop-Location }
    New-Item -ItemType Directory -Force $Destination | Out-Null
    Copy-Item -LiteralPath (Join-Path $root 'LICENSE') -Destination (Join-Path $Destination 'winpty-LICENSE.txt')
    Copy-Item -LiteralPath (Join-Path $root 'src\winpty-agent.exe') -Destination $Destination -Force
} finally {
    Remove-Item -LiteralPath $work -Recurse -Force
}
