#!/usr/bin/env bash
# Installs, uses and removes a package in a throwaway container running systemd.
# It changes DNS inside the container only. Usage: test-linux-packages.sh <image> <package>
set -euo pipefail

image="$1"
package="$(realpath "$2")"
kind="${package##*.}"
name=dnsc-test

case "$image" in
ubuntu:*)
	setup='apt-get update && apt-get install -y systemd systemd-sysv dbus network-manager socat xvfb xauth'
	;;
fedora:*)
	setup='dnf install -y systemd NetworkManager socat xorg-x11-server-Xvfb xorg-x11-xauth'
	;;
*)
	echo "Unknown image: $image" >&2
	exit 1
	;;
esac

printf 'FROM %s\nENV DEBIAN_FRONTEND=noninteractive\nRUN %s\n' "$image" "$setup" |
	docker build -q -t "$name" -

docker rm -f "$name" >/dev/null 2>&1 || true
docker run -d --name "$name" --privileged --cgroupns=host \
	-v /sys/fs/cgroup:/sys/fs/cgroup:rw --tmpfs /run --tmpfs /tmp "$name" /sbin/init
trap 'docker exec "$name" journalctl --no-pager -u dnschanger -u NetworkManager | tail -40; docker rm -f "$name" >/dev/null' EXIT

inside() {
	docker exec "$name" bash -ec "$1"
}

ask() {
	inside "printf '%s\n' '$1' | socat -t 30 - UNIX-CONNECT:/run/dnschanger/service.sock"
}

sleep 5

docker cp "$package" "$name:/root/package.$kind"

if [ "$kind" = deb ]; then
	inside "apt-get install -y /root/package.deb"
else
	inside "dnf install -y /root/package.rpm"
fi

# Set up after the install, which needs the resolvers this replaces.
# Docker mounts its own resolv.conf, which NetworkManager cannot replace; only the test
# link is managed.
inside 'umount /etc/resolv.conf && touch /etc/resolv.conf
systemctl disable --now systemd-resolved 2>/dev/null || true
printf "[main]\nrc-manager=file\ndns=default\n[keyfile]\nunmanaged-devices=*,except:interface-name:dnsc0\n" > /etc/NetworkManager/conf.d/90-test.conf
systemctl restart NetworkManager
nmcli connection add type dummy ifname dnsc0 con-name dnsc0 ipv4.method manual ipv4.addresses 192.0.2.10/24
nmcli connection up dnsc0'

inside 'systemctl is-enabled dnschanger && systemctl is-active dnschanger'
inside "test \"\$(cat /usr/lib/dnschanger/package-type)\" = $kind"

ask '{"op":"set_dns","adapter":"dnsc0","servers":["1.1.1.1"]}' | tee /dev/stderr | grep -q '"error":null'
inside 'test "$(nmcli -g ipv4.dns connection show dnsc0)" = 1.1.1.1'
inside 'grep -q "^nameserver 1.1.1.1" /etc/resolv.conf'

# The window opens and its screens ask for the state.
inside 'xvfb-run -a dns-changer --verify'

if [ "$kind" = deb ]; then
	inside "apt-get remove -y dnschanger"
else
	inside "dnf remove -y dnschanger"
fi

inside 'test -z "$(nmcli -g ipv4.dns connection show dnsc0)"'
inside '! systemctl is-active dnschanger && test ! -e /usr/lib/dnschanger/dnsc-service'
echo "$image: ok"
