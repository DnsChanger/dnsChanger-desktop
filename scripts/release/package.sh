#!/usr/bin/env bash
# Builds the Linux packages and their release file into rust/target/release/package.
# Publishes nothing. Usage: package.sh [staging percentage]
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
release="$root/rust/target/release"
package="$release/package"

case "$(uname -m)" in
x86_64) appimage=x86_64 deb=amd64 rpm=x86_64 ;;
aarch64) appimage=arm64 deb=arm64 rpm=aarch64 ;;
*)
	echo "Unsupported processor: $(uname -m)" >&2
	exit 1
	;;
esac

version="$(node -p "require('$root/rust/crates/app/tauri.conf.json').version")"
name="$package/DNS-Changer-linux"

rm -rf "$package" "$release/bundle"
mkdir -p "$package"

cargo build --manifest-path "$root/rust/Cargo.toml" --release -p dnsc-service
(cd "$root/rust/crates/app" && npx tauri build)

cp "$release"/bundle/appimage/*.AppImage "$name-$appimage-$version.AppImage"
cp "$release"/bundle/deb/*.deb "$name-$deb-$version.deb"
cp "$release"/bundle/rpm/*.rpm "$name-$rpm-$version.rpm"

node "$root/scripts/release/latest-yml.mjs" \
	"$name-$appimage-$version.AppImage,$name-$deb-$version.deb,$name-$rpm-$version.rpm" \
	"$version" ${1:+"$1"}

ls -l "$package"
