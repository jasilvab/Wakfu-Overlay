#!/usr/bin/env bash
# Compila Wakfu Companion: la interfaz (Leptos → WebAssembly) y luego la app, que la incrusta.
#   scripts/compilar.sh          versión optimizada (target/release/wakfu-companion)
#   scripts/compilar.sh --debug  más rápida de compilar
set -euo pipefail
cd "$(dirname "$0")/.."
TRUNK="$(command -v trunk || echo "$HOME/.cargo/bin/trunk")"
if [[ ! -x "$TRUNK" ]]; then
  echo "Falta trunk: cargo install trunk --locked  (y rustup target add wasm32-unknown-unknown)" >&2
  exit 1
fi
# overlay nativo de Wayland (capa del compositor, sin foco) si está la librería gtk-layer-shell
FUNCIONES=()
if pkg-config --exists gtk-layer-shell-0 2>/dev/null; then
  FUNCIONES=(--features wakfu-companion/capa)
  echo "Overlay nativo de Wayland: sí (gtk-layer-shell)"
elif [[ "$(uname)" == "Linux" ]]; then
  echo "Overlay nativo de Wayland: no (instala gtk-layer-shell: sudo pacman -S gtk-layer-shell)" >&2
fi
if [[ "${1:-}" == "--debug" ]]; then
  (cd ui && "$TRUNK" build)
  cargo build -p wakfu-companion -p wakfu-tools ${FUNCIONES[@]+"${FUNCIONES[@]}"}
  echo "Listo: target/debug/wakfu-companion"
else
  (cd ui && "$TRUNK" build --release)
  cargo build --release -p wakfu-companion -p wakfu-tools ${FUNCIONES[@]+"${FUNCIONES[@]}"}
  echo "Listo: target/release/wakfu-companion"
fi
