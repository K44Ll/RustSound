# Baixa o release oficial do yt-dlp para bin\ (que não é versionado).
# Uso: powershell -ExecutionPolicy Bypass -File scripts\fetch-ytdlp.ps1
$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
$binDir = Join-Path $repoRoot "bin"
$target = Join-Path $binDir "yt-dlp.exe"
$url = "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe"

New-Item -ItemType Directory -Force -Path $binDir | Out-Null
Write-Host "Baixando yt-dlp para $target"
Invoke-WebRequest -Uri $url -OutFile $target -UseBasicParsing

& $target --version
Write-Host "Pronto. Defina RUSTSOUND_YTDLP=$target ou coloque bin\ no PATH."
