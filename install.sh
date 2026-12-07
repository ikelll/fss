#!/usr/bin/env bash
set -Eeuo pipefail
repo=${FSS_REPO:-ikelll/fss}; version=${FSS_VERSION:-latest}; bin=fss
case "$(uname -s):$(uname -m)" in Linux:x86_64) asset='fss-linux-glibc-2.31.zip';; *) echo 'no published binary for this platform; build with cargo' >&2; exit 1;; esac
command -v curl >/dev/null || { echo 'curl is required' >&2; exit 1; }; command -v unzip >/dev/null || { echo 'unzip is required' >&2; exit 1; }
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
if [[ $version == latest ]]; then api="https://api.github.com/repos/$repo/releases/latest"; else api="https://api.github.com/repos/$repo/releases/tags/$version"; fi
url=$(curl -fsSL "$api" | FSS_ASSET="$asset" python3 -c 'import json,sys; import os; d=json.load(sys.stdin); n=os.environ["FSS_ASSET"]; print(next(a["browser_download_url"] for a in d["assets"] if a["name"]==n))')
curl --fail --location --proto '=https' --tlsv1.2 "$url" -o "$tmp/release.zip"
unzip -q "$tmp/release.zip" -d "$tmp/out"; test -f "$tmp/out/$bin"
dest=${FSS_INSTALL_DIR:-$HOME/.local/bin}; mkdir -p "$dest"; install -m 0755 "$tmp/out/$bin" "$dest/$bin"; echo "installed $dest/$bin"
