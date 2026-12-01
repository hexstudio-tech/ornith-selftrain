#!/usr/bin/env bash
# Copy everything this project needs, except the model weights (re-downloadable), to a second disk (the 500 GB HDD, mounted at /mnt/dati via /etc/fstab):
#   project/       the whole working tree, uncommitted work included (task sources, activation dumps, results, .git)
#   ornith-selftrain.git.bundle   the full git history as one file (restore: git clone ornith-selftrain.git.bundle)
#   ornith-config/ chat templates and server files in ~/ornith
# Usage: scripts/backup_local.sh [BACKUP_ROOT]   (default /mnt/dati/ai-training-backup)
# rsync without --delete: files removed here are kept in the backup. Re-run any time; only changes are copied.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BK="${1:-/mnt/dati/ai-training-backup}"
mountpoint -q "$(dirname "$BK")" || { echo "backup disk not mounted at $(dirname "$BK")"; exit 1; }
DEST="$BK/ornith-selftrain"
mkdir -p "$DEST"
rsync -a --exclude=node_modules/ --exclude=target/ --exclude=.work/ --exclude=build/ --exclude=__pycache__/ \
      "$ROOT/" "$DEST/project/"
git -C "$ROOT" bundle create "$DEST/ornith-selftrain.git.bundle" --all 2>/dev/null
git bundle verify "$DEST/ornith-selftrain.git.bundle" >/dev/null 2>&1 || { echo "git bundle failed verification"; exit 1; }
rsync -a "$HOME/ornith/" "$BK/ornith-config/"
date -Is > "$BK/LAST_BACKUP"
du -sh "$DEST"/* "$BK/ornith-config" && echo "backup ok -> $BK"
