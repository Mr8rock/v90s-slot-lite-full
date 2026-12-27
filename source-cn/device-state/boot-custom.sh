#!/bin/sh
# KNULLI V90S /boot/boot-custom.sh — executed by S00bootcustom at early boot.

# 1) ROOT CAUSE FIX FOR CORRUPTED BOOTLOGO:
#    S65values4boot remounts /boot rw on every shutdown/reboot and writes
#    knulli-boot.conf whenever any of 16 keys differs from knulli.conf
#    (slot changes timezone, etc). Interrupted FAT32 writes corrupt bootlogo.
#    Bind-mount /dev/null over it so /boot is never written on shutdown.
if ! mount -o bind /dev/null /etc/init.d/S65values4boot >/dev/null 2>&1; then
    # Fallback: pre-sync all 16 keys so no diff triggers a write on shutdown.
    for key in wifi.enabled wifi.ssid wifi.key wifi2.ssid wifi2.key wifi3.ssid wifi3.key \
               wifi.hidden.ssid wifi.hidden.key wifi.adhoc.ssid wifi.adhoc.key \
               splash.screen.enabled system.timezone es.resolution system.hostname; do
        val="$(/usr/bin/knulli-settings-get "$key" 2>/dev/null)"
        [ -n "$val" ] && /usr/bin/knulli-settings-set -f /boot/knulli-boot.conf "$key" "$val" >/dev/null 2>&1
    done
fi

# 2) Chinese boot quips (/usr/bin/progressbar -> /boot/progressbar-zh)
pkill -x progressbar >/dev/null 2>&1
sleep 0.2
if [ -x /boot/progressbar-zh ]; then
    /boot/progressbar-zh >/dev/null 2>&1 &
fi

exit 0
