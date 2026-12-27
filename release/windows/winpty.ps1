# Fetch the pinned DLL and compile the matching x64 agent. In verification mode
# compare the agent with the original build output, not a hash from the package.
param(
    [Parameter(Mandatory)][string]$Destination,
    [Parameter(Mandatory)][ValidateSet('x86_64-pc-windows-msvc','aarch64-pc-windows-msvc')][string]$Target,
    [switch]$VerifyOnly,
    [string]$RuntimeArchive,
    [string]$SourceArchive,
    [string]$VisualStudio = $env:VSINSTALLDIR,
    [string]$AgentHash
)
$ErrorActionPreference = 'Stop'
$url = 'https://github.com/rprichard/winpty/releases/download/0.4.3/winpty-0.4.3-msvc2015.zip'
$archiveHash = '35a48ece2ff4acdcbc8299d4920de53eb86b1fb41e64d2fe5ae7898931bcee89'
$dllHash = '936f611c2129600d35ab7aad45546a837f4f3a9ca7f673e5d66b48c313b9cd75'
$x64 = $Target -eq 'x86_64-pc-windows-msvc'
Add-Type -AssemblyName System.IO.Compression.FileSystem
if (!$VerifyOnly) {
    if (!$x64) { throw 'winpty 0.4.3 has no native ARM64 release' }
    $package = [IO.Path]::GetTempFileName()
    try {
        if ($RuntimeArchive) { Copy-Item -LiteralPath $RuntimeArchive -Destination $package -Force }
        else { Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $package }
        if ((Get-FileHash -LiteralPath $package -Algorithm SHA256).Hash -ne $archiveHash) { throw "unexpected SHA-256 for $url" }
        New-Item -ItemType Directory -Force $Destination | Out-Null
        $directory = (Resolve-Path -LiteralPath $Destination).Path
        $archive = [IO.Compression.ZipFile]::OpenRead($package)
        try {
            $entry = $archive.GetEntry('x64/bin/winpty.dll')
            if (!$entry) { throw 'missing x64 winpty.dll' }
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, (Join-Path $directory 'winpty.dll'), $true)
        } finally { $archive.Dispose() }
    } finally { Remove-Item -LiteralPath $package -ErrorAction SilentlyContinue }
    & "$PSScriptRoot/winpty/build-winpty-agent.ps1" -Destination $directory -SourceArchive $SourceArchive -VisualStudio $VisualStudio
    $AgentHash = (Get-FileHash -LiteralPath "$directory/winpty-agent.exe" -Algorithm SHA256).Hash
    Set-Content -Encoding Ascii -LiteralPath "$directory/winpty-agent.sha256" -Value $AgentHash
} elseif ($x64 -and !$AgentHash) {
    $AgentHash = (Get-Content -Raw -LiteralPath "$PSScriptRoot/../../target/$Target/release/winpty-agent.sha256").Trim()
}
$files = @{ 'winpty.dll' = $dllHash; 'winpty-agent.exe' = $AgentHash }
$archive = $null
try {
    if (Test-Path -LiteralPath $Destination -PathType Leaf) {
        $archive = [IO.Compression.ZipFile]::OpenRead((Resolve-Path -LiteralPath $Destination).Path)
    }
    foreach ($name in $files.Keys) {
        if ($archive) {
            $entries = @($archive.Entries | Where-Object { $_.FullName -eq $name })
            if (!$x64 -and !$entries.Count) { continue }
            if (!$x64 -or $entries.Count -ne 1) { throw "incorrect count of $name in $Destination" }
            $stream = $entries[0].Open()
            try { $hash = (Get-FileHash -InputStream $stream -Algorithm SHA256).Hash }
            finally { $stream.Dispose() }
        } else {
            $path = Join-Path $Destination $name
            if (!$x64) {
                if (Test-Path -LiteralPath $path) { throw "unexpected $name in ARM64 package" }
                continue
            }
            $hash = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash
        }
        if ($hash -ne $files[$name]) { throw "unexpected SHA-256 for $Destination/$name" }
    }
} finally { if ($archive) { $archive.Dispose() } }
