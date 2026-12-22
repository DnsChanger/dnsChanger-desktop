#!/usr/bin/env bash
# Updates 2.3.14 to new packages in throwaway containers, with the old updater's own
# commands. Usage: test-linux-upgrade.sh <folder with 2.3.14> <folder with the new packages>
set -euo pipefail

old="$(realpath "$1")"
new="$(realpath "$2")"
here="$(cd "$(dirname "$0")" && pwd)"
data=/home/tester/.config/dnschanger/dnsChangerStore_1.9.0.json
name=dnsc-upgrade

trap 'docker rm -f "$name" >/dev/null 2>&1' EXIT

start() {
	docker rm -f "$name" >/dev/null 2>&1 || true
	docker run -d --name "$name" -e DEBIAN_FRONTEND=noninteractive \
		-v "$old:/old:ro" -v "$new:/new:ro" \
		-v "$here/../../rust/crates/infrastructure/tests/fixtures/linux-2.3.json:/seed.json:ro" \
		"$1" sleep infinity >/dev/null
}

inside() {
	docker exec "$name" bash -ec "$1"
}

# A user with the settings 2.3.14 wrote.
seed() {
	inside "useradd -m tester
mkdir -p $(dirname "$data")
cp /seed.json $data
chown -R tester /home/tester/.config
cp $data /home/seeded.json"
}

# The new app loads that data and its window works.
starts() {
	inside "su tester -c 'xvfb-run -a dns-changer --verify'
cmp $data /home/seeded.json"
}

update_deb() {
	inside 'export PKEXEC_UID="$(id -u tester)"
dpkg -i /new/*.deb || apt-get install -f -y'
}

echo '== deb without the new libraries: 2.3.14 stays =='
start ubuntu:22.04
inside 'apt-get update -qq && apt-get install -y -qq /old/*.deb >/dev/null'
seed
update_deb
inside "dpkg-query -W -f='\${Status} \${Version}' dnschanger | grep -q 'install ok installed 2\.3\.14'
test -e '/opt/DNS Changer/dnschanger'
grep -q '\"autoUpdate\": false' $data"

echo '== deb =='
start ubuntu:22.04
inside 'apt-get update -qq && apt-get install -y -qq /old/*.deb >/dev/null
apt-get install -y -qq libwebkit2gtk-4.1-0 libayatana-appindicator3-1 iputils-ping xvfb xauth >/dev/null'
seed
update_deb
inside "dpkg-query -W -f='\${Status} \${Version}' dnschanger | grep -q 'install ok installed 3\.'
test -x /usr/bin/dns-changer
test ! -e '/opt/DNS Changer/dnschanger'
systemctl is-enabled dnschanger"
starts

echo '== rpm =='
start fedora:latest
inside 'dnf install -y -q /old/*.rpm >/dev/null
dnf install -y -q xorg-x11-server-Xvfb xorg-x11-xauth util-linux systemd diffutils >/dev/null'
seed
inside 'dnf install --nogpgcheck -y /new/*.rpm'
inside "test \"\$(rpm -qa 'dnschanger*' | wc -l)\" = 1
rpm -q --qf '%{VERSION}' dnschanger | grep -q '^3\.'
test -x /usr/bin/dns-changer
test ! -e '/opt/DNS Changer/dnschanger'
systemctl is-enabled dnschanger"
starts

echo '== AppImage =='
# The old app replaces the file, then runs it once like this and waits for it to end.
APPIMAGE_EXIT_AFTER_INSTALL=true APPIMAGE_EXTRACT_AND_RUN=1 timeout 60 "$new"/*.AppImage

echo 'upgrade: ok'
