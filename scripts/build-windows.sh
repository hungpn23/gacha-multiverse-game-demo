#!/bin/bash
set -euo pipefail

cd "$(dirname "$0")/.."
repo_root="$PWD"
binary_name=crossy-road
target=x86_64-pc-windows-gnullvm

if ! command -v x86_64-w64-mingw32-clang >/dev/null ||
   ! command -v x86_64-w64-mingw32-windres >/dev/null ||
   ! command -v llvm-ar >/dev/null; then
    printf '%s\n' 'Add the UCRT LLVM MinGW bin directory to PATH before running this script.' >&2
    exit 1
fi

export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang
export CC_x86_64_pc_windows_gnullvm=x86_64-w64-mingw32-clang
export AR_x86_64_pc_windows_gnullvm=llvm-ar

output_dir="$repo_root/tmp/itch-windows"
mkdir -p "$output_dir"
staging_dir="$(mktemp -d "$output_dir/.package.XXXXXX")"
trap 'rm -rf -- "$staging_dir"' EXIT

printf '1 ICON "icons/crossy-road.ico"\n' |
    x86_64-w64-mingw32-windres -J rc -i - -O coff -o "$staging_dir/icon.o"

cargo rustc --release --locked --bin "$binary_name" --target "$target" --target-dir "$repo_root/target" \
    -- -C "link-arg=$staging_dir/icon.o"
package_id="$(cargo pkgid --locked)"
version="${package_id##*[@#]}"

install -m 755 "$repo_root/target/$target/release/$binary_name.exe" "$staging_dir/Crossy Road.exe"
mkdir "$staging_dir/assets"
rsync -a --exclude='.DS_Store' "$repo_root/assets/" "$staging_dir/assets/"

archive_name="crossy-road-$version-windows-x64.zip"
(cd "$staging_dir" && zip -qr "$archive_name" 'Crossy Road.exe' assets)
mv -f "$staging_dir/$archive_name" "$output_dir/$archive_name"
printf '%s\n' "$output_dir/$archive_name"
