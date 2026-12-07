#!/usr/bin/env bash
# Vérifie et construit FileDater sous Linux.
# Le dossier cible reste hors du dépôt pour ne pas ralentir /mnt/c sous WSL.
# On évite /tmp, souvent un tmpfs limité à la moitié de la RAM.
set -euo pipefail

cd "$(dirname "$0")/.."
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/filedater-target}"

cargo fmt --check
cargo test
cargo build --release

echo "Binaire : $CARGO_TARGET_DIR/release/filedater"
