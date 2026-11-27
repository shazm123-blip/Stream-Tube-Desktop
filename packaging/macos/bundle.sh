#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
BIN="${1:-"$ROOT/target/release/streamtube"}"
OUT_DIR="${OUT_DIR:-"$ROOT/dist"}"
APP_NAME="Stream Tube"
BUNDLE="$OUT_DIR/$APP_NAME.app"
CONTENTS="$BUNDLE/Contents"
MACOS_DIR="$CONTENTS/MacOS"
FRAMEWORKS_DIR="$CONTENTS/Frameworks"
RESOURCES_DIR="$CONTENTS/Resources"

if [[ ! -f "$BIN" ]]; then
    echo "error: binary not found at $BIN" >&2
    echo "Build it first with: cargo build --release" >&2
    exit 1
fi

VERSION="$(awk -F'"' '/^version *= *"/ { print $2; exit }' "$ROOT/Cargo.toml")"
SHORT_VERSION="${VERSION%%-*}"

rm -rf "$BUNDLE"
mkdir -p "$MACOS_DIR" "$FRAMEWORKS_DIR" "$RESOURCES_DIR"

cp "$BIN" "$MACOS_DIR/streamtube"
chmod 755 "$MACOS_DIR/streamtube"

cat > "$CONTENTS/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleExecutable</key>
    <string>streamtube</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>CFBundleIdentifier</key>
    <string>io.github.streamtube.StreamTube</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>Stream Tube</string>
    <key>CFBundleDisplayName</key>
    <string>Stream Tube</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>${SHORT_VERSION}</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}</string>
    <key>LSMinimumSystemVersion</key>
    <string>12.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSSupportsAutomaticGraphicsSwitching</key>
    <true/>
    <key>CFBundleURLTypes</key>
    <array>
        <dict>
            <key>CFBundleURLName</key>
            <string>Stream Tube URL</string>
            <key>CFBundleURLSchemes</key>
            <array>
                <string>streamtube</string>
            </array>
        </dict>
    </array>
</dict>
</plist>
EOF

# Build AppIcon.icns from assets/logo.png
ICONSET_TMP="$(mktemp -d)"
trap 'rm -rf "$ICONSET_TMP"' EXIT
ICONSET="$ICONSET_TMP/AppIcon.iconset"
mkdir -p "$ICONSET"
SRC_PNG="$ROOT/assets/logo.png"
if [[ -f "$SRC_PNG" ]] && command -v sips >/dev/null 2>&1; then
    for sz in 16 32 128 256 512; do
        sips -s format png -z "$sz" "$sz" "$SRC_PNG" --out "$ICONSET/icon_${sz}x${sz}.png" >/dev/null
        sz2=$((sz * 2))
        sips -s format png -z "$sz2" "$sz2" "$SRC_PNG" --out "$ICONSET/icon_${sz}x${sz}@2x.png" >/dev/null
    done
    if ! (command -v iconutil >/dev/null 2>&1 && iconutil -c icns "$ICONSET" -o "$RESOURCES_DIR/AppIcon.icns" 2>/dev/null); then
        if command -v python3 >/dev/null 2>&1; then
            python3 - "$ICONSET" "$RESOURCES_DIR/AppIcon.icns" <<'PY'
import os, struct, sys

iconset, out_path = sys.argv[1], sys.argv[2]
chunks = [
    (b"icp4", "icon_16x16.png"),
    (b"icp5", "icon_32x32.png"),
    (b"ic11", "icon_16x16@2x.png"),
    (b"ic12", "icon_32x32@2x.png"),
    (b"ic07", "icon_128x128.png"),
    (b"ic13", "icon_128x128@2x.png"),
    (b"ic08", "icon_256x256.png"),
    (b"ic14", "icon_256x256@2x.png"),
    (b"ic09", "icon_512x512.png"),
    (b"ic10", "icon_512x512@2x.png"),
]
body = bytearray()
for tag, name in chunks:
    p = os.path.join(iconset, name)
    if os.path.isfile(p):
        data = open(p, "rb").read()
        body += tag + struct.pack(">I", 8 + len(data)) + data
with open(out_path, "wb") as f:
    f.write(b"icns" + struct.pack(">I", 8 + len(body)) + body)
PY
        fi
    fi
fi

# Bundle libmpv.2.dylib and its non-system dylib dependencies when present
MPV_DYLIB="${LIBMPV_PATH:-}"
if [[ -z "$MPV_DYLIB" ]]; then
    for cand in \
        "/opt/homebrew/lib/libmpv.2.dylib" \
        "/opt/homebrew/lib/libmpv.dylib" \
        "/usr/local/lib/libmpv.2.dylib" \
        "/usr/local/lib/libmpv.dylib"; do
        if [[ -f "$cand" ]]; then
            MPV_DYLIB="$cand"
            break
        fi
    done
fi

bundle_dylib_tree() {
    local target="$1"
    local base_name
    base_name="$(basename "$target")"
    local dest="$FRAMEWORKS_DIR/$base_name"
    if [[ -f "$dest" ]]; then
        return 0
    fi
    cp -L "$target" "$dest"
    chmod 755 "$dest"
    install_name_tool -id "@loader_path/$base_name" "$dest" 2>/dev/null || true

    local dep
    while IFS= read -r dep; do
        [[ -z "$dep" ]] && continue
        case "$dep" in
            /System/Library/*|/usr/lib/*|@*)
                continue
                ;;
        esac
        if [[ -f "$dep" ]]; then
            local dep_name
            dep_name="$(basename "$dep")"
            install_name_tool -change "$dep" "@loader_path/$dep_name" "$dest" 2>/dev/null || true
            bundle_dylib_tree "$dep"
        fi
    done < <(otool -L "$dest" | tail -n +2 | awk '{print $1}')
}

if [[ -n "$MPV_DYLIB" && -f "$MPV_DYLIB" ]]; then
    echo "Bundling libmpv from $MPV_DYLIB..."
    bundle_dylib_tree "$MPV_DYLIB"
    if [[ ! -f "$FRAMEWORKS_DIR/libmpv.2.dylib" && -f "$FRAMEWORKS_DIR/$(basename "$MPV_DYLIB")" ]]; then
        ln -sf "$(basename "$MPV_DYLIB")" "$FRAMEWORKS_DIR/libmpv.2.dylib"
    fi
else
    echo "note: libmpv.2.dylib not found; app will load Homebrew libmpv at runtime (brew install mpv)."
fi

if command -v codesign >/dev/null 2>&1; then
    codesign --force --deep --sign - "$BUNDLE"
fi

echo "Created $BUNDLE"
