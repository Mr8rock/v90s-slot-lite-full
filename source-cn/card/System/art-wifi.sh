#!/bin/sh
# A private supplicant socket lets a label job close only its own connection.
set -u
session=/run/slot-art-wifi
ctrl=/run/slot-art-wpa
stop_wifi() {
    [ -d "$session" ] || return 0
    wpa_cli -p "$ctrl" -i wlan0 terminate >/dev/null 2>&1 || true
    ip addr flush dev wlan0 2>/dev/null || true
    if [ -f "$session/was-down" ]; then ip link set wlan0 down 2>/dev/null || true; fi
    if [ -f "$session/was-blocked" ]; then rfkill block wifi 2>/dev/null || true; fi
    rm -f "$session/was-down" "$session/was-blocked"
    rmdir "$ctrl" "$session" 2>/dev/null || true
}
case "${1:-}" in
stop) stop_wifi; exit 0 ;;
start) ;;
*) exit 1 ;;
esac

# Recover the private connection marker after a previous frontend crash.
stop_wifi
ip route show default | grep -q '^default' && exit 0
config="${2:?}/Config/art-wifi.conf"
[ -s "$config" ] || exit 2
[ ! -e /run/slotlink.session ] || exit 1
if wpa_cli -i wlan0 ping 2>/dev/null | grep -q PONG; then exit 1; fi
umask 077
mkdir "$session" || exit 1
trap 'stop_wifi' EXIT
trap 'exit 1' INT TERM
rfkill list wifi 2>/dev/null | grep -q 'Soft blocked: yes' && touch "$session/was-blocked"
rfkill unblock wifi 2>/dev/null || true
i=0
while [ ! -d /sys/class/net/wlan0 ] && [ "$i" -lt 25 ]; do sleep 1; i=$((i+1)); done
[ -d /sys/class/net/wlan0 ] || exit 1
flags=$(cat /sys/class/net/wlan0/flags 2>/dev/null) || flags=0
[ "$((flags & 1))" != 0 ] || touch "$session/was-down"
ip link set wlan0 up || exit 1
mkdir -p "$ctrl" || exit 1
wpa_supplicant -B -Dnl80211 -i wlan0 -c "$config" >/dev/null 2>&1 || exit 1
i=0
while [ "$i" -lt 17 ]; do
    if wpa_cli -p "$ctrl" -i wlan0 status 2>/dev/null | grep -q '^wpa_state=COMPLETED'; then
        udhcpc -i wlan0 -t 4 -T 3 -n -q >/dev/null 2>&1 || exit 1
        trap - EXIT
        exit 0
    fi
    sleep 1
    i=$((i+1))
done
exit 1
