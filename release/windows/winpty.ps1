# Fetch the native winpty pair for an x64 helper, or verify an unpacked release without networking.
param(
    [Parameter(Mandatory)][string]$Destination,
    [Parameter(Mandatory)][ValidateSet('x86_64-pc-windows-msvc','aarch64-pc-windows-msvc')][string]$Target,
    [switch]$VerifyOnly
)
$ErrorActionPreference = 'Stop'
$url = 'https://github.com/rprichard/winpty/releases/download/0.4.3/winpty-0.4.3-msvc2015.zip'
$archiveHash = '35a48ece2ff4acdcbc8299d4920de53eb86b1fb41e64d2fe5ae7898931bcee89'
$files = @{
    'winpty.dll'       = '936f611c2129600d35ab7aad45546a837f4f3a9ca7f673e5d66b48c313b9cd75'
    'winpty-agent.exe' = '9add1a61155ec47cf6f347faf776b746eebbde1dc9360d81b8a909da34650642'
}
if ($Target -eq 'aarch64-pc-windows-msvc') {
    if (-not $VerifyOnly) { throw 'winpty 0.4.3 has no native ARM64 release' }
    foreach ($name in $files.Keys) {
        if (Test-Path -LiteralPath (Join-Path $Destination $name)) { throw "unexpected $name in ARM64 package" }
    }
    return
}
if (-not $VerifyOnly) {
    $package = [IO.Path]::GetTempFileName()
    try {
        Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $package
        if ((Get-FileHash -LiteralPath $package -Algorithm SHA256).Hash -ne $archiveHash) { throw "unexpected SHA-256 for $url" }
        New-Item -ItemType Directory -Force $Destination | Out-Null
        $directory = (Resolve-Path -LiteralPath $Destination).Path
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $archive = [IO.Compression.ZipFile]::OpenRead($package)
        try {
            foreach ($name in $files.Keys) {
                $entry = $archive.GetEntry("x64/bin/$name")
                if (-not $entry) { throw "$url has no x64/bin/$name" }
                [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, (Join-Path $directory $name), $true)
            }
        } finally { $archive.Dispose() }
    } finally { Remove-Item -LiteralPath $package -ErrorAction SilentlyContinue }
}
foreach ($name in $files.Keys) {
    $hash = (Get-FileHash -LiteralPath (Join-Path $Destination $name) -Algorithm SHA256).Hash
    if ($hash -ne $files[$name]) { throw "unexpected SHA-256 for $Destination/$name" }
}
