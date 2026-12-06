#!/usr/bin/env bash
# Crea el lanzador de macOS «Wakfu Companion.app» en ~/Applications (aparece en Launchpad y Spotlight).
#   scripts/lanzador-mac.sh            compila en modo optimizado y crea el lanzador
#   scripts/lanzador-mac.sh --debug    compila más rápido (para probar)
#
# El lanzador lleva dentro el ejecutable, y las imágenes y datos los sigue leyendo de este proyecto
# (assets/ y data/), así que no muevas la carpeta del proyecto; si la mueves, vuelve a ejecutarlo.
set -euo pipefail
[[ "$(uname)" == "Darwin" ]] || { echo "Este script es solo para macOS (en Linux usa scripts/compilar.sh)." >&2; exit 1; }
cd "$(dirname "$0")/.."
RAIZ="$(pwd)"

scripts/compilar.sh "$@"
PERFIL=release
[[ "${1:-}" == "--debug" ]] && PERFIL=debug
BIN="target/$PERFIL/wakfu-companion"

APP="$HOME/Applications/Wakfu Companion.app"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

# icono: icon.png → .icns (con las herramientas del sistema)
ICONSET="$TMP/icono.iconset"
mkdir -p "$ICONSET"
for t in 16 32 128 256 512; do
  sips -z $t $t src-tauri/icons/icon.png --out "$ICONSET/icon_${t}x${t}.png" >/dev/null
  sips -z $((t * 2)) $((t * 2)) src-tauri/icons/icon.png --out "$ICONSET/icon_${t}x${t}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$TMP/icono.icns"

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/wakfu-companion-bin"
cp "$TMP/icono.icns" "$APP/Contents/Resources/icono.icns"

# arranque: le dice al programa dónde está el proyecto (assets/, data/) y guarda lo que escribe en
# la terminal en ~/Library/Logs/wakfu-companion.log, para ver qué pasa si algo falla
cat > "$APP/Contents/MacOS/wakfu-companion" <<EOF
#!/bin/bash
export WAKFU_OVERLAY_ROOT="$RAIZ"
exec "\$(dirname "\$0")/wakfu-companion-bin" "\$@" >>"\$HOME/Library/Logs/wakfu-companion.log" 2>&1
EOF
chmod +x "$APP/Contents/MacOS/wakfu-companion"

cat > "$APP/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Wakfu Companion</string>
  <key>CFBundleDisplayName</key><string>Wakfu Companion</string>
  <key>CFBundleIdentifier</key><string>com.slumrike.wakfu-companion</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleExecutable</key><string>wakfu-companion</string>
  <key>CFBundleIconFile</key><string>icono</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
EOF

# que Launchpad y el Dock vean el lanzador nuevo
touch "$APP"
echo "Listo: $APP"
echo "Ábrelo desde Launchpad/Spotlight (Wakfu Companion). Registro: ~/Library/Logs/wakfu-companion.log"
