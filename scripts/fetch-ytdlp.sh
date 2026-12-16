#!/usr/bin/env bash
# Baixa o release oficial do yt-dlp para bin/ (que não é versionado).
# Uso: scripts/fetch-ytdlp.sh
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
bin_dir="${repo_root}/bin"
target="${bin_dir}/yt-dlp"
url="https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp"

mkdir -p "${bin_dir}"
echo "Baixando yt-dlp para ${target}"

if command -v curl >/dev/null 2>&1; then
  curl -fL --retry 3 --proto '=https' -o "${target}" "${url}"
elif command -v wget >/dev/null 2>&1; then
  wget --https-only -O "${target}" "${url}"
else
  echo "erro: curl ou wget é necessário" >&2
  exit 1
fi

chmod +x "${target}"
"${target}" --version
echo "Pronto. Use RUSTSOUND_YTDLP=${target} ou coloque bin/ no PATH."
