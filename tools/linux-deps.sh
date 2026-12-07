#!/usr/bin/env bash
# Dépendances de compilation de FileDater sous Debian/Ubuntu.
# À exécuter avec sudo (ou en root dans WSL) :
#   sudo bash tools/linux-deps.sh
set -euo pipefail

# libxkbcommon-x11-0 est requis à l'exécution sur une session X11
# (Wayland se contente de libxkbcommon0).
apt-get update
DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
  build-essential \
  pkg-config \
  libasound2-dev \
  libxkbcommon-dev \
  libxkbcommon-x11-0 \
  libx11-dev \
  libxi-dev \
  libwayland-dev \
  libgl1-mesa-dev \
  libxcb-render0-dev \
  libxcb-shape0-dev \
  libxcb-xfixes0-dev \
  xdg-utils \
  ffmpeg \
  curl \
  ca-certificates

# Rust doit appartenir à l'utilisateur qui compile : avec sudo, on installe
# donc dans le compte d'origine plutôt que dans /root.
target_home="$HOME"
as_user=()
if [ "$(id -u)" -eq 0 ] && [ -n "${SUDO_USER:-}" ] && [ "$SUDO_USER" != "root" ]; then
  target_home="$(getent passwd "$SUDO_USER" | cut -d: -f6)"
  as_user=(sudo -u "$SUDO_USER" env HOME="$target_home")
fi

cargo_bin="$target_home/.cargo/bin"
if [ ! -x "$cargo_bin/cargo" ]; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs |
    "${as_user[@]}" sh -s -- -y --profile minimal
fi
# cargo fmt --check est utilisé par linux-build.sh.
"${as_user[@]}" "$cargo_bin/rustup" component add rustfmt

echo "Dépendances prêtes. Lancez : bash tools/linux-build.sh"
