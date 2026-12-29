#!/bin/bash
set -euo pipefail

cd "$(dirname "$0")/.."
repo_root="$PWD"
binary_name=crossy-road

if [[ "$(rustc --print host-tuple)" != aarch64-apple-darwin ]]; then
    printf '%s\n' 'This script builds on an Apple Silicon Mac with an ARM64 Rust toolchain.' >&2
    exit 1
fi

output_dir="$repo_root/tmp/itch-macos"
mkdir -p "$output_dir"
staging_dir="$(mktemp -d "$output_dir/.package.XXXXXX")"
trap 'rm -rf -- "$staging_dir"' EXIT

cargo build --release --locked --bin "$binary_name" --target-dir "$repo_root/target"
package_id="$(cargo pkgid --locked)"
version="${package_id##*[@#]}"

bundle="$staging_dir/Crossy Road.app"
executable="$bundle/Contents/MacOS/$binary_name"
resources="$bundle/Contents/Resources"
mkdir -p "$bundle/Contents/MacOS" "$resources/assets"
install -m 755 "$repo_root/target/release/$binary_name" "$executable"
install -m 644 "$repo_root/icons/crossy-road.icns" "$resources/crossy-road.icns"
rsync -a --exclude='.DS_Store' "$repo_root/assets/" "$resources/assets/"
ln -s ../Resources/assets "$bundle/Contents/MacOS/assets"

cat > "$bundle/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleIdentifier</key>
    <string>io.itch.hungpn23.crossy-road</string>
    <key>CFBundleName</key>
    <string>Crossy Road</string>
    <key>CFBundleExecutable</key>
    <string>$binary_name</string>
    <key>CFBundleIconFile</key>
    <string>crossy-road.icns</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>$version</string>
    <key>CFBundleVersion</key>
    <string>$version</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
EOF

plutil -lint "$bundle/Contents/Info.plist"
codesign --sign - "$bundle"
codesign --verify --strict "$bundle"

archive_name="crossy-road-$version-macos-arm64.zip"
ditto -c -k --keepParent "$bundle" "$staging_dir/$archive_name"
mv -f "$staging_dir/$archive_name" "$output_dir/$archive_name"
printf '%s\n' "$output_dir/$archive_name"
