#!/bin/sh
# RGSP BaseOS 1.5.x (RTL8821CS). Operate on WLAN only.
set -u
net=${SLOT_NET_SYS:-/sys/class/net}
module=${SLOT_WIFI_MODULE_SYS:-/sys/module/8821cs}
ko=${SLOT_WIFI_KO:-/lib/modules/8821cs.ko}
run=${SLOT_RADIO_RUN:-/run}
rf=${SLOT_WIFI_RF:-/sys/class/misc/sunxi-wlan/rf-ctrl}
clean_interfaces() {
    for pair in slot-museum-wifi/ctrl:wlan0 slot-art-wpa:wlan0 wpa_supplicant:wlan0 wpa_ap:wlan1 wpa_ap:wlan0; do
        ctrl="$run/${pair%:*}"; iface=${pair#*:}
        if [ -S "$ctrl/$iface" ]; then wpa_cli -p "$ctrl" -i "$iface" terminate >/dev/null 2>&1 || :; fi
    done
    for iface in wlan0 wlan1; do
        [ -d "$net/$iface" ] || continue
        ip -4 addr flush dev "$iface" 2>/dev/null || :
        ip link set "$iface" down 2>/dev/null || :
    done
    rm -f "$run/slotlink.session" "$run/slotlink-ap.conf" "$run/slotlink-sta.conf" "$run/slotlink-wifi-paused"
}
case "$1" in
off)
    clean_interfaces
    rfkill block wifi 2>/dev/null || :
    if [ -d "$module" ]; then
        timeout -s KILL 5 rmmod 8821cs 2>/dev/null || {
            [ ! -d "$module" ] || echo 'slot: WLAN driver still loaded; radios blocked' >&2
        }
    fi
    ;;
on)
    clean_interfaces
    rfkill unblock wifi 2>/dev/null || :
    if [ ! -d "$net/wlan0" ] && [ ! -d "$module" ]; then
        if [ -w "$rf/scan_device" ] && [ "$(cat "$rf/power_state" 2>/dev/null)" = 0 ]; then
            printf '1\n' > "$rf/scan_device"
            sleep 1
        fi
        insmod "$ko" 2>/dev/null || [ -d "$module" ] || exit 1
    fi
    i=0
    while [ ! -d "$net/wlan0" ] && [ "$i" -lt 10 ]; do i=$((i+1)); sleep 1; done
    [ -d "$net/wlan0" ] || exit 1
    rfkill unblock wifi 2>/dev/null || :
    ip link set wlan0 up
    ;;
*) exit 2 ;;
esac
