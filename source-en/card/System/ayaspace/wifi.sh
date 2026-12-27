#!/bin/sh
set -eu
root=$2
dir=/run/slot-museum-wifi
ctl="$dir/ctrl"
stop() {
    [ -d "$dir" ] || return 0
    if [ -S "$ctl/wlan0" ]; then
        wpa_cli -p "$ctl" -i wlan0 terminate >/dev/null 2>&1 || :
        ip -4 addr flush dev wlan0 || :
    fi
    rm -f "$dir/was-down" "$dir/was-blocked" "$dir/wpa.conf"
    rmdir "$ctl" "$dir" 2>/dev/null || :
}
case "$1" in
stop) stop; exit 0 ;;
start) ;;
*) exit 1 ;;
esac
umask 077
# A private controller from an interrupted previous session can be reclaimed.
if [ -d "$dir" ]; then stop >&2; fi
mkdir -p "$ctl"
trap 'stop >&2' EXIT
[ -e /sys/class/net/wlan0/flags ] || exit 1
{
    printf 'ctrl_interface=%s\nupdate_config=0\n' "$ctl"
    if [ -s "$root/Config/art-wifi.conf" ]; then
        sed '/^[[:space:]]*ctrl_interface[[:space:]]*=/d; /^[[:space:]]*update_config[[:space:]]*=/d' "$root/Config/art-wifi.conf"
    fi
} > "$dir/wpa.conf"
wpa_supplicant -B -i wlan0 -Dnl80211 -c "$dir/wpa.conf" >/dev/null 2>&1
printf '%s\n' "$ctl"
trap - EXIT
