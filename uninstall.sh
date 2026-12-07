#!/usr/bin/env bash
set -Eeuo pipefail
target=${FSS_INSTALL_DIR:-$HOME/.local/bin}/fss
if [[ -e "$target" ]]; then rm -f -- "$target"; echo "removed $target"; else echo "not installed: $target"; fi
