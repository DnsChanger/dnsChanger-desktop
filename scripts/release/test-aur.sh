#!/usr/bin/env bash
# Builds packaging/aur from a local deb in an Arch container, installs it and removes it.
# Usage: test-aur.sh <deb>
set -euo pipefail

deb="$(realpath "$1")"
aur="$(cd "$(dirname "$0")/../../packaging/aur" && pwd)"

docker run --rm -v "$aur:/aur:ro" -v "$deb:/package.deb:ro" archlinux:base-devel bash -ec '
pacman -Syu --noconfirm webkit2gtk-4.1 gtk3 libayatana-appindicator iputils
useradd -m builder
cp /aur/* /home/builder/
cd /home/builder
cp /package.deb .
# The local file stands in for the download.
sed -i "s|^source_x86_64=.*|source_x86_64=(package.deb)|" PKGBUILD
chown -R builder .
su builder -c "makepkg --noconfirm"
# There is no systemd in this container, so the hooks are read rather than run.
bash -n dnschanger.install
pacman -U --noconfirm --noscriptlet dnschanger-bin-*.pkg.tar.zst
test "$(cat /usr/lib/dnschanger/package-type)" = aur
test "$(/usr/lib/dnschanger/dnsc-service version)" -ge 1
pacman -R --noconfirm dnschanger-bin
'
