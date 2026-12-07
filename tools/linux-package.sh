#!/usr/bin/env bash
# Assemble l'archive Linux : binaire + sources + docs + scripts.
# Le binaire doit avoir été produit par tools/linux-build.sh.
set -euo pipefail

cd "$(dirname "$0")/.."

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)"
[ -n "$VERSION" ] || {
    echo "Version introuvable dans Cargo.toml" >&2
    exit 1
}

BIN="${CARGO_TARGET_DIR:-$HOME/.cache/filedater-target}/release/filedater"
[ -x "$BIN" ] || {
    echo "Binaire introuvable : $BIN" >&2
    echo "Lancez d'abord : bash tools/linux-build.sh" >&2
    exit 1
}

ROOT="FileDater-$VERSION-linux"
OUT="dist/release"
ARCHIVE="$OUT/FileDater-$VERSION-linux-x86_64.tar.gz"
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT

DEST="$STAGE/$ROOT"
mkdir -p "$DEST/assets" "$DEST/tools" "$DEST/src"

cp "$BIN" "$DEST/filedater"
chmod +x "$DEST/filedater"
cp README.md INSTALL.md LICENSE THIRD_PARTY_NOTICES.md Cargo.toml Cargo.lock build.rs "$DEST/"
cp assets/filedater.ico assets/filedater.png "$DEST/assets/"
cp tools/linux-deps.sh tools/linux-build.sh tools/linux-smoke.sh tools/linux-package.sh "$DEST/tools/"
chmod +x "$DEST/tools/"*.sh
cp -R src/. "$DEST/src/"

(
    cd "$DEST"
    sha256sum filedater README.md INSTALL.md LICENSE THIRD_PARTY_NOTICES.md \
        Cargo.toml Cargo.lock build.rs \
        tools/linux-deps.sh tools/linux-build.sh tools/linux-smoke.sh tools/linux-package.sh > SHA256SUMS.txt
)

mkdir -p "$OUT"
rm -f "$ARCHIVE" "$ARCHIVE.sha256"
tar -czf "$ARCHIVE" -C "$STAGE" "$ROOT"
(
    cd "$OUT"
    sha256sum "$(basename "$ARCHIVE")" > "$(basename "$ARCHIVE").sha256"
)

echo "Archive : $ARCHIVE"
echo "Hash    : $(cut -d' ' -f1 "$ARCHIVE.sha256")"
