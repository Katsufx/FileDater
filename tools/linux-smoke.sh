#!/usr/bin/env bash
# Vérifie que FileDater démarre réellement sous Linux (WSLg ou bureau X11/Wayland).
# Usage :
#   bash tools/linux-smoke.sh [chemin-du-binaire]
#   bash tools/linux-smoke.sh --x11 [chemin-du-binaire]   # force X11 et vérifie la fenêtre
# Sous X11, la vérification de fenêtre utilise xwininfo (paquet x11-utils, facultatif).
set -euo pipefail

want_x11=0
if [ "${1:-}" = "--x11" ]; then
    want_x11=1
    shift
fi

BIN="${1:-${CARGO_TARGET_DIR:-$HOME/.cache/filedater-target}/release/filedater}"
LOG="$(mktemp /tmp/filedater-smoke.XXXXXX.log)"

if [ ! -x "$BIN" ]; then
    echo "Introuvable : $BIN" >&2
    echo "Lancez d'abord : bash tools/linux-build.sh" >&2
    exit 1
fi

if [ "$want_x11" = 1 ]; then
    unset WAYLAND_DISPLAY
    if ! command -v xwininfo >/dev/null 2>&1; then
        echo "xwininfo est requis pour --x11 : sudo apt install x11-utils" >&2
        exit 1
    fi
fi

"$BIN" >"$LOG" 2>&1 &
pid=$!
sleep 5

if ! kill -0 "$pid" 2>/dev/null; then
    echo "ECHEC : le processus s'est arrêté tout de suite."
    cat "$LOG"
    exit 1
fi

if [ "$want_x11" = 1 ]; then
    if xwininfo -root -tree 2>/dev/null | grep -qi filedater; then
        echo "OK : fenêtre FileDater détectée en X11."
    else
        echo "ECHEC : processus actif mais aucune fenêtre FileDater en X11."
        kill "$pid" 2>/dev/null || true
        cat "$LOG"
        exit 1
    fi
elif command -v xwininfo >/dev/null 2>&1 && xwininfo -root -tree 2>/dev/null | grep -qi filedater; then
    echo "OK : processus actif et fenêtre FileDater détectée."
else
    echo "OK : processus actif (fenêtre non vérifiée hors X11)."
fi

kill "$pid" 2>/dev/null || true
wait "$pid" 2>/dev/null || true

if [ -s "$LOG" ]; then
    echo "--- journal :"
    cat "$LOG"
fi
echo "Arrêt propre."
